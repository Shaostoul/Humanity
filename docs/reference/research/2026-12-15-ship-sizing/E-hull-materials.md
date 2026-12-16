# E: Hull and superstructure materials for a 100,000-person colony module (two 2.5 km drums)

Research scout notes, read 2026-12-16. Sourced facts only, plus arithmetic marked **derived**. This is a
reading of public sources, not engineering advice; nobody who wrote it is a structural engineer.

The question (operator, 2026-12-16): "What if we size the colony module for 100,000 people? 50k per drum.
How big would things be then? How thick would the ring floor/shell be? What would be the proper metal
alloy to use for the shell/super structure?"

**How this was read.** PDFs were downloaded and turned into text with `pdftotext -layout`; those quotes are
exact, except that scanned NASA reports carry OCR errors, which are corrected in square brackets and
said so. Two maker datasheets (ATI) print their property tables as pictures; those numbers were read
from the table images and are marked "table image". Pages read through the fetch tool's summariser are
marked "page reader". Figures seen only in a search engine's summary are marked "search summary only".
Every host's robots.txt was checked for ClaudeBot, Claude-User and anthropic-ai first; hosts that refuse
are listed at the end. Already-sourced repo facts (drum-limits F1 to F8, slag A1 to A25, the mothership-sizes
README section 6 and its helper F-structure-and-shielding, ship-sizing B-industry) were not redone; they are cited by name where used.

---

## Short answer

1. **The geometry checks out (derived):** at R = 2,500 m and 1 g, the spin is 0.0626 rad/s = **0.598
   rpm** and the rim moves at **156.6 m/s**.
2. **At 2.5 km the wall's own weight is the problem for ordinary steel (derived):** steel's self-weight
   hoop stress, density x g x R, is about **193 to 197 MPa** before it carries air or soil. That is more
   than the whole working stress of 304L stainless (it cannot even hold itself up), almost all of
   S355's, and over half of S690QL's.
3. **What the wall would weigh (derived, NASA habitable-module factors, air + 2.6 t/m2 of floor and
   soil):** maraging C-250 about **45 cm, 3.6 t/m2**; cobalt-free T-250 about **42 cm, 3.4 t/m2**;
   Ti-6Al-4V about **94 cm, 4.2 t/m2**; Al-Li 2195 about **1.5 m, 4.0 t/m2**; 2219 about **2.2 m,
   6.3 t/m2**; S690QL about **2.0 m, 15 t/m2**; unidirectional basalt composite about **52 cm, 1.1
   t/m2**; carbon T700S composite about **26 cm, 0.4 t/m2**. Putting the operator's 10 t/m2 water shield
   on the drum roughly doubles every wall (table below).
4. **Maraging steel is the strongest weldable metal family here** (ATI typical yield 1,420 to 2,344
   MPa, density 8.0 to 8.1 g/cm3; F1 to F4) and was chosen in the 1960s for welded 6.6 m (260-inch)
   rocket motor cases (F7, F8). **Its four catches, all
   sourced:** every grade cracks under stress in humid air and water, worst at the highest strength (F6);
   the 260-inch case burst at 56% of proof pressure from weld-repair defects its welds' toughness could
   not tolerate (F8); full strength needs an age-hardening bake at 480 to 510 C after welding (F2); and
   it is costly mainly because of cobalt, which is why cobalt-free T-grades exist (F4, F5).
5. **The asteroid supply gap is molybdenum, not nickel or cobalt (derived from F21, F22):** iron
   meteorites hold about 7.9% Ni, 0.5% Co and only **7.2 ppm Mo**. One tonne of C-250 needs Ni from about
   2.3 t of asteroid metal, Co from about 15 t, but Mo (4.8%) from about **6,700 t**; T-250 (3% Mo) about
   4,200 t. No source found has studied meteoritic iron as maraging feedstock (negative finding).
6. **What real and studied habitats chose:** SP-413's Stanford torus assumed aluminium (2.1 cm shell) and
   said titanium would be better but its processing was less proven (F15, F16); O'Neill's 1974 cylinder
   used steel cables at a 150,000 psi working stress for a 3.2 km radius (F17); the 1976 MIT colony
   design chose steel (AISI 4130) because aluminium needed 10 to 15 times the thickness (F18); Kalpana
   One names no alloy (F19); the ISS's US, European and Japanese modules are 2219-T87 aluminium, 3 to 5 mm
   walls stiffened by a waffle or isogrid of ribs (F20).
7. **Making it in space:** carbonyl refining separates iron, nickel and (at high pressure) cobalt as pure
   metals, which is what lets you formulate an alloy (F26). Titanium by FFC-Cambridge electrolysis about
   17 to 33 kWh/kg against about 50 for Kroll (F27); lunar aluminium about 18 kWh/kg of electricity plus
   12 of heat in SP-413's plant (derived, F28), and asteroids hold only about 1 wt% Al; carbon fibre about
   148 kWh/kg on site and needs nitrogen (F29). Basalt composite: **1,310 MPa** along the fibres, only
   **49.8 MPa** across them (F30).

---

## Derived: what a 2.5 km, 1 g drum asks of its wall

Formula from the repo's drum-limits finding (F1, Jensen 2024): t = q R / (s_w - rho g R), with q the
outward load at 1 g. Working stress s_w uses NASA-STD-5001B's habitable-module factors (repo F-structure
F18): the lesser of yield / 1.65 and ultimate / 2.0 (fibre composites: ultimate / 2.0, the repo's
convention). Loads: air 101.3 kPa; plus 2.6 t/m2 of soil, buildings and water (the sizes README 6.2
judgement); plus the operator's 10 t/m2 water shield on the drum. All rows **derived**; strengths from
the findings named.

| Material (source) | rho kg/m3 | s_w MPa | Self-weight rho g R | Widest drum, empty | Air only | Air + 2.6 t/m2 | Air + 2.6 t + 10 t water |
|---|---|---|---|---|---|---|---|
| Maraging C-250, typical (F1) | 8,000 | 897 | 196 MPa | 11.4 km | 36 cm, 2.9 t/m2 | 45 cm, 3.6 t/m2 | 80 cm, 6.4 t/m2 |
| Maraging C-300, typical (F1) | 8,000 | 1,014 | 196 MPa | 12.9 km | 31 cm, 2.5 t/m2 | 39 cm, 3.1 t/m2 | 69 cm, 5.5 t/m2 |
| Maraging T-250 (Co-free), typical (F4) | 8,027 | 952 | 197 MPa | 12.1 km | 34 cm, 2.7 t/m2 | 42 cm, 3.4 t/m2 | 75 cm, 6.0 t/m2 |
| Maraging C-200, typical (F1) | 8,000 | 724 | 196 MPa | 9.2 km | 48 cm, 3.8 t/m2 | 60 cm, 4.8 t/m2 | 1.07 m, 8.5 t/m2 |
| Ti-6Al-4V annealed plate, minimum (F9) | 4,470 | 448 | 110 MPa | 10.2 km | 75 cm, 3.4 t/m2 | 94 cm, 4.2 t/m2 | 1.66 m, 7.4 t/m2 |
| Al-Li 2195-T8, minimum (F11) | 2,700 | 283 | 66 MPa | 10.7 km | 1.17 m, 3.2 t/m2 | 1.47 m, 4.0 t/m2 | 2.60 m, 7.0 t/m2 |
| 7075-T6, typical, not fusion-weldable (F12) | 2,800 | 286 | 69 MPa | 10.4 km | 1.17 m, 3.3 t/m2 | 1.46 m, 4.1 t/m2 | 2.59 m, 7.2 t/m2 |
| 2219-T87 plate, minimum (F10) | 2,840 | 213 | 70 MPa | 7.7 km | 1.76 m, 5.0 t/m2 | 2.21 m, 6.3 t/m2 | 3.91 m, 11.1 t/m2 |
| S690QL 100-200 mm (repo F-structure F2) | 7,850 | 355 | 193 MPa | 4.6 km | 1.56 m, 12.2 t/m2 | 1.95 m, 15.3 t/m2 | 3.46 m, 27.2 t/m2 |
| S355 thin plate (repo F-structure F1) | 7,850 | 215 | 193 MPa | 2.8 km | 11.2 m, 88 t/m2 | 14.0 m, 110 t/m2 | 24.8 m, 195 t/m2 |
| 304L stainless, minimum (F13) | 7,900 | 103 | 194 MPa | 1.3 km | impossible | impossible | impossible |
| Basalt/epoxy, unidirectional 0 deg (F30) | ~2,060 | 655 | 51 MPa | 32 km | 42 cm, 0.9 t/m2 | 52 cm, 1.1 t/m2 | 93 cm, 1.9 t/m2 |
| Carbon T700S/epoxy (repo drum-limits F5) | 1,560 | 1,275 | 38 MPa | 83 km | 21 cm, 0.3 t/m2 | 26 cm, 0.4 t/m2 | 46 cm, 0.7 t/m2 |

Notes on the table (derived): "Widest drum, empty" is s_w / (rho g), the radius at which the wall
holds only itself. Mass per square metre, not thickness, is what tracks specific strength: maraging,
titanium and Al-Li all land near 3.4 to 4.2 t/m2 with floor load. Typical values (ATI, Carpenter,
NASA handbook) are not design minimums; the minimum rows (ASTM, Aluminum Association) are. The basalt
row is the fibre direction only: the same laminate is 49.8 MPa across the fibres (F30), so a real hoop
plus axial layup would be weaker. Every thickness above is far thicker than any maraging plate in the
sources (the 260-inch case used 0.730 in, F8; ATI tested up to 6 inch square, F1).

---

## Findings

### A. Maraging steels

**F1. ATI C-grade 18Ni maraging steels: typical strengths, toughness and fatigue (table image)**
- Source: ATI (Allegheny Technologies), "ATI C-200/C-250/C-300/C-350 Alloys, Technical Data Sheet",
  VERSION 1 (2/17/2012), https://atimaterials.com/Products/Documents/datasheets/stainless-specialty-steel/specialtysteel/ati_c-200-250-300-350_tds_en4_v1.pdf ; read 2026-12-16.
- Figure 1, "Nominal Mechanical Properties of Small Diameter Bars Following Aging Heat Treatment"
  (table image), C-200 / C-250 / C-300 / C-350:
  - "Ultimate Tensile Strength, psi" 210,000 / 260,000 / 294,000 / 350,000 (1,448 / 1,793 / 2,027 /
    2,413 MPa, derived)
  - "0.2% Yield, psi" 206,000 / 255,000 / 290,000 / 340,000 (1,420 / 1,758 / 1,999 / 2,344 MPa, derived)
  - "Elongation, %" 12 / 11 / 11 / 7
  - "Charpy V-Notch, ft-lb" 36 / 20 / 17 / 10
  - "Fatigue Endurance Limit (10^8 Cycles), psi" 110,000 / 110,000 / 125,000 / 110,000 (758 / 758 /
    862 / 758 MPa, derived)
- Thick sections (C-250 "Nominal Room Temperature Properties after Aging", table image): 6" square
  longitudinal 251.0 ksi tensile, 245.8 ksi yield; transverse 249.9 / 245.2 ksi.
- Text quote: "Data are typical, are provided for informational purposes, and should not be construed as
  maximum or minimum values for specification or for final design".
- No fracture toughness (K_IC) is printed for any grade (negative; see F6 for a NASA K_Q).

**F2. ATI: compositions (C and T types), what they are used for, welding and ageing**
- Source: as F1.
- Figure 2 "Nominal Analyses" (table image), wt%:

| | C-200 | C-250 | C-300 | C-350 | T-200 | T-250 | T-300 |
|---|---|---|---|---|---|---|---|
| Ni | 18.50 | 18.50 | 18.50 | 18.50 | 18.50 | 18.50 | 18.50 |
| Co | 8.50 | 7.50 | 9.00 | 12.00 | None | None | None |
| Mo | 3.25 | 4.80 | 4.80 | 4.80 | 3.00 | 3.00 | 4.00 |
| Ti | .20 | .40 | .60 | 1.40 | .70 | 1.40 | 1.85 |
| Al | .10 | .10 | .10 | .10 | .10 | .10 | .10 |
| C | .03 max | .03 max | .03 max | .03 max | .03 max | .03 max | .03 max |

- Quotes: "Typical applications for the maraging steels are missile and rocket motor cases, wind tunnel
  models, recoil springs, flexures, actuators, landing gear components, high performance shafting, gears,
  and fasteners." "The original maraging steels, introduced in the early 1960s, depend on cobalt (7-12%
  cobalt depending on grade) as their strengthening agent". Advantages listed include "Good weldability",
  "Good repair weldability", "Through-hardening without quenching" and "No protective atmosphere
  required". Ageing: "The ATI C-steels should be aged at 900° to 950°F (480° to 510°C) for three to six
  hours. Air cool. Very large cross sections should be aged for longer periods." Melting: "ATI employs
  double vacuum melting".

**F3. ATI: density and stiffness (table images)**
- Source: as F1, the per-grade "Physical Properties" tables.
- C-200: "Modulus of Elasticity 26.2 x 10^6 psi", "Density .289 lbs/cu. in. (8.0 g/cc)". C-250: 27.0 x
  10^6 psi, 8.0 g/cc. C-300: 27.5 x 10^6 psi, 8.0 g/cc. C-350: "29 x 10^6 psi", ".292 lbs/cu. in. (8.1
  g/cc)". (181 / 186 / 190 / 200 GPa, derived.)

**F4. Carpenter NiMark T-250: the cobalt-free grade, with density, modulus and corrosion rating**
- Source: Carpenter Technology, "NiMark T-250" datasheet (no date printed),
  https://www.carpentertechnology.com/hubfs/Data%20Sheets/CT_NiMark_T-250_Datasheet.pdf ; read 2026-12-16.
  Alloy-finder page https://www.carpentertechnology.com/alloy-finder/nimark-t-250 (page reader).
- Composition (type analysis): "Nickel 18.00-20.00 %", "Molybdenum 2.75-3.25 %", "Titanium 1.30-1.45 %",
  "Cobalt Max. 0.50 %", "Aluminum 0.05-0.15 %", "Carbon Max 0.030 %". Specifications "AMS 6519;
  MIL-S-47319A".
- Quote: "NiMark T-250 contains no cobalt and less molybdenum than NiMark 250 to reduce raw material cost
  without sacrificing mechanical strength or toughness." Markets include "Missile and rocket motor cases".
- Typical aged bar (0.25 or 0.50 in gauge, normalized, solution annealed, aged 900 F 6 h): longitudinal
  0.2% yield "264 1820" (ksi, MPa), ultimate "276 1903"; transverse "260 1793" / "274 1889".
- Physical: density "0.290 lb/in3 8027 kg/m3"; modulus "27.5 x 10^6 psi 189.6 x 10^3 MPa".
- Corrosion: "Like other 18% nickel maraging alloys, NiMark T-250 does not possess inherent corrosion
  resistance and requires protection. Conventional cathodic protection is not recommended due to hydrogen
  embrittlement concerns." Rating table: "Humidity Restricted". Welding: "NiMark T-250 is weldable."
- Extraction note: the datasheet's "Chemistry vs. NiMark 250" table came out of pdftotext shifted one row;
  realigned by meaning it gives NiMark 250 as Ni 17.00-19.00, Mo 4.60-5.20, Ti 0.30-0.50, Co 7.00-8.50.

**F5. Why the cobalt-free grades exist, and how far molybdenum can be cut (Inco patent, page reader)**
- Source: US 4,443,254 A, "Cobalt free maraging steel", inventor Stephen Floreen, assignee Inco Research
  and Development Center, filed 31 October 1980, granted 17 April 1984, Google Patents,
  https://patents.google.com/patent/US4443254A/en ; read 2026-12-16 (page reader).
- Quotes: "the price of cobalt has risen dramatically (reaching virtually prohibitive levels for steel
  manufacture)"; "some uncertainty attends the sources of supply". Claim 1: "about 17 to 19% nickel",
  "about 1 to 4% molybdenum", "about 1.25 to 2.1% titanium". "when the molybdenum content is less than
  about 1.5%, the titanium content should be 1.8% or more". Properties: "yield strength,
  240,000-250,000+ psi" (about 1,650 to 1,720 MPa, derived); "Charpy-V-Notch toughness, 10-15+ ft.lbs."

**F6. NASA Marshall: every 18Ni grade cracks under stress in humid air; humidity is worse than salt water**
- Source: T. S. Humphries and E. E. Nelson, "Stress Corrosion Cracking Susceptibility of 18Ni Maraging
  Steel", NASA TM X-64837, Marshall Space Flight Center, April 1974,
  https://ntrs.nasa.gov/api/citations/19740013023/downloads/19740013023.pdf ; read 2026-12-16.
- Abstract: "All grades of the maraging steel were found to be susceptible to SCC in varying degrees
  according to their strengths, with the lowest strength steel (grade 200) being the least susceptible and
  the highest strength steel (grade 350), the most susceptible to SCC."
- Results: "Grade 350 failed rapidly (<2-days) in salt water when stressed to 55 percent of yield".
  "High humidity caused more failures than alternate immersion in either salt or sea water".
  "other investigators have found that aerated distilled water and water saturated air causes SCC of
  maraging steels in relatively short periods". Grades 200 and 250 "failed in high humidity and MSFC
  atmosphere" though not in salt water up to 90% of yield. Humidity test: "98 percent relative humidity
  and a temperature of 316k (95F)" (sic).
- Toughness: "The KQ value in air of this steel was found to be 109 MN/m 2 %Fm (100 ksi\in.)" (OCR;
  109 MPa m^1/2, grade 250 plate). "The threshold value, KISCC, was found to be approximately 44 MN/m
  2 'fm (40 ksi!lin.) or 40 percent of the KQ value." (OCR; 44 MPa m^1/2.)
- Measured strengths (Table II): grade 250, 0.635 cm plate, longitudinal 1737 MPa tensile, 1717 yield;
  grade 350 bar 2432 / 2365 MPa.
- Also: "Although maraging steels are more resistant to rusting than most of the non-corrosion resistant
  steels, some type of protective coating is normally used for prolonged service life."

**F7. Why maraging steel was used for rocket motor cases, and its cost (McDonnell Douglas for NASA, 1973)**
- Source: L. J. Pionke and K. C. Garland, "Evaluation of Shuttle Solid Rocket Booster Case Materials",
  McDonnell Douglas Astronautics report MDC E0891, contract NAS8-27270, 28 December 1973,
  https://ntrs.nasa.gov/api/citations/19740012287/downloads/19740012287.pdf ; read 2026-12-16 (OCR text,
  scan errors corrected in square brackets).
- Quotes: "These steels combine a high strength-to-weight ratio with [good] fracture toughness and
  weldab[i]lity." "The ductile marten[si]te obtained after a[nneali]ng at [1116]°K (1550°F) allows these
  alloys to be readily formed and welded, after which a simple a[g]ing treatment produces full strength."
  "Mara[gi]ng steels are, however, much more expensive than the low alloy steels." "An 18 percent nickel
  200 grade maraging steel was selected for use on a jo[i]nt Air Force - NASA Program in 1962 to fabricate
  a 660 cm (260 inch) diameter booster".
- Conclusions: "the corrosion and stress corrosion resistance of 18 Ni maraging steel is superior to that
  of D6AC steel when exposed to synthetic sea water." Under simulated booster service "both D6AC and 18 Ni
  maraging steel will survive approximately 15 missions prior to failure".
- Composition table (Table 2-2) gives 18Ni 250 grade as Ni 17.0-19.0, Co 7.0-8.5, Mo 4.6-5.2, Ti 0.3-0.5.

**F8. The 260-inch welded maraging motor case failed at 56% of proof pressure (NASA, 1966)**
- Source: J. E. Srawley and J. B. Esgar, "Investigation of Hydrotest Failure of Thiokol Chemical
  Corporation 260-Inch-Diameter SL-1 Motor Case", NASA TM X-1194, Lewis Research Center, 1966 (NTRS date),
  https://ntrs.nasa.gov/api/citations/19660005419/downloads/19660005419.pdf ; read 2026-12-16 (the
  extraction spaced every letter; spaces removed).
- Quotes: "The Thiokol Chemical Corporation 260-inch-diameter SL-1 motor case failed during hydrotest at
  a pressure of 542 pounds per square inch, which was about 56 percent of proof pressure. The motor case
  was constructed of 250 grade maraging steel plate joined mostly by submerged arc automatic welding."
  "The fracture toughness of the submerged arc welds was inadequate to tolerate crack-like defects as
  large as those that occurred in the motor case." "it is reasonably certain that their formation was a
  consequence of the TIG weld repairs to the original welds." Non-destructive testing methods "were much
  less sensitive and reliable than expected".
- Design basis: "The case design was based on a plate yield strength of 230 000 psi and a weld efficiency
  of 90 percent for a design strength in the welds of 207 000 psi. Using a factor of safety of 1.3 for the
  welds resulted in a nominal plate thickness of 0.730 inch in the cylindrical section". (1,586 MPa plate,
  1,427 MPa weld, 18.5 mm, derived.) "The Thiokol cases were designed by the Space Booster Division of
  Thiokol Chemical Corporation and manufactured by the Newport News Shipbuilding and Dry Dock Company."
  "Thiokol selected the 250 grade air-melted maraging steel."

### B. Comparison alloys

**F9. Ti-6Al-4V (Grade 5)**
- Sources: TIMET, "TIMETAL 6-4, 6-4 ELI & 6-4-.1Ru" datasheet (no date printed; cites ASTM B265-95a),
  https://www.timet.com/documents/datasheets/alpha-and-beta-alloys/timetal-6-4.pdf ; and ATI, "ATI
  Ti-6Al-4V, Grade 5" technical data sheet, VERSION 1 (1/31/2012),
  https://www.atimaterials.com/Products/Documents/datasheets/titanium/alloyed/ati_6-4_tds_en_v1.pdf ;
  both read 2026-12-16.
- TIMET Table 3, minimum, sheet and plate 0.025-1.000 in, annealed, ASTM B265: UTS "130 (895)", 0.2% YS
  "120 (828)" ksi (MPa), elongation 10%. Density "4.42 g cm-3"; Young's modulus "15.5-17.7 Msi 107-122
  GPa". "weldable by various methods provided the joint area is clean before welding. In most of the
  welding methods, an inert gas or vacuum environment is required during welding." "highly resistant to
  general corrosion in sea water". "moderately high tensile strength, good fatigue strength, with
  intermediate fracture toughness" (no K_IC number given).
- ATI: "Density: 0.160 lbs/cu. in.; 4.47 gm/cc". Applications include "pressure vessels; rocket engine
  cases". "Precautions must be taken to prevent oxygen, nitrogen, and hydrogen contamination."
- Composition (ATI table image, "% w/w"): Al 5.50-6.75, V 3.50-4.50, Fe max 0.30, O max 0.20, N max 0.05,
  C max 0.10, H max 0.0125.

**F10. Aluminium 2219 (Space Shuttle's first external tank, ISS modules)**
- Source: R. F. Muraca and J. S. Whittick, "Materials Data Handbook: Aluminum Alloy 2219 (2nd Edition)",
  Western Applied Research & Development for NASA Marshall, March 1972,
  https://ntrs.nasa.gov/api/citations/19720022811/downloads/19720022811.pdf ; read 2026-12-16.
- Tabular abstract: "Al-6.3Cu-0.3Mn-0. 18Zr-0.1V-0.06Ti"; "Density--- 2.84 g/cm3 at room temperature";
  "Weldability --- Excellent (fusion and resistance methods)"; "Alloy has good mechanical properties at
  cryogenic temperatures and at elevated temperatures up to 600°F (316°C). Recommended for applications
  requiring high strength weldments." E (tension) "10.6 x 10 6 psi" (73 GPa, derived).
- Aluminum Association tensile limits for sheet and plate (Table 7.161; the extracted table lost its
  temper labels; the T87 rows are the last block by the order of tempers): 0.250-1.000 in, Ftu min 64.0
  ksi, Fty min 51.0 ksi (441 / 352 MPa, derived). (The repo's sizes README used 2219-T851 at 317 / 427 MPa.)

**F11. Aluminium-lithium 2195 (Super Lightweight Tank)**
- Source 1: NASA Marshall, "NASA Facts: Super Lightweight External Tank", FS-2005-04-025-MSFC, April 2005,
  https://www.nasa.gov/sites/default/files/113020main_shuttle_lightweight.pdf ; read 2026-12-16.
  Quotes: "The original version of the External Tank was made of aluminum alloy 2219." "Al-Li 2195 is
  composed of 1 percent lithium, 4 percent copper, 0.4 percent silver, and 0.4 percent magnesium, with the
  remainder aluminum." "The 2195 aluminum-lithium alloy is 30 percent stronger and 5 percent less dense
  than the original 2219 alloy used. It can be welded and withstands fractures to a temperature of minus
  423 degrees". Density 2.84 x 0.95 = 2.70 g/cm3 (derived).
- Source 2: The Aluminum Association, "Registration Record ... (Yellow Sheets)" errata page 9, file dated
  22 October 2019, https://www.aluminum.org/sites/default/files/2021-10/YellowSheets__Errata_OCTOBER222019_Page9.pdf ;
  read 2026-12-16 (the page itself is footed "9 October, 2019", page 9). Row: "2195-T8 Constellium 03/09/12 Sheet & Plate 0.125-0.499 Min6 82.0 78.0 6" and
  "Min9 80.0 76.0 6" (ultimate / yield, ksi; 565 / 538 MPa longitudinal, derived). The 2195-T34 plate
  row (Rio Tinto) covers 0.500-2.250 in at only 52.0 / 36.0 ksi; on this errata page no T8 row is thicker
  than 0.499 in (other Yellow Sheets pages were not read).

**F12. Aluminium 7075 (strongest common aluminium, not for welded hulls)**
- Source: R. F. Muraca and J. S. Whittick, "Materials Data Handbook: Aluminum Alloy 7075 (2nd Edition)",
  for NASA Marshall, April 1972, https://ntrs.nasa.gov/api/citations/19720022809/downloads/19720022809.pdf ;
  read 2026-12-16.
- Quotes: "Al-5.6Zn-2.5Mg-1.6Cu-0.3Cr"; "Density ... 2.80 g/cm3 at room temperature"; "Fusion methods not
  recommended; resistance methods satisfactory in all heat treated tempers if proper procedures are
  employed." "Alloy is resistant to stress-corrosion cracking in T73 temper." Typical T6 values in the
  (jumbled) abstract: 83.0 ksi tensile, 73.0 ksi yield (572 / 503 MPa, derived).

**F13. 304L stainless steel**
- Source: ATI, "ATI 302/ATI 304/ATI 304L/ATI 305" technical data sheet, VERSION 1 (2/17/2014),
  https://www.atimaterials.com/Products/Documents/datasheets/stainless-specialty-steel/austenitic/ati_302_304_304l_305_tds_en1_v1.pdf ;
  read 2026-12-16.
- Minimums "required by ASTM A 240, and ASME SA-240", 304L: 0.2% yield "25,000" psi / "170" MPa;
  ultimate "70,000" psi / "485" MPa; elongation 40%. "Density: 0.285 lb/in3 (7.90 g/cm3)".
- "The fatigue strength for austenitic stainless steels, as a group, is typically about 35 percent of the
  tensile strength." SCC: these alloys "are the most susceptible of the austenitic stainless steels to
  stress corrosion cracking (SCC) in halides because of their relatively low nickel content. Conditions
  which cause SCC are: (1) presence of halide ions (generally chloride), (2) residual tensile stresses, and
  (3) temperatures in excess of about 120°F (49°C)." "ATI 304L alloy is used for welded products".

**F14. High-strength low-alloy and 9% nickel plate (pointer plus one new item)**
- Already sourced in the repo, not redone: S355 (355 MPa thin, 295 MPa at 100-150 mm; tensile 470 to
  630), S690QL (630 MPa yield, 710 to 900 MPa tensile at 100-200 mm), ASTM A514 (690 MPa class)
  (F-structure F1 to F3); Strenx P700 (drum-limits F3).
- New, relevant because asteroid metal is about Fe-8Ni (F21): 9% nickel cryogenic plate. voestalpine,
  "Nickel plates" page (no date; © 2026), https://www.voestalpine.com/stahl/en/Products/Heavy-plates/Nickel-plates ,
  read 2026-12-16 (page reader): grades "X7Ni9 A/SA 553 Type 1"; "9% nickel steels: 5-60 mm"; "They are
  used for the transport of liquefied natural gas (LNG) and liquefied petroleum gas (LPG)." No strengths on
  the page. ASTM A553 Type I yield at least 585 MPa and tensile 690 to 825 MPa: **search summary only**
  (TotalMateria via search; the ASTM standard is paywalled). Derived with those numbers: s_w about 345
  MPa, so at 2.5 km it behaves like S690QL (about 1.7 m for air alone).

### C. What real and studied habitats chose

**F15. NASA SP-413 (Stanford torus): aluminium assumed, titanium preferred if it could be refined**
- Source: R. D. Johnson and C. Holbrow (eds.), "Space Settlements: A Design Study", NASA SP-413, 1977
  (1975 summer study), chapter 4 and its appendix A, as hosted by the National Space Society,
  https://nss.org/settlement/nasa/75SummerStudy/Chapt4.html and .../4appendA.html ; read 2026-12-16.
- Quotes: "Throughout, aluminum is assumed as the principal structural material." "Although aluminum is
  chosen as our basic structural material, a decision to refine titanium might have some special
  advantages." "use of titanium for structure would result in significant savings in the total amount of
  refined material because, although more difficult to form and fabricate, its strength-to-mass ratio is
  greater than that of the other metals available." "It is chosen as the principal structural material
  only because information concerning titanium processing is somewhat less definite and, in particular,
  the magnetic separation technique for lunar ilmenite has not yet been demonstrated." "Aluminum,
  titanium, magnesium and iron are all potential construction materials."
- Appendix A, Table 4-4 (ultimate / yield / working MPa, density 10^3 kg/m3): aluminium cold-form wire or
  plate 455 / 352 / 234, 2.65; titanium "Ti 5 Al 2.5 Sn" cold formed 1030 / 931 / 620, 4.54; steel cold
  drawn 1380 / 1240 / 830, 7.8. "A safety factor of 1.5 is applied to the yield stress to give safe
  working values." Alloys were "chosen to give good weldability, corrosion resistance, and forming
  properties."

**F16. SP-413: the torus shell is 2.1 cm of aluminium, with a separate, almost still shield**
- Source: SP-413 chapter 5, https://nss.org/settlement/nasa/75SummerStudy/Chapt5.html ; read 2026-12-16.
- Quotes: "the shell has a skin thickness of 2.1 cm." "The shell of the torus is designed to resist loads
  of 50 kPa of atmospheric pressure and the centrifugal forces of its own mass as well as 530,000 t of
  internal mass. Including the ribbed portion, the mass of the aluminum shell is 156,000 t." "Passive
  shielding against cosmic rays is a separate, unconnected shell with a gap of approximately 1-1/2 m
  between it and the torus." "The shield, 1.7 m thick, is constructed from large "bricks" of fused
  undifferentiated lunar soil held together by mechanical fasteners." "If the shield is used as a reaction
  mass during spin-up of the torus it would counter-rotate at approximately 0.07 rpm; the relative velocity
  between the shield and the torus, would thus be about 100 m/s." Table 5-2 ("SUMMARY OF HABITAT
  COMPONENT MASSES"): shield 9,900,000 t, torus shell 156,000 t.

**F17. O'Neill 1974: steel cables at 150,000 psi for a 3.2 km radius cylinder**
- Source: G. K. O'Neill, "The Colonization of Space", Physics Today 27(9):32-40, September 1974, as
  reproduced by the National Space Society,
  https://nss.org/the-colonization-of-space-gerard-k-o-neill-physics-today-1974/ ; read 2026-12-16.
- Quotes: "Because the Moon is a rich source both of titanium and of aluminum, it is likely that these
  metals will be used extensively in the colonies. For conservatism, though, the calculation of the
  cylinder structure has been based on the use of steel cables". "If we use 1920’s steels, hardened to
  bring the yield point to 90% of the ultimate strength, and work at 75% of the yield point, the working
  stress can be 152,000 psi. If we take T as 150,000 psi and R as 3200 meters, the averaged surface mass
  density is 7.5 tons per square meter." "Considerably larger values of R would result from the extensive
  use of titanium in the structure". "For eight tons per square meter of surface density and a tensile
  strength of 300,000 psi, R would be 16 km".
- Derived: 150,000 psi = 1,034 MPa working stress, a safety margin of only about 1 / (0.75 x 0.9) = 1.5
  on ultimate; steel's self-weight stress at 3,200 m is about 246 MPa.

**F18. MIT 1976 prototype colony: steel, not aluminium; AISI 4130 chosen**
- Source: "A Systems Design for a Prototype Space Colony", MIT Department of Aeronautics and Astronautics
  student design project, spring 1976, hosted by the Space Studies Institute,
  https://ssi.org/wp-content/fbs/1976-mit-sysdesign/315/ , /316/ , /317/ , /333/ , /365/ , /403/ ; read
  2026-12-16 (OCR text of scanned pages).
- Quotes (SSI pages 315 and 317, printed 7.10 and 7.12): "for the pressurization loads alone 10 times the required steel thickness is
  needed for an aluminum structure. This ratio increases to about 15 for the stresses associated with an
  operational colony. The unwieldly nature of such a thick hull and the cost involved with transporting
  approximately 3.5 times the material to do the same job signifies that steel will be our main structural
  material." "Ausformed steel possesses an
  extremely high Klc' equal to 200 ksi/In or better" but it "is extremely orthotropic", "so a more
  conservative choice was adopted in the form of AISI 4130 steel. The relatively high Klc of from 70-100
  ksi/In and its reasonable yield stress of approximately 1.03 x 10 9 N/m£ (150,000 psi) make 4130 an
  acceptable alternative. Important too is the fact that 4130 contains only about 2% alloying elements
  (that is, those not available on the Moon)." Crack stoppers of "HY-80 or HY-100" between plates.
- SSI page 365 (printed 7.60): "To compute the Fail Safe stress level, simply divide the material yield
  stress by 2.1." giving "4.924xl08 N/m 2 = 71,400 psi" (OCR; 492 MPa); "a thickness of 4 cm for the inner and outer hulls, and 3 cm for the bulkheads appears to be
  reasonable if an initial flaw size of 0.1 in can be guaranteed." SSI page 403 (printed 7.D8): aluminium needs "at least 10
  times" the steel thickness to meet Leak Before Break, "the use of aluminum in the hull is clearly
  [disadvantageous] from the standpoint of efficient mass utilization." The hull equation on SSI page 333 (printed 7.28) uses
  a density of 7870 kg/m3 and 5,000 kg/m2 of shield.

**F19. Kalpana One (2007): shielding inside the spinning hull; no alloy named (negative)**
- Source: Al Globus, Nitin Arora, Ankur Bajoria, Joe Straut (so spelled in the PDF), "The Kalpana One Orbital Space Settlement Revised",
  2007, National Space Society, https://nss.org/kalpana-one-space-settlement/ and PDF
  https://nss.org/wp-content/uploads/2017/07/Kalpana-One-2007.pdf ; read 2026-12-16.
- Quotes: "Up to ten tons of lunar/NEO regolith radiation shielding per square meter is placed inside the
  hull requiring greater hull strength relative to older designs but eliminating a major failure mode."
  "Ten tons of imported matter per square meter on the inside of the hull for radiation shield implies a
  total mass for Kalpana One of perhaps seven million tons." "While an opaque strong material readily
  available from lunar or NEO materials should be used for most of the hull". "Cables passing completely
  through the interior can reinforce the hull and reduce hull material strength requirements."
- Negative: neither the HTML nor the 2007 PDF names a hull alloy or a hull thickness; the PDF text never
  contains the words "steel", "aluminum", "titanium" or "alloy" (searched). The 2006 AIAA paper
  (AIAA-2006-2183) was not reached.

**F20. ISS pressurized modules: 2219-T87 aluminium, waffle-stiffened, 3 to 5 mm walls**
- Source: B. E. P. Lutz and C. J. Goodwin (Meyer Analytics), "Catastrophic Failure Modes Assessment of
  the International Space Station Alpha", NASA CR-4720, February 1996,
  https://ntrs.nasa.gov/api/citations/19960017822/downloads/19960017822.pdf ; read 2026-12-16.
- US common module (Hab and Lab): "Shell with a Stiffened Waffle-Skin Construction", "Internal Radius =
  83.0 inch", "Pressure Wall Minimum Thickness, h = 0.188 inch", "Waffle-Grid Pitch Spacing = 20.95 inch",
  "Material: Alumninum Alloy 2219-T87" (sic). ESA MPLM cylinder (figure label garbled in the text layer; the
  drawing reads "Cells (skin 0.118" thick)"), isogrid, 14.9 psia, 2219-T87. NASDA JEM PM: "Shell Thickness within Cells = 0.126 inch", "Internal Pressure = 14.9 psia",
  2219-T87. (4.8 / 3.0 / 3.2 mm; radius 2.11 m, derived.) Fracture toughness of thin 2219-T87: "a lower
  shelf mean value of 83.5 KSI-in" and "an upper shelf mean value of 93.8 KSl-in" (plane stress, 0.100 in
  specimens; "thicker test specimen ... will yield much lower values").
- Negative: the report does not state the Russian FGB shell alloy in its text.

### D. Asteroid metal as alloy feedstock

**F21. Iron meteorites: nickel and cobalt**
- Source: B. Mason, "Data of Geochemistry, Sixth Edition, Chapter B. Cosmochemistry, Part 1. Meteorites",
  USGS Professional Paper 440-B-1, 1979, https://pubs.usgs.gov/pp/0440b-1/report.pdf ; read 2026-12-16.
- Quotes: "The vast majority contain between 5 percent and 11 percent nickel." Cobalt: "Levering and
  others (1957) found cobalt in 88 iron meteorites to range from 0.38 to 0.92 percent with an average of
  0.51 percent. Moore, Lewis, and Nava (1969) analyzed 100 irons and found a range of 0.32-1.02 percent."
  "cobalt is concentrated in kamacite, which usually contains two to five times as much Co as the
  associated taenite." Copper "in 67 irons ... a range of 74-360 ppm (mean 172 ppm)".
- Agrees with the repo's average iron meteorite (slag A5: Fe 90.6, Ni 7.9, Co 0.5 wt%; Cu 150 ppm).

**F22. Iron meteorites: molybdenum is a few parts per million**
- Source: as F21.
- Quote: "Smales, Mapper and Fouche (1967) determined molybdenum in 67 irons, and found a narrow range,
  2.2-24.5 ppm, with a mean of 7.2 ppm. Fifty-eight of these meteorites were in the restricted range
  4.1-8.6 ppm". Chondrites (Table 53, Case and others 1973): means 1.1 to 2.0 ppm by class; chondrite metal
  "contained 7-10 ppm". Exception: "minute grains of Mo-rich alloy (Mo as high as 26 percent) in the
  Allende (C3) chondrite."

**F23. Iron meteorites: chromium, carbon, phosphorus; titanium not reported**
- Source: as F21.
- Chromium: "Chromium is generally in trace concentration in the metal phase of iron meteorites. Levering
  and others (1957) measured this element in 88 irons and found a range of < 1-2,360 ppm and an average of
  37 ppm; Smales, Mapper, and Fouche (1967) measured 66 irons and found a range of < 5-2,441 ppm, with an
  average of 115 ppm."
- Carbon: "Within the metal phases the carbon is in solid solution in the taenite (0.1-0.5 percent) in
  preference to the kamacite (<0.01 percent), according to Buchwald (1975)." Table 15 (Moore, Lewis and
  Nava 1969, samples avoiding graphite and cohenite): medians 0.007 to 0.030 wt% by class.
- Phosphorus: "Much of the phosphorus is present as schreibersite, (Fe,Ni) 3P, frequently as macroscopic
  inclusions"; total estimated at "0.50-1.3 percent P".
- Titanium: no iron-meteorite metal value found; titanium sits in silicate and oxide minerals ("most of
  the titanium in meteorites is dispersed in the more abundant minerals"). Negative finding.

**F24. Derived: maraging recipes against asteroid metal (per tonne of alloy)**
- From F2 (ATI nominal) and F21, F22 (iron meteorite averages: Ni 7.9%, Co 0.51%, Mo 7.2 ppm):
  - Ni 185 kg: from about **2.3 t** of asteroid metal.
  - Co, C-250 (7.5%, 75 kg): from about **15 t**; C-350 (12%): about 24 t. T-grades need none.
  - Mo, C-250 (4.8%, 48 kg): from about **6,700 t**; T-250 (3.0%): about **4,200 t**; the patent's 1%
    floor (F5): about 1,400 t.
  - Ti, T-250 (1.4%): not in the metal at all (F23); it would come from ilmenite or silicates (F27).
  - Carbon must stay at or under 0.03% (F2), below taenite's 0.1-0.5% (F23), so asteroid metal would be
    refined, not used as cast.
- So nickel and cobalt are plentiful in metal asteroids; molybdenum and titanium are the elements a
  maraging recipe would have to find elsewhere. At 3.6 t/m2 of C-250 wall (table above, air plus floor
  load), the hull holds about 170 kg of Mo per square metre.

**F25. Meteoritic iron-nickel as a structural material: little studied (mostly negative)**
- OSTI record: R. N. Mulford (LANL) and B. El-Dasher (LLNL), "Mechanical properties of several
  iron-nickel meteorites", LA-UR-11-00089, International Symposium on Plasticity, January 2011,
  https://www.osti.gov/biblio/1045426-mechanical-properties-several-iron-nickel-meteorites ; read
  2026-12-16 (page reader; publication date 6 January 2011). Abstract only, paraphrased by the page reader:
  the meteorites' layered (lamellar) iron-nickel structure was probed by indentation, and an earlier
  Canyon Diablo test found "the strength of the composite was higher by almost an order of magnitude" than
  laboratory-made samples, put down to intense work hardening. No strength numbers in the record.
- Search summary only: a 2021 Scientific Reports micro-tensile study of Canyon Diablo gives taenite yield
  about 935 MPa at about 65% elongation and kamacite about 350 MPa; not read (nature.com disallows
  ClaudeBot and anthropic-ai). A Gibeon iron tensile strength of about 41.4 kg/mm2 (about 406 MPa, derived),
  described as comparable to an iron-nickel pressure-vessel steel: search summary only; the result
  pointed to a University of Hawaii eVols document (probably Buchwald's Handbook of Iron Meteorites, not
  confirmed), whose host serves a browser challenge.
- Search summary only: Planetary Resources and 3D Systems showed a small part printed from Campo del
  Cielo meteorite metal in January 2016 (space.com returned 403; geekwire disallows ClaudeBot).
- **Negative: no source found that studies meteoritic iron-nickel as maraging-steel feedstock**, or any
  maraging alloy made from asteroid metal.

**F26. What carbonyl refining separates**
- Source 1: J. S. Lewis (per NTRS and the repo's B-industry F18; the PDF names only the laboratory),
  "Extraction of Volatile and Metals From Extraterrestrial Materials", Lunar and Planetary Laboratory, The
  University of Arizona, for NASA's Space Engineering Research Center (SERC), source date 1990,
  https://ntrs.nasa.gov/api/citations/19910015913/downloads/19910015913.pdf ; read 2026-12-16 (also in
  repo B-industry F18, which quotes other sentences).
  Quotes: "The compounds formed, principally iron pentacarbonyl and nickel tetracarbonyl, are weakly
  bonded, can be readily separated from each other by distillation, and can also be readily separated into
  their component elements by gentle thermal decomposition (or by isothermal pressure reduction).
  Separation of ferrous metals is not practical in any operation involving melting of a metal mixture."
  "This is very desirable, because it permits the formulation of a wide variety of alloy compositions."
  "volatilization of pure samples of iron and nickel (and possibly cobalt, if we are confident in the
  reliability of the system at the high pressures necessary for cobalt carbonyl formation)".
  "Platinum-group metal extraction from the carbonyl volatilization residues". "The ideal materials for the
  system construction are brass and aluminum, which are completely invulnerable to carbonyl attack."
  "Safety is paramount in handling carbonyls, because they are highly toxic."
- Source 2: D. F. Bowersox (LANL), "Processes for Metal Extraction", in NASA SP-509 "Space Resources"
  vol. 3 (1992), hosted by NSS, https://nss.org/settlement/nasa/spaceresvol3/procme1.htm ; read
  2026-12-16. Quotes: "The carbonyl process would separate iron (or nickel or other metals) from titania
  (TiO2) or titanium metal". "This well- known method is compact and requires very little power."
- Not found: whether molybdenum (which also forms a carbonyl) stays in the residue under nickel and iron
  carbonyl conditions. No whole-plant energy per tonne was found; the repo holds only the reaction heat
  (B-industry F21: 755 kWh/t Ni, 871 kWh/t Fe) and Inco's plant conditions (F20).

### E. Making titanium, aluminium and carbon fibre off Earth

**F27. Titanium: Kroll about 50 kWh/kg; FFC-Cambridge about 17 to 33 kWh/kg (page reader)**
- Source: D. Hu, A. Dolganov, M. Ma, B. Bhattacharya, M. T. Bishop, G. Z. Chen, "Development of the
  Fray-Farthing-Chen Cambridge Process: Towards the Sustainable Production of Titanium and Its Alloys",
  JOM 70(2):129-137, published 1 December 2017, PubMed Central https://pmc.ncbi.nlm.nih.gov/articles/PMC6956875 ;
  read 2026-12-16 (page reader).
- Quotes: "despite an acceptable level of energy consumption (ca. 33 kWh/kg Ti versus ca. 50 kWh/kg Ti for
  the Kroll process)"; "the energy consumption and current efficiency for extracting titanium with 1900
  ppm oxygen were 21.5 kWh/kg and 32.3%"; with an inert anode "can be ca. 17 kWh/kg Ti and ca. 40%,
  respectively"; target "should reach 12.5 kWh/kg and 50%"; "the current efficiency is still low (e.g.,
  15% to achieve ≤ 3000 ppm oxygen in Ti)"; "it only needs 1.66 kg of TiO2 to produce 1 kg of titanium
  whereas 4 kg of TiCl4 is required for the same yield". Kroll: "a labour and energy intensive multi-step
  semi-batch process" (abstract); the introduction says "inherently labor- and energy-intensive".
- This confirms, from the page itself, the Kroll figure the repo had only from a search snippet
  (F-structure F13).
- Lunar route context: SP-413 (F15) would get titanium from ilmenite, "FeTi03"; Bowersox (F26) describes a
  calcium-reduction pyrochemical route with salt recycling, no energy figure.

**F28. Aluminium: SP-413's lunar plant, and why asteroids are a poor source**
- Source: SP-413 chapter 5 (as F16). Route: "melt-quench-leach production of alumina followed by high
  temperature electro-winning of aluminum from aluminum chloride" (chapter 4). Plant "capable of producing
  about 150 t/day of aluminum, that is, about 54 kt/yr." Table 5-9 electrical power: "Electrolysis 70",
  "Carbon reform 40", "Other 5", "Total 115" MW. Table 5-10 solar heating: total 76 MW.
- Derived: 115 MW x 24 h / 150 t = **18.4 kWh of electricity per kg** plus 12.2 kWh/kg of solar heat.
  Earth's Hall-Heroult: 15.1 kWh/kg typical (repo B-industry F22).
- Asteroid aluminium: chondrites carry 8,370 to 11,800 ppm Al, 0.84 to 1.18 wt% (repo slag A1, Lodders,
  Space Science Reviews 217:44); iron-meteorite metal is not a source. The lunar highlands (anorthosite) are SP-413's source.
- Lithium for Al-Li 2195: not searched (out of scope; open question).

**F29. Carbon fibre: about 148 kWh/kg on site, from a nitrogen-bearing precursor**
- Source: U.S. DOE, "Bandwidth Study on Energy Use and Potential Energy Saving Opportunities in U.S. Carbon
  Fiber Reinforced Polymer Manufacturing", September 2017,
  https://www.energy.gov/sites/default/files/2019/05/f62/CFRP_bandwidth_study_2017_0.pdf ; read 2026-12-16.
- Table 3-1, current typical, per lb of finished carbon fibre: polymerization 50,756, spinning 83,664,
  oxidation/carbonization 83,966, finishing 10,414; "Total Energy Intensity for Carbon Fibers** 228,800
  374,013" (on-site, primary Btu/lb). "Facility energy data for carbon fiber production from a PAN
  precursor were provided by Oak Ridge National Laboratory (ORNL)".
- Derived: 228,800 Btu/lb = 532 MJ/kg = **148 kWh/kg** on site (242 kWh/kg primary); about 4 to 9 times
  FFC titanium (17 to 33 kWh/kg, F27) and about 8 times lunar aluminium's electricity (F28). PAN
  (polyacrylonitrile, (C3H3N)n) is about 26% nitrogen by mass (derived, 14/53), and asteroid nitrogen is
  scarce (repo B-industry F3: Bennu 0.23 to 0.25 wt% N).

### F. Basalt fibre composite

**F30. Unidirectional basalt/epoxy: 1,310 MPa along, 49.8 MPa across (page reader)**
- Source: D. Plappert, G. C. Ganzenmüller, M. May, S. Beisel, "Mechanical Properties of a Unidirectional
  Basalt-Fiber/Epoxy Composite", Journal of Composites Science 4(3):101, 29 July 2020, doi
  10.3390/jcs4030101, https://www.mdpi.com/2504-477X/4/3/101/htm ; read 2026-12-16 (page reader).
- Prepreg CM-Preg T-B-300/280 CP003, 17 μm basalt filaments, fibre areal weight 300 g/m2: "This resulted in a fiber volume
  density of 60%." Table 2: 0° tensile strength 1310 ± 34 MPa (the Results text says "1310 ± 43 MPa"); 0° modulus 44.3 ± 2.3 GPa; 90° tensile
  49.8 ± 5.5 MPa; 90° modulus 11.9 ± 1.2 GPa; 0° compressive 776 ± 25 MPa; 90° compressive 135 ± 6 MPa. "unidirectional basalt fiber
  composites are comparable to, or better than epoxy composites made from E-glass fibers." "However, BFRP
  performs less well than comparable carbon fiber composites". "performs slightly better than E-glass
  composites, but still not as good as S-glass composites". "Carbon fiber composites outperform basalt
  fiber composites significantly".
- Composite to fibre: 1,310 / 3,000 MPa (repo fibre, F-structure F8) = 44% (derived), below the "about
  half to 60 %" drop F-structure F8 carried over from carbon fibre.
- Density: **not reported** (negative). Derived 0.6 x 2,630 + 0.4 x 1,200 = about 2,060 kg/m3 (resin
  density assumed, as in the repo). A quasi-isotropic laminate strength of 441 ± 33 MPa from the same paper:
  search summary only.

---

## Negative findings (searched, not found)

- No numeric plane-strain fracture toughness (K_IC) for Ti-6Al-4V, 2195-T8 or the maraging grades in any
  maker datasheet read (TIMET says "intermediate"; ATI prints Charpy energies only). NASA's K_Q of 109 MPa
  m^1/2 for grade 250 plate (F6) is the only maraging toughness number read.
- No study of meteoritic iron as maraging feedstock, and no maraging alloy made from asteroid metal (F25).
- No titanium value for iron-meteorite metal (F23).
- No whole-plant energy per tonne for carbonyl refining (only reaction heat, repo B-industry F21).
- No measured density for a basalt/epoxy laminate (F30).
- Kalpana One 2007 names no hull alloy or thickness (F19).
- The ISS Russian modules' shell alloy is not stated in NASA CR-4720 (F20).
- No source for the thickest maraging plate ever rolled; the sources stop at the 260-inch case's 0.730 in
  plate (F8) and ATI's 6-inch square bar (F1).
- On the one Yellow Sheets page read, 2195-T8 is registered only for sheet and plate up to 0.499 in (F11);
  no thick-plate T8 data found.
- DOE's titanium bandwidth study (energy.gov, read) has a Kroll energy table, but its columns came out of
  the PDF scrambled, so no number was taken from it.

## Hosts refused or not readable

- nickelinstitute.org (Inco publication 4419, "18% Nickel Maraging Steel: Engineering Properties"):
  robots.txt disallows ClaudeBot and anthropic-ai. Not read.
- matweb.com: disallows ClaudeBot and anthropic-ai. Not read.
- nature.com (Scientific Reports 2021 meteoritic iron tensile study): disallows ClaudeBot and anthropic-ai.
- geekwire.com, globalsecurity.org: disallow ClaudeBot and anthropic-ai.
- nottingham-repository.worktribe.com: disallows all three agents.
- link.springer.com: not tried, because the repo's earlier notes record it as refusing automated reads
  (F-structure F15: "cookie-handshake redirect").
- outokumpu.com (stainless data): robots.txt answered 403, so its rules could not be read; not used.
- asm.matweb.com: timed out; not used.
- apps.dtic.mil: robots.txt answers 403 with an HTML block page, so no rules could be read; not used
  (NTRS copies were used instead).
- evols.library.manoa.hawaii.edu (probably Buchwald, Handbook of Iron Meteorites): browser challenge;
  not bypassed.
- carpentertechnology.com NiMark 250, 300 and 350 datasheet URLs: 404; the NiMark 250 page links only a
  safety data sheet. materialsdata.nist.gov aluminium PDF: 404.
- space.com: 403 to the fetch tool.
- everyspec.com MIL-HDBK-5J (allowed): a single 66.9 MB file, not downloaded; its successor MMPDS is
  paywalled. It would give design-allowable (A and B basis) values for every metal here.

## Open questions

1. Where would molybdenum come from? Maraging needs 3 to 4.8% Mo; asteroid metal holds 7 ppm (F24).
   Does Mo concentrate in carbonyl residues, and how large is that stream? Is there a Mo-free maraging
   steel (Fe-Mn based variants exist per a search summary; not read) strong enough for the hull?
2. Can a hull of 40 to 80 cm maraging plate be age-hardened at 480 to 510 C after welding, in place, at
   drum scale (F2, F7)? Or would the hull be built from many thinner welded layers, or plates plus cables
   (O'Neill's and Kalpana One's cables, F17, F19)?
3. Stress-corrosion: a maraging hull next to a 10 t/m2 water shield and humid farm air (F6). Coatings,
   dry-gas buffers, or a lower grade (200 is least susceptible) would each change the numbers.
4. Thick-section toughness and weld toughness for any high-strength choice: the 260-inch failure (F8)
   says inspection, not base-metal strength, set the real limit.
5. Design-allowable values (MMPDS A and B basis) rather than the typical and minimum values used here.
6. Lithium supply for Al-Li, and titanium supply at hull scale (F27, F28), compared with Mo for maraging.
