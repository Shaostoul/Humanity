# F: A ribbed glass roof close to the floor, instead of flat end caps

Research for [mothership-master-plan.md](../../../design/mothership-master-plan.md) section 3.21, written
2026-12-16.

The question (the operator, 2026-12-16, verbatim): "At the larger sizes I'm open to not having the
flat caps but instead domes or whatever over the ring somewhat close to the surface. Maybe like a
glass dome with ribbing for functionality and strength? Like transporting repair crews. I figure a
single smooth sheet of whatever glass isn't a good idea."

Design numbers taken from the brief: ring radius R = 7,765 m, axial width W = 9,318 m, 1 g at the
floor, air at 101.3 kPa (1 atm), wanted radiation shield about 10 t/m2.

Conventions. Quotes are word for word from the saved page or PDF text (pdftotext output had its
whitespace folded before checking; where OCR split letters or numbers, only the spacing was
normalised, and that is said where it happens). "(derived)" marks my own arithmetic; the inputs
and formulas are listed in the "Derived arithmetic" section near the end. "(search summary only)"
marks a figure I saw only in a search engine's summary, not on the source page. Every page and PDF
below was read on 2026-12-16 after its host's robots.txt was checked.

---

## Short answer

1. **The operator's instinct is what every real pressure window already does.** No crewed window
   uses one big sheet. NASA's glass standard requires two pressure panes (either able to hold the
   air alone), a sacrificial outer pane against micrometeoroids, removable protective surfaces, and
   panes that can be swapped during normal servicing (F5). The largest pane ever flown, the ISS
   Cupola's 80 cm top window, is two 25 mm pressure panes between a debris pane and a
   scratch pane (F1). NASA's own 1975 settlement study (SP-413) roofed its torus with glass on
   aluminium ribs: 2.8 cm glass across 0.5 m between ribs, at half an atmosphere (F26).
2. **Pane thickness grows in step with the gap between ribs, so ribs are what make glass possible.**
   At 1 atm, a glass strip clamped between ribs needs a thickness of roughly 4 to 8 percent of the
   rib spacing (derived): about 2 to 4 cm per pane at 0.5 m spacing, 4 to 8 cm at 1 m, 17 to 32 cm
   at 4 m. Glass mass per square metre rises with the spacing too. A single sheet kilometres across
   is not a structure at all. With two pressure panes at 1 m spacing the whole ring needs roughly
   0.09 to 0.16 billion tonnes of glass (derived), small beside a 10 t/m2 shield (4.5 billion
   tonnes over the same area, derived).
3. **Glass is weak in a way steel is not, and a humid farm is the worst case.** It breaks without
   warning from tiny surface flaws, and the flaws grow slowly under load when water vapour is
   present; for fused silica no stress has been found below which that growth stops (F6). NASA
   therefore designs glass to a factor of safety of 3.0 at the start of life, proof-tests panes
   to at least 3 times the stress at the maximum limit load, assumes 100 percent humidity, and
   multiplies the required life by 4 (F5). Decades of service over a humid farm make inspection and replacement a
   permanent job, not an accident plan.
4. **Windows in space get pitted all the time, so the roof needs a standing repair system.** Shuttle
   windows logged 1,385 impacts over 43 missions and 76 windows had to be replaced (F10); a Cupola
   pane carries a 7 mm chip (F3). A roof of about 450 square kilometres (derived) will be hit
   continuously. The real-world pattern for the operator's "transporting repair crews" is rails on
   the structure: the ISS robot arm's base rides a rail car along the truss to fixed worksites
   (F36), and a cradle running along the apex of Leipzig's 25,000 m2 vaulted glass hall lowers a
   cleaning robot onto the panes (F34).
5. **A roof tied down to the floor takes the air-pressure load off the hull.** Pressure pushes the
   roof toward the axis with about 10.3 t per square metre. A roof that is a full ring concentric
   with the floor would be squeezed in hoop compression (about 780 MN per metre, derived), which
   glass cannot carry, so the roof has to be held down by ties or walls to the floor, each bay
   bulging toward the axis, the way Tokyo Dome's air-held roof is held by 28 cables (F22) and the
   Eden Project's domes by ground anchors "like tent pegs" (F17). Tied that way, the roof and floor
   pull on each other and the hull's hoop load from air pressure drops from about 787 MN/m for a
   full drum to about 1 to 4 percent of that for a roof 30 to 300 m up (derived). Caveat: a 10 t/m2
   shield riding on the spinning structure adds about 760 MN/m of hoop load of its own (derived).
6. **If the shield is water lying on the glass, its weight nearly cancels the air pressure.** In
   1 g, 10.33 m of water weighs exactly 1 atm, so a 10 t/m2 water layer on the roof leaves a net
   push toward the axis of only about 0.4 to 0.7 t/m2 for a roof 30 to 300 m up (derived). The
   panes still have to carry a full atmosphere either way if the air or the water is ever lost.
   The view would be blue: through 10 m of pure water, 91 percent of 450 nm blue light survives but
   only 3 percent of 650 nm red and 0.2 percent of 700 nm (derived from Pope and Fry 1997, F28),
   which matters for crops that use red light.
7. **Glass itself shields little per centimetre.** NASA's window engineers say glass gives "little
   to no radiation shielding" (F4). Per tonne it shields like other silica (SP-413 gives silica's
   nuclear mean free path as 106 g/cm2, F27), so reaching 10 t/m2 with glass alone would take about
   4.5 m of it (derived). Fused silica barely darkens under radiation; ordinary optical glasses
   darken after a few thousand rads unless cerium-stabilised, and the cerium itself makes the glass
   somewhat more absorptive (F29).
8. **The pressure is hundreds of times larger than on any glazed or membrane roof on Earth.** 1 atm
   is about 340 times Tokyo Dome's 0.3 percent overpressure, 340 to 400 times an ETFE cushion's
   250 to 300 Pa, and 675 times the 150 Pa at which Biosphere 2's sealed glass leaked 65 percent of
   its air per year (derived; F22, F18, F20). ETFE and fabric can be liners, not the pressure
   boundary, and greenhouse-grade seals are far too leaky.
9. **Where end caps stay, domes beat flat plates by two orders of magnitude.** A flat head's
   thickness scales with its diameter times the square root of pressure over strength; a
   hemisphere's needs only pressure times radius over twice the strength (F38 to F40). For a 15.5 km
   cap the unstiffened flat plate would be roughly 120 to 220 times thicker than a hemispherical
   head (derived). A 2:1 ellipsoidal head needs about the same thickness as the cylinder wall.
10. **Making the glazing off Earth looks feasible for glass, poor for ETFE.** SP-413 proposed near
    pure silica glass from acid-leached lunar soil at about 1.9 MJ of heat per kg (derived from its
    plant figures, F31), but Apollo-soil glasses came out dark (F31). ETFE is about 59 percent
    fluorine by mass (derived) and carbonaceous chondrites hold only 92 ppm fluorine (F33), so each
    tonne of ETFE would need roughly 6,500 t of such rock fully processed (derived). Acrylic needs
    only carbon, hydrogen and oxygen (derived from its formula).

---

## A. Windows that hold air pressure in space

**F1. ISS Cupola: seven windows, four panes each, the top one 80 cm across.** ESA's Cupola page
says: "Six trapezoidal side windows and a circular top window 80 cm in diameter, making it the
largest window ever flown in space." Pane roles: "Each window has three subsections: an inner
scratch pane to protect the pressure panes from damage inside Cupola; two 25 mm-thick pressure
panes to maintain cabin pressure (the outer pane is a back-up for the inner pane); and a debris
pane on the outside to protect the pressure panes from space debris when the shutters are open."
Replacement: "The entire window or the individual scratch and debris panes can be replaced. To
replace an entire window, an astronaut would first fit an external pressure cover over the window
during a spacewalk." Shutters: "the shutters are closed to protect the glass from micrometeoroids
and orbital debris". Source: "Cupola", ESA, page's stated publication date 19 July 2001,
https://www.esa.int/Science_Exploration/Human_and_Robotic_Exploration/Node-3_Cupola/Cupola, read
2026-12-16. ESA's fact sheet lists the window materials as "Fused Silica and borosilicate glass",
"Manually operated shutters for each window (also serves as MDPS)." and "2 Window Change Out
Covers to support on orbit window assy replacement." Source: "Cupola" (fact sheet), ESA, stated
date 19 July 2001,
https://www.esa.int/Science_Exploration/Human_and_Robotic_Exploration/International_Space_Station/Cupola,
read 2026-12-16. Neither page says which pane is borosilicate, and neither gives a design pressure.

**F2. A check of the Cupola pane against plate theory (derived).** Treating one 25 mm pane as an
80 cm disc under 1 atm gives a peak bending stress of about 19.5 MPa if its edge were fully clamped
and about 31 MPa if simply supported (Poisson's ratio 0.17 assumed). NASA Glenn lists fused
silica's fracture strength as 80 MPa (F7), so the margin is roughly 2.6 to 4.1, in line with
NASA's factor of 3.0 (F5). This is only a plausibility check; real mounts sit between the two edge
cases.

**F3. A debris chip in a Cupola window.** ESA: Tim Peake's photo is "showing a 7 mm-diameter
circular chip gouged out by the impact from a tiny piece of space debris, possibly a paint flake or
small metal fragment no bigger than a few thousandths of a millimetre across." Peake: "glad it is
quadruple glazed!" Source: "Impact chip", ESA, 12 May 2016, https://www.esa.int/media/impact-chip,
read 2026-12-16.

**F4. NASA's own summary of window design (JSC thermal engineers, 2024).** "The inner window is a
boundary for the pressurized volume and is double paned (glass or plastic) for redundancy".
"However, glass is brittle and provides little to no radiation shielding for crew and internal
systems." "Glass panes lose strength over time and have no tolerance to surface damages like
scratches; even worse, there is no non-destructible means of determining actual strength of the
component." On newer craft: "Gateway windows will follow the Orion in using hybrid glass and
polymer panes (e.g., glass debris pane, acrylic scratch pane, internal and external pressure
panes)." Source: C. L. Worn, S. J. Taylor-Smith, A. A. Z. Howard, "Spacecraft Window Design from a
Thermal Perspective", NASA JSC, ICES-2024-415 (draft dated 2024-02-22 in its file name), NTRS
20240002302,
https://ntrs.nasa.gov/api/citations/20240002302/downloads/2024_02_22%20Draft%20of%20ICES%20Windows%20Paper.docx,
read 2026-12-16. The companion slides add: "ISS outermost "debris pane" is removeable/replaceable",
and on plastic panes, they "can be sensitive to environmental factors (radiation, atomic oxygen, UV)
causing degradation such as yellowing, sometimes flammable, and has the potential for creep."
Source: Worn, Howard, Taylor, "Spacecraft Window Design from a Thermal Perspective", TFAWS 2024,
26 to 30 August 2024, https://tfaws.nasa.gov/wp-content/uploads/TFAWS2024-PT-24.pdf, read
2026-12-16.

**F5. NASA-STD-5018, the governing standard for glass in crewed vehicles and habitats.** Scope:
"The requirements in this Standard also apply to all human-inhabitable structures built beyond
Earth's surface." and "This Standard does not apply to windowpanes made from non-brittle materials,
including plastics." Why the factors are high: "Glass and other brittle materials typically have
large scatter in material properties. Additionally, brittle materials are prone to sudden failure
without prior warning." The main rules, word for word:
- "Annealed glass shall be designed to a minimum ultimate factor of safety of 3.0 applied to the
  maximum combined limit load (section 4.3.9 of this Standard) at the beginning of life."
- "Annealed glass shall be designed to a minimum ultimate factor of safety of 1.4 applied to the
  maximum combined limit load (section 4.3.9 of this Standard) at the end of life."
- "A dynamic amplification factor of at least 2.0 shall be applied to the combined load (section
  4.3.9 of this Standard) for the assessment of a pressure pane failure event."
- "A life factor of 4 shall be applied to the design life to account for scatter."
- "The primary critical loading condition in windowpanes is typically the bending stress resulting
  from applied pressures."
- "Flaw growth properties assuming 100 percent moisture shall be used for all windowpane life
  predictions." and "The total flaw depth shall be assumed to be three times the measured visible
  flaw depth."
- "All vehicle/element windows that are or can be a part of the crew-inhabiting pressure shell
  shall have redundant pressure panes." and "The redundant and pressure panes shall be designed to
  maintain the vehicle/element internal pressure in the event that either pane fails."
- "In the event of a pressure pane failure or loss of the pressure redundancy function, an
  immediately available alternate means of restoring pressure redundancy shall be provided."
- "Where surface scratching, pitting, or staining cannot be prevented by other means, removable
  window protective surfaces shall be provided." and "A non-structural outer pane shall be provided
  to protect the pressure panes from damage caused by MM/OD impacts."
- "The proof factor shall generate a minimum of three times the stress associated with the
  maximum combined limit load." and "The proof factor shall be the results of these analyses or
  3.0, whichever is higher."
- "The vehicle/element windows or individual windowpane assemblies shall be designed to be replaced
  within the normal vehicle/element servicing timeframe during flights/missions or on the ground."

Source: NASA-STD-5018 w/Change 1, "Strength Design and Verification Criteria for Glass, Ceramics,
and Windows in Human Space Flight Applications", NASA, approved 2011-08-12, the copy read is
marked revalidated 2017-11-27,
https://standards.nasa.gov/sites/default/files/standards/NASA/Baseline-w/CHANGE-1/1/nasa-std-5018_revalidated.pdf,
read 2026-12-16 (a search result also lists a 2026-01-30 revalidation; search summary only).

**F6. Why glass life is the hard part (Bernstein, NASA JSC, 2007).** "In the space program, the
glass most commonly used is fused silica, for which no threshold stress has ever been determined.
Therefore, even at the lowest operating stresses, subcritical crack growth can be expected in fused
silica parts." On static fatigue: "the strength of any part will decrease over time at load when
water molecules are present in the operational environment." On ISS: "the windows that were required to
perform for the full 15 years of the ISS life had the lowest uncertainty factor at 1.1." On
redundancy: "glass windows in NASA spacecraft are always made redundant, so that a single pane
failure will not be catastrophic." On frames: "Experience over several major programs and vehicles
has demonstrated that 10% or more of the stresses in any window come from the secondary effects of
warping and deformation in the supporting structure." For very lightly loaded parts, "NASA permits
an alternative verification path which requires the hardware provider to demonstrate that the part
is at least five times stronger than the applied load." Source: K. S. Bernstein, "Structural
Design of Glass and Ceramic Components for Space System Safety", NASA JSC, 2007-05-14, NTRS 20070019378,
https://ntrs.nasa.gov/api/citations/20070019378/downloads/20070019378.pdf, read 2026-12-16.

**F7. Fused silica's properties (Salem, NASA Glenn, 2016).** "Fused silica has been the historical
material of choice:" (Apollo, Skylab, ISS, Shuttle, Orion). Its table row reads "Silica 2.2 72 0.75
24 80", that is density 2.2 g/cc, Young's modulus 72 GPa, fracture toughness 0.75 MPa m^0.5, crack
growth exponent 24, fracture strength 80 MPa. Also: "But why windows at all?! Psychological."
Source: J. Salem, "Fused Silica and Other Transparent Window Materials", NASA Glenn, ICACC,
2016-01-27, NTRS 20160010278,
https://ntrs.nasa.gov/api/citations/20160010278/downloads/20160010278.pdf, read 2026-12-16.

**F8. Shuttle windshield: three panes, chosen for redundancy and scratch tolerance.**
The 1972 design report: "The three-pane window concept was selected as the preferred window
configuration." "The inner pane is the primary pressure containing pane," and the middle pane
"serves as a redundant member for both the outer heat shield pane and the inner pressure pane."
Outer and middle panes fused silica, inner pane heat-tempered aluminosilicate; outer pane "32 by 25
inches", inner "23 by 16-1/2 inches". Strength: the redundant centre pane is "annealed fused silica
at an approximate allowable strength of 4000 psi" against 16,900 psi for tempered aluminosilicate
(OCR shows "16, 900"). "The 1.5 factor of safety was used." (OCR spacing normalised.) Heat-tempered
aluminosilicate was chosen for the pressure panes because it "would be significantly less
sensitive to scratches and flaws induced by handling than would chemically tempered glass" (OCR
spacing normalised), for an orbiter "aimed at 100 missions". On flaw tolerance: "Thus, the allowable flaw depth varies as the fourth power of the glass thickness under
the same pressure." (OCR letter spacing normalised.) Source: K. Hayashida, M. J. Suppanz, "Space
shuttle orbiter windshield system design and test", North American Rockwell, NASA-CR-112234,
November 1972, NTRS 19730007152,
https://ntrs.nasa.gov/api/citations/19730007152/downloads/19730007152.pdf, read 2026-12-16. This is
a design-phase report; flown pane thicknesses were not found (see Negative findings).

**F9. ISS windows and MMOD.** "None of these impacts have left more than a crater on the outer
pane." "External shutters often (not always) protect the glass from MMOD damage". The station had
"36 windows on nine different modules" in late 2019. Source: J. L. Hyde, E. L. Christiansen, D. M.
Lear, "Observations of MMOD Impact Damage to the ISS", NASA JSC, 2019-12-09, NTRS 20190033989,
https://ntrs.nasa.gov/api/citations/20190033989/downloads/20190033989.pdf, read 2026-12-16.

**F10. Shuttle window replacement history.** "Although 1385 impacts were recorded on the windows,
only 76 were large enough to cause the window to be replaced due to hypervelocity impact damage over
the 43 missions sampled for meteoroid/debris damage from" ... "STS-50 through STS-97." Why replace
a pitted pane: "In some cases, the impacts are large enough to require the window to be replaced,
because of the potential for flaw growth during subsequent launch/landing cycles." Source: J. L.
Hyde, E. L. Christiansen, R. P. Bernhard, J. H. Kerr, D. M. Lear, "A History of Meteoroid and
Orbital Debris Impacts on the Space Shuttle", Proc. 3rd European Conference on Space Debris, ESA
SP-473, August 2001,
https://conference.sdo.esoc.esa.int/proceedings/sdc3/paper/111/SDC3-paper111.pdf, read 2026-12-16.
The largest pit: STS-126's crater "spans 11.45 mm by 9.55 mm (Figure 4), with a maximum crater depth
of 0.62 mm." and "Based on the size of the excavated surface glass, this is the largest shuttle
window impact observed." Source: Orbital Debris Quarterly News Vol. 13 No. 2, NASA, April 2009, NTRS
20090017680, https://ntrs.nasa.gov/api/citations/20090017680/downloads/20090017680.pdf, read
2026-12-16. On one flight: "There were 14 MMOD impacts reported on the crew module windows" (STS-114;
Hyde, Bernhard, Christiansen, ODQN reprint, 2007-01-01, NTRS 20070003756,
https://ntrs.nasa.gov/api/citations/20070003756/downloads/20070003756.pdf, read 2026-12-16).

**F11. The Destiny laboratory window and the cost of a scratch pane.** Destiny's nadir window is an
optical-quality window of about 20 inches with debris, two pressure and scratch panes (search
summary only). NASA: "The arrival of the WORF has allowed astronauts to permanently remove a
protective, non-optical “scratch pane” on the window, which had often blurred images." Source: "We
Can See Clearly Now: ISS Window Observational Research Facility", NASA Science, 2011-03-04,
https://science.nasa.gov/earth/earth-observatory/iss-window-observational-research-facility/, read
2026-12-16. Lesson for a view roof: every protective layer costs optical quality.

## B. Big pressure windows on Earth

**F12. Airliner cabin windows: two structural panes, one of them a spare.** Regulation: "Internal
panes must be made of nonsplintering material." and "The windshield and window panels must be
capable of withstanding the maximum cabin pressure differential loads combined with critical
aerodynamic pressure and temperature effects after any single failure in the installation or
associated systems." Source: 14 CFR 25.775, via Cornell LII, amended through Amdt. 25-38 (1976),
https://www.law.cornell.edu/cfr/text/14/25.775, read 2026-12-16. The whole pressurised structure is
sized for the relief-valve pressure "multiplied by a factor of 1.33 for airplanes to be approved for
operation to 45,000 feet" (14 CFR 25.365(d), https://www.law.cornell.edu/cfr/text/14/25.365, read
2026-12-16). The FAA's guidance describes the panes ("a main" ... "load bearing pane and a fail-safe
pane), inner facing panes, protective coatings, and mounting structure.") and says "The designs with
the structural panes separated by an air gap usually are such that the fail-safe pane is not loaded
unless the main pane has failed." On glass: "The safety factors necessary for glass components are
significantly higher than for other materials used in aircraft construction due to the loss of
strength with duration of load, the variability in strength inherent in glass, and the thickness
tolerances and high notch sensitivity." Test shortcut: "a factor of 2.0 may be used (ultimate is
defined as 1.5 times the pressure load" defined in 25.365(d)). After the critical ply fails, the
load factors are "Glass 2.0 Stretched Acrylic 2.0 Cast Acrylic 4.0 Polycarbonate 4.0". Source: FAA
Advisory Circular 25.775-1, "Windows and Windshields", 2003-01-17,
https://www.faa.gov/documentLibrary/media/Advisory_Circular/AC_25_775-1.pdf, read 2026-12-16.

**F13. Record flat acrylic aquarium panels are 0.6 to 0.7 m thick.** Reynolds Polymer
Technology (maker): "The largest acrylic panel measures 118 feet wide, 27 feet tall, and nearly 28
inches thick." and "The giant acrylic window in the exhibit is comprised of thirteen narrower
acrylic panels that were chemically bonded together in stages." (S.E.A. Aquarium, Resorts World
Sentosa; https://www.reynoldspolymer.com/projects/resorts-world-sentosa, no page date, read
2026-12-16.) That is about 36 m by 8.2 m by 0.71 m (derived); the page gives no water depth.
Okinawa Churaumi's official page gives its main tank as "10m deep, 35m wide, 27m long"
(https://churaumi.okinawa/en/area/the-kuroshio/kuroshio/, information "as of January 2026", read
2026-12-16), and Wikipedia says the tank "features an acrylic glass panel measuring 8.2 by 22.5
metres (27 by 74 ft) with a thickness of 60 centimetres (2 ft)" (secondary source,
https://en.wikipedia.org/wiki/Okinawa_Churaumi_Aquarium, last edited 5 November 2026, read
2026-12-16). Ten metres of seawater is 0.99 atm at the tank floor (derived), so a 0.6 m panel
spanning 8.2 m holds a water load that reaches about 1 atm at its bottom edge, a thickness-to-span
ratio of about 0.07 (derived).

**F14. Curvature lets acrylic be far thinner.** Reynolds' Avia Park cylinder: "All told, the
aquarium is 75 feet tall, 20 feet in diameter and holds 98,000 gallons of salt water. To contain
such pressure, the walls were engineered to be up to eight inches thick, requiring a total of 55
metric tons of acrylic." Source: "Reynolds Polymer Lends Itself To Another World Record" (page
title), Reynolds Polymer Technology, published 2014-12-23,
https://www.reynoldspolymer.com/reynolds-polymer-technology-lends-itself-to-yet-another-world-record,
read 2026-12-16. A 6.1 m diameter tube under up to about 2.3 atm of water pressure at its base (derived) gets by with at most
0.2 m, a third of the flat Churaumi panel's thickness at about twice the pressure.

**F15. PVHO acrylic windows are rated by a short-term burst test divided by a factor.** From the US
Navy's "Hyperbaric Facilities Design Manual 39" as filed under UFC 4-159-01 (read through a
commercial mirror because the official WBDG PDF refused): the "CF is an empirical ratio of short term critical pressure to design
pressure", and its Table 3-3 for flat disc windows lists CF = 5 at 50 F, 6 at 75 F, 8 at 100 F,
10 at 125 F and 16 at 150 F in the lowest pressure range (up to 2,500 psi). "Note: The
conversion factors (CF) shown in Table 3-3 apply only to short term critical pressures (STCP) plotted in Figures 3-12 and 3-13."
Sources: https://ufgscriteria.tpub.com/4_159_01/4_159_010156.htm and
https://ufgscriteria.tpub.com/4_159_01/4_159_010161.htm (Integrated Publishing mirror, no date),
read 2026-12-16. ASME PVHO-1 itself was not readable; a PVHO-1 flat disc window's design life is 10
years from fabrication, extendable under PVHO-2 (search summary only). So acrylic gets no NASA
factor (F5 excludes plastics); its own world uses burst-to-design ratios of 5 to 16 and short design
lives; NASA's window engineers note plastics' "potential for creep" (F4).

**F16. How thick, for a given span, at 1 atm (derived).** Treating each pane as a long strip
clamped at two ribs (stress = p b^2 / 2t^2) and using two working stresses that bracket the sources:
8 MPa (what SP-413's 2.8 cm at 0.5 m and 50 kPa implies, F26) and 26.7 MPa (fused silica's 80 MPa
divided by NASA's 3.0, F5, F7):

| Rib spacing | Pane thickness at 8 MPa | at 26.7 MPa |
|---|---|---|
| 0.25 m | 20 mm | 11 mm |
| 0.5 m | 40 mm | 22 mm |
| 1 m | 80 mm | 44 mm |
| 2 m | 159 mm | 87 mm |
| 4 m | 318 mm | 174 mm |
| 8 m | 637 mm | 349 mm |

Per square metre, glass mass rises in proportion to the spacing (a 1 m spacing costs 96 to 175 kg
per pane, derived). Simply supported edges need about 22 percent more thickness than clamped ones
(derived). This ignores static fatigue over decades, which NASA handles with the life factor and
100 percent humidity assumption (F5) and which could push the long-life allowable well below
26.7 MPa. Why many small panes: thickness and mass scale with span; a single crack loses one bay
not the roof; small panes can be proof-tested (F5), swapped in a servicing window (F5) and made in
existing plants (SP-413 sized its plant for 0.5 m wide panels, F31); and at a fixed pressure the
allowable flaw depth rises with the fourth power of thickness (F8), so spare thickness buys a lot of
scratch tolerance.

## C. Glazed and membrane roofs that span large areas

**F17. Eden Project biomes.** From the Eden Project: "The outer layer is made of hexagons (the
largest is 11 metres across), plus the odd pentagon." "The steelwork weighs only slightly more than
the air contained by the Biomes. The structures are more likely to blow away than down, so are tied
into the foundations with ground anchors, a bit like tent pegs." "Each window has three layers of
this incredible stuff, inflated to create a two-metre-deep pillow. Although our ETFE windows are
very light (less than 1% of the equivalent area of glass) they are strong enough to take the weight
of a car." "ETFE can transmit UV light, and is non-stick and self-cleaning." Source: "Architecture",
Eden Project, no page date, https://www.edenproject.com/about-us/architecture, read 2026-12-16.
Wikipedia adds: "Glass was avoided due to its weight and potential dangers." and "If required,
cleaning can be performed by abseilers" (secondary, https://en.wikipedia.org/wiki/Eden_Project, last
edited 12 December 2026, read 2026-12-16).

**F18. ETFE cushions run at a few hundred pascals and span a few metres.** Architen (maker): "ETFE
cushion systems get their structural stability and ability to withstand the weather from pneumatic
pressure" (around 250 to 300 Pa); "As a general design guideline, rectangular cushions typically
span up to 4 m in one direction (up to 6 m for single layer ETFE)"; light transmission falls with
layers, "3 layer cushion Up to 75%". Source: Architen Landrell, "Guide to Design / ETFE Cushion
Systems" (cover wording), marked "Revised November 2026",
https://www.architen.com/wp-content/uploads/2022/01/Architen-ETFE-System-Guide-to-Design-3.pdf, read
2026-12-16.

**F19. What happens to membranes at 1 atm (derived).** Membrane stress in a cushion grows with
pressure times radius of curvature, so at roughly 340 to 400 times the pressure (F18) a foil of the
same thickness and stress must have its curvature radius shrunk by the same factor: a 4 m cushion
would become about 1 cm. ETFE can be an inner liner or splinter shield, not the pressure skin.

**F20. Biosphere 2: the largest sealed glass building, and what its leak rate says.** "The glazing
system is some 16 000 m2 of laminated glass mounted on a space frame structure"; about 45 to 50
percent "of incident sunlight is available to plants growing inside the structure." Leak test: "The
first method involved initially operating Biosphere 2 at a positive pressure of about 150 Pa (0.02
psi) which forced outward leakage through any existing holes in the envelope." The leak at that
pressure was "found to be 65% year-1." "Knowing the leak rate" "at this one pressure determines what
the leakage will be at other pressures within narrow margins of error." (a page header falls
between the two parts). Why it had lungs: "If Biosphere 2 were a fixed volume structure, the
estimated pressure variations would be about 95000 Pa (90.7 psi). These are far greater pressures
than the structure could withstand." Source: W. F. Dempster, "Biosphere 2 engineering design",
Ecological Engineering 13 (1999) 31 to 42, hosted by ecotechnics.edu, https://ecotechnics.edu/?p=174,
read 2026-12-16. Its normal, near zero pressure leak: "Biosphere 2 (volume 200,000 m3) had a low leak
rate of less than 10 percent per year." (Dempster, "Tightly closed ecological systems reveal
atmospheric subtleties", Global Ecotechnics, received 2004, accepted 25 March 2007, https://ecotechnics.edu/?p=260, read 2026-12-16).

**F21. Scaling that leak to a space roof (derived, rough).** Biosphere 2's 65 percent per year at
150 Pa corresponds to an equivalent hole of about 3.9 cm2 across its 16,000 m2 of glazing, assuming
orifice flow with a discharge coefficient of 0.6. If the roof's 455 km2 had the same hole area per square metre, that is about 11 m2 of holes; air at
1 atm and 20 C leaking into vacuum through them (choked flow, about 240 kg/s per m2 of ideal hole,
same 0.6 coefficient) would lose about 1,600 kg/s, roughly 3 times the band's air per year for a
30 m high roof, 90 percent for 100 m and 30 percent for 300 m (derived). Greenhouse-grade sealing
is therefore not enough; the pressure seals need spacecraft practice (double seals, as on windows, F1, F5), not glazing
practice. This is an order-of-magnitude argument only.

**F22. Tokyo Dome: an air-held roof restrained by cables.** Official page: "the air pressure inside
the dome is 0.3% higher than outside, which supports the roof." "It is supported by 28 cables and
has a total weight of 400 tons." The double membrane "transmits about 5% of sunlight." Source: "What
is Tokyo Dome?", Tokyo Dome Corporation, no page date, https://www.tokyo-dome.co.jp/en/dome/about/,
read 2026-12-16. TensiNet (quoting K. Ishii, Membrane Designs and Structures in the World): the roof
"whose maximal diagonal span is 201 m"; "The cables are structural spiral ropes with a diameter of 80
mm. There are 14 cables at a pitch of approximately 8,5 m in each diagonal direction, or 28 in all.";
normal inflation "raising the internal pressure 30mmAg (30kgf/m², or approximately 0,3 % of
atmospheric pressure) above the external pressure". Source:
https://tensinet.com/index.php/projects-database/projects/3763, read 2026-12-16. This is the closest
Earth analogue to the ring roof: pressure from below pushing the roof away, cables and a perimeter
ring holding it down. The ring roof's pressure is about 344 times larger (derived).

**F23. How the uplift must be held on the ring (derived reasoning, for the structures team to
check).** A roof shaped as a full cylinder concentric with the floor has the air on its outer side,
so the pressure squeezes it like a pipe under external pressure: hoop compression of about p times
radius, roughly 780 MN per metre at 7.7 km (derived), and prone to buckling. Glass cannot do that.
The working shapes are therefore the Tokyo Dome and Eden pattern: bays that bulge toward the axis
(barrel vaults running round the ring or shallow domes), each in tension, their edges tied down to
the floor by walls, cables or ribs every few metres to tens of metres. With the ties in place the
air's push on the roof and on the floor cancel through the ties, leaving the hull a net outward load
of only p times h over R from the air (about 0.4, 1.3 and 3.9 percent of p for roofs 30, 100 and 300
m up), plus the small edge walls of height h in place of 15.5 km end caps (derived). SP-413 warns
that ribs cost mass compared with a smooth stressed skin: "The obvious requirement for any shell
configuration is to avoid ribs whenever possible." (Appendix A,
https://nss.org/settlement/nasa/75SummerStudy/5appendA.html, read 2026-12-16). For a glass roof the
ribs are unavoidable, because glass cannot be the continuous skin.

## D. Letting light in while keeping radiation out

**F24. SP-413's torus: glass on ribs under a chevron mirror shield.** "Glass windows mounted on
aluminum ribs cover 1/3 of the surface of the torus and admit sunlight "downward" onto the
agricultural and residential areas." "Over the window region the shield is shaped in the form of
"chevrons" with mirrored surfaces which pass light by a succession of reflections but block cosmic
rays." Light needs: "The flux of light in space is 1400W/m^2, but requirements in the torus vary
from 200 W/m^2 in the residential areas to 1000 W/m^2 in the agricultural areas." Its shield was
kept off the spinning habitat because "rotating the massive shield would produce high stresses that
would require a much stronger structure." Source: NASA SP-413, "Space Settlements: A Design Study"
(the 1975 summer study), Chapter 5, NSS archive, https://nss.org/settlement/nasa/75SummerStudy/Chapt5.html, read
2026-12-16.

**F25. SP-413 Appendix K, the chevron shield.** "A particle radiation shield to transmit
electromagnetic radiation in the visible region can be constructed out of right angle first surface
mirrors made of aluminurn." (sic) "Thus the average effective thickness of the chevron shield is the
same as it would be if the mass were distributed uniformly to cover the same area." "When a chevron
shield is used to admit light into a shielded region that contains a gas, the individual angle
mirrors must be connected by glass strips as shown in figure 5-36." Source:
https://nss.org/settlement/nasa/75SummerStudy/5appendK.html, read 2026-12-16. A chevron shield
admits light, not a view: residents would see mirrors, not the far side of the ring.

**F26. SP-413's roof glass sizing.** "For the windows to resist the pressure of the atmosphere across
a span of 0.5 m, the distance between ribs, the glass is 2.8 cm thick. This requires 48,000 t of
glass." The design pressure: "The shell of the torus is designed to resist loads of 50 kPa of
atmospheric pressure" (Chapter 5, as F24). That implies a working stress of about 8 MPa (clamped
strip) to 12 MPa (simply supported) (derived), and about 4.0 cm at 1 atm for the same span (derived).

**F27. Glass as a shield.** SP-413 Appendix E: nuclear attenuation is set by "the mean free path,
which for silicon dioxide is 106 g/cm^2"
(https://nss.org/settlement/nasa/75SummerStudy/5appendE.html, read 2026-12-16). Glass is mostly
silica, so per tonne it shields roughly like silica regolith; 10 t/m2 is about 4.5 m of fused silica
at 2.2 g/cc (derived from F7). NASA's window engineers: glass "provides little to no radiation
shielding" (F4), meaning at window thicknesses.

**F28. What 10 m of water does to colours (Pope and Fry 1997).** "Definitive data on the absorption
spectrum of pure water from 380 to 700 nm have been obtained with an integrating cavity technique."
Source: R. M. Pope, E. S. Fry, "Absorption spectrum (380-700 nm) of pure water. II. Integrating
cavity measurements", Applied Optics 36, 8710 to 8723 (1997); abstract and data file hosted by the
Oregon Medical Laser Center, https://omlc.org/spectra/water/abs/pope97.html and
https://omlc.org/spectra/water/data/pope97.txt, read 2026-12-16 (the journal host refuses this
client). Transmission through pure water from those absorption coefficients, absorption only
(derived):

| Wavelength | Absorption (1/m) | 5 m | 10 m | 20 m |
|---|---|---|---|---|
| 420 nm (violet) | 0.0045 | 98% | 96% | 91% |
| 450 nm (blue) | 0.0092 | 96% | 91% | 83% |
| 500 nm (blue-green) | 0.020 | 90% | 82% | 67% |
| 550 nm (green) | 0.057 | 75% | 57% | 32% |
| 600 nm (orange) | 0.22 | 33% | 11% | 1.2% |
| 650 nm (red) | 0.34 | 18% | 3.3% | 0.1% |
| 700 nm (deep red) | 0.62 | 4.4% | 0.2% | 0.0004% |

Scattering, impurities and surface reflections would remove more. A 10 m water roof would look deep
blue from below and pass almost no red.

**F29. Radiation darkening.** "Quartz, Fused Silica, and Sapphire show little darkening upon
exposure to ionizing radiation." "Unless stabilized by the addition of cerium, optical glasses tend
to be noticeably darkened by doses of a few thousand rads." (OCR spacing normalised.) "There is a
penalty to pay for this stabilization: the cerium ions themselves act as color centers and cause the
stabilized glasses to be more absorptive than ordinary glasses." "After radiation exposure, the
ordinary glasses become more absorptive at all wavelengths whereas the stabilized glasses tend to
retain their transmissivity at visible and infra-red wavelengths." Source: R. Wirtenson, R. H.
White, "Effects of Ionizing Radiation on Selected Optical Materials: An Overview", LLNL
UCRL-ID-111453, 1992-07-30, https://www.osti.gov/servlets/purl/10178461, read 2026-12-16. Plastic
panes yellow under radiation and UV (F4).

**F30. Reflection losses through a stack of panes (derived).** Uncoated fused silica (refractive
index about 1.46, assumed) reflects about 3.5 percent at each surface, so two panes pass about 87
percent and a four-pane Cupola-style stack about 75 percent before absorption, dirt or framing.
Biosphere 2 got 45 to 50 percent through glass and frame together (F20); Tokyo Dome's membrane
passes 5 percent (F22). Anti-reflection coatings would help, but NASA-STD-5018 warns that coating
cracks "have propagated into the glass, causing strength degradation." and requires that "The
strength effects of coatings selected for glass components shall be determined." (F5 source).

## E. Making glass or transparent panels off Earth

**F31. SP-413's lunar glass plan.** "To date, glasses made from lunar soil samples returned by the
Apollo missions have been dark in color." The fix proposed: "A possible technique which may prove
feasible in space for large scale production is the removing of almost all nonsilicate ingredients
by leaching with acid." giving glass "of almost pure silica (> 95 percent SiO 2 )" (Chapter 4,
https://nss.org/settlement/nasa/75SummerStudy/Chapt4.html, read 2026-12-16). Plant sizing, Appendix
4J: "40 t/day maximum production schedule"; "For silica glass, ~ 890 kW (640 m^2 solar collector) is
needed."; "A rough estimate for the weight of a plant processing 40 t/day is 400 t." It sized the plant
"For panels 0.5 m in width" (https://nss.org/settlement/nasa/75SummerStudy/4appendJ.html, read
2026-12-16). That is about 1.9 MJ of heat per kg of glass (derived), sensible heat only. At that rate, 0.1 billion tonnes of roof glass
(short answer 2) would take about 6,800 plant-years of 40 t/day plants (derived).

**F32. Other lunar routes and the strength question.** L. A. Haskin, "Glass and Ceramics" (no date on the
page): "They include sintered (heated and pressed) regolith, quenched molten basalt, and transparent glass
formed from fused plagioclase." "No research has been carried out on lunar material or close
simulants, so properties are not known in detail". "The work of Blacic (1985) indicates that lunar
glasses made under the anhydrous, hard-vacuum conditions on the Moon could have very high strengths
and thus be quite applicable to structures in space." Source:
https://nss.org/settlement/nasa/spaceresvol3/glassncer1.htm, read 2026-12-16 (the same text is NTRS
19930007711; NASA Ames Space Settlement archive, now kept by the NSS). A 2023 preprint repeats:
"On Earth, water and hydrolysis weakens the strength of the
silicate bonds by about an order of magnitude [Blacic 1985]." (D. W. Jensen, "Autonomous
Restructuring of Asteroids into Rotating Space Stations", arXiv 2302.12353, February 2023,
https://arxiv.org/pdf/2302.12353, read 2026-12-16; not peer reviewed). Caution for this design: the
roof's inner face sits in humid farm air, which is exactly the condition NASA designs for (F5, F6);
vacuum-made glass does not stay dry on the habitat side.

**F33. Fluorine for ETFE is scarce in asteroids.** "Mass concentrations in CI-chondrites are
F=92+-20 ppm" (K. Lodders, B. Fegley Jr., "Solar System Abundances and Condensation Temperatures of
the Halogens Fluorine, Chlorine, Bromine, and Iodine", arXiv 2301.03674, submitted 2023-01-09,
https://arxiv.org/abs/2301.03674, read 2026-12-16). ETFE's repeat unit (CH2CH2CF2CF2) is 59 percent
fluorine by mass, so one tonne of ETFE needs the fluorine from about 6,450 t of CI material at full
recovery (derived). Architen notes "ETFE is made by polymerising the monomer TFE in a water-based
process that uses no solvents." (F18). Acrylic (PMMA, C5H8O2) is 60 percent carbon, 8 percent
hydrogen and 32 percent oxygen by mass (derived), elements carbonaceous asteroids carry; no study of
asteroid-made PMMA was found.

## F. Maintenance and repair access on big glazed structures

**F34. Leipzig Exhibition Centre: a cradle on the roof apex lowers a robot onto the glass.**
"The world’s first fully automatic cleaning system for vaulted glass halls has been in operation on
the glass roof of the Leipzig Exhibition Centre since 1997." "The vaulted glass hall is 243m long,
80m wide and 28m high at its apex. The total glass surface of 25,000m² must be regularly cleaned to
preserve its transparent and light flooded character." "The vaulted glass hall has an exterior steel
structure. The glass panels hang a distance of 0.35m under the steel structure." "A cradle travels
along the apex of the roof. It positions the robot and uses two hoists to lower it onto the glass or
lifts it back up after cleaning." Source: "Facade Cleaning Robot Leipzig", Fraunhofer IFF, page
dated 15.12.2026,
https://www.iff.fraunhofer.de/en/business-units/robotic-systems/facade-cleaning-leipzig.html, read
2026-12-16. The layout (steel ribs outside, glass hung beneath, a machine riding the ribs) is the
closest Earth precedent to the operator's ribbed vault with repair crews.

**F35. A glass barrel vault served by a building maintenance unit.** London Coliseum: "a Building
Maintenance Unit (BMU) with an 11 metre jib and one man cradle was selected." "Planning constraints
influenced the rejection of other options, eliminating the initial proposed use of a travelling
curved gantry that would have been visible from street level." (line-break hyphen in "pro-posed"
removed). Source: "Glass Roof Cleaning and Maintenance
Strategy - London Coliseum", DIOHAS, "Proportionate and Practicable CDM for Designers" case
study, no date,
https://static1.squarespace.com/static/5be18ad6e17ba307924470d1/t/5ff5a59cf9ea32294eacd2f6/1609934237095/Glass+Roof+Cleaning+and+Maintenance+Strategy+-+London+Coliseum.pdf,
read 2026-12-16. Travelling curved gantries on rails are an established option for vaults; this case
rejected one for planning reasons (it would have been visible from the street).

**F36. ISS: robots that ride rails and walk between fixed sockets.** CSA: "Mounted on the Mobile
Transporter rail car, the Mobile Base can glide along the main truss of the ISS ." and "When the
Mobile Transporter and Mobile Base need to move together along the truss, the Base and its
attachments are powered down." ("About the Mobile Base System", CSA, modified 2019-05-08,
https://www.asc-csa.gc.ca/eng/iss/mobile-base, read 2026-12-16). NASA: "It moves on the Mobile
Transporter rail car along truss rails covering the length of the space station. It can traverse
the main trusses to access any of eight worksites that feature power connections for the base and
any of its attachments." Canadarm2: "Each of its ends can be used as an anchor point while the other
carries out various tasks. The anchoring end must be secured to a power data grapple fixture."
("Mobile Servicing System", NASA, no date,
https://www.nasa.gov/international-space-station/mobile-servicing-system/, read 2026-12-16). Mapped
onto the roof (derived suggestion): rails along the ribs for carriages, plus grapple sockets at bay
corners so arms can lift a failed pane cassette out and set a spare in, and a temporary pressure
cover first, as on the Cupola (F1) and as NASA's redundancy-restoration rule demands (F5).

**F37. Eden's upkeep.** Wikipedia says cleaning can be done by abseilers when needed (F17,
secondary). Rope access is not an option on a roof facing vacuum; the ISS pattern (F36) is the relevant one.

## G. Pressure-vessel heads: why domes beat flat caps

**F38. Membrane formulas.** Roylance (MIT): "Consider now a simple spherical vessel of radius r and
wall thickness b, such as a round balloon."; the wall stress is p r / 2b for the sphere and for the
axial direction of a closed cylinder, and p r / b in the hoop direction; "Note the hoop stresses are
twice the axial stresses." Source: D. Roylance, "Pressure Vessels", MIT, 2001-08-23,
https://web.mit.edu/course/3/3.11/www/modules/pv.pdf, read 2026-12-16.

**F39. ASME-style head formulas.** Livingston and Scavuzzo, "Pressure Vessels", in The Engineering
Handbook (CRC Press, 1998), "Table 9.3 Code Formulas for Calculation of Vessel Component Thickness":
cylinder t = PR/(SE - 0.6P), hemispherical head t = PR/(2SE - 0.2P), 2:1 ellipsoidal head t =
PD/(2SE - 0.2P), flat head t = d sqrt(CP/SE), with "C = Factor depending upon method of head-to-shell
attachment" (formulas transcribed from a garbled text extraction; the symbols match the code forms).
Source: chapter hosted for a University of Washington course,
https://faculty.washington.edu/vkumar/me356/pv_rules.pdf, read 2026-12-16.

**F40. Flat plate bending.** Wikipedia gives the clamped circular plate's deflection: "For a circular
plate with clamped edges, we have w ( a ) = 0 and ϕ ( a ) = 0 at the edge of the plate (radius a )."
The solution it gives is w(r) = -q(a^2 - r^2)^2 / 64D
(https://en.wikipedia.org/wiki/Bending_of_plates, last edited 12 August 2026, read 2026-12-16). From it the edge bending stress is 3 q a^2 / 4 t^2
(derived), which matches the flat-head form above with C = 3/16. The thickness of a flat plate grows
with its diameter; a dome's with pressure times radius only.

**F41. The numbers for a 15.5 km cap (derived, illustrative allowable stress).** With an allowable
stress S of 500 MPa: cylinder wall pR/S = 1.57 m; hemispherical head pR/2S = 0.79 m; unstiffened
flat plate d sqrt(CP/S) = 96 to 121 m (C from 0.19 to 0.3). With S = 1,000 MPa: 0.79 m, 0.39 m and
68 to 86 m. A flat cap is 120 to 220 times thicker than a hemisphere. A 2:1 ellipsoidal head
(3.9 km deep) needs about the cylinder's thickness. Real flat caps would be stiffened by spokes or
cables; that is the repo's existing drum work and is not redone here.

---

## Derived arithmetic (inputs and formulas)

Script: [glass-roof-panes.js](glass-roof-panes.js) in this folder. [glass-roof.js](glass-roof.js) works out the
structure the plan uses.
- p = 101,325 Pa; g = 9.80665 m/s2; R = 7,765 m; W = 9,318 m. 1 atm / g = 10,332 kg/m2.
- Floor area 2 pi R W = 4.55e8 m2 (455 km2). Shield 10 t/m2 over it = 4.5e9 t.
- Clamped strip stress p b^2 / 2t^2 (beam theory, unit width); simply supported 3 p b^2 / 4t^2.
  t = b sqrt(p / 2 sigma). Glass density 2,200 kg/m3 (F7). Two pressure panes at 1 m spacing:
  2 x (44 to 80 mm) x 2,200 kg/m3 x 4.55e8 m2 = 0.087 to 0.159 billion t.
- Circular plate: clamped 3 p a^2 / 4 t^2; simply supported 3(3+nu) p a^2 / 8 t^2, nu = 0.17 assumed.
- Water transmission T = exp(-a x), a from pope97.txt (1/cm x 100).
- Drum hoop p R = 787 MN/m. Tied band: net outward on floor about p h / R.
- Rotating shield hoop: m g R = 10,000 x 9.80665 x 7,765 = 761 MN/m.
- Water ballast: shield weight at roof radius 10,000 g (1 - h/R); net toward axis p minus that:
  371, 461, 719 kg/m2 at h = 30, 100, 300 m. Fresh water depth for 1 atm at 1 g = 10.33 m.
- Pressure ratios: 101,325 / 294 Pa (Tokyo Dome 30 kgf/m2) = 344; / 250 to 300 Pa = 338 to 405;
  / 150 Pa = 676.
- Biosphere 2 equivalent hole: Q = 0.65 x 180,000 m3 / year = 0.0037 m3/s; A = Q / (0.6 sqrt(2 x
  150 / 1.2)) = 3.9 cm2.
- Scaled leak: Biosphere 2 hole fraction 3.9 cm2 / 16,000 m2 times 4.55e8 m2 = 11 m2. Choked flow,
  air at 101,325 Pa and 293 K, gamma 1.4: about 239 kg/s per m2; times 0.6 times 11 m2 = 1,590 kg/s
  = 5.0e10 kg/yr. Air in the band (density 1.204 kg/m3) is 1.6e10, 5.5e10 and 1.6e11 kg for
  h = 30, 100, 300 m, so 306, 92 and 31 percent per year.
- Cupola pane: a = 0.40 m, t = 25 mm, 1 atm: clamped 19.5 MPa, simply supported 30.8 MPa.
- Aquarium heads: 10 m of seawater (1,025 kg/m3) = 0.99 atm; Avia Park 22.9 m (75 ft) of seawater =
  2.27 atm of water pressure at the base of a full column (gauge, that is above outside air).
- Fresnel: ((n - 1)/(n + 1))^2 with n = 1.46 = 0.035 per surface.
- SP-413 glass heat: 890 kW x 86,400 s / 40,000 kg = 1.92 MJ/kg. Plant-years: 1e11 kg / (40,000
  kg/day x 365.25) = 6,800.
- ETFE C4H4F4: F fraction 75.99 / 128.07 = 0.593; / 92e-6 = 6,450 t of CI rock per t.
- Flat cap: t = 2R sqrt(C p / S); hemisphere p R / 2S; ratio as listed in F41.

## Negative findings (searched for, not found)

- The ISS Cupola windows' design pressure, and which Cupola pane is borosilicate.
- The flown Space Shuttle forward window pane thicknesses (only the 1972 design report, F8).
- A primary page for the Destiny window's size and pane stack (search summary only, F11).
- The text of ASME PVHO-1 (paywalled) and its current design-life rule (search summary only).
- A maker's or owner's page giving the Churaumi panel's size (only Wikipedia, F13) or the water depth
  on the Sentosa panel.
- Biosphere 2 pane sizes and pane count; the Eden biomes' spans on an Eden page.
- An Eden Project or Vector Foiltec page on how a cushion is replaced (Vector Foiltec unreachable).
- A primary glazed-roof gantry product page from CoxGomyl or Manntech.
- Any study of a pressurised glazed roof or vault at 1 atm larger than spacecraft windows; nothing
  in the sources sizes glass panes for a kilometre-scale habitat beyond SP-413's torus.
- Any study of making PMMA or ETFE from asteroid volatiles; carbon content of carbonaceous asteroids
  was not sourced here.
- Gridshells were not researched.
- A source for the radiation dose the outer panes would receive in this ship's environment.

## Hosts refused or unreadable

- opg.optica.org: robots.txt disallows ClaudeBot and anthropic-ai (Pope and Fry read via omlc.org).
- www.inkl.com: robots.txt disallows ClaudeBot and anthropic-ai (Eden "sky monkeys" article).
- www.ecfr.gov: served a CAPTCHA; its content APIs are disallowed in robots.txt (used Cornell LII).
- apps.dtic.mil: robots.txt returned 403 (Stachiw acrylic window reports not read).
- www.wbdg.org (UFC 4-159-01N PDF) 403; www.navfac.navy.mil (PVHO process instruction PDF) 403.
- www.corning.com (window finishing and proof PDF) 403.
- gov-online.go.jp robots.txt 403; web-japan.org page 403; www.theguardian.com robots.txt 403.
- www.engineersedge.com and www.roymech.co.uk robots.txt 403; roymech.org formulas are images.
- webstore.ansi.org 403; source.thenbs.com case study 403.
- www.vector-foiltec.com and science.ksc.nasa.gov: connection failed; spaceflight.nasa.gov 403.
- Not attempted (known refusers from the brief): nature.com, matweb, nickelinstitute.org,
  NCBI/PubMed, europepmc.org, link.springer.com, ICC codes, UpCodes.
- 404s: the nasa.gov Apollo window TN D-7439 link, a Fraunhofer Filius page, an Engineering ToolBox
  URL.

## Open questions

1. Where does the shield go? On the roof (rotating) it nearly cancels the air load but adds about
   760 MN/m of hoop load to the hull and blocks or tints the view; off the ring (non-rotating, as
   SP-413 did) the hull stays light but the shield must surround the band, including above the
   roof. This is the main design fork the roof opens.
2. If water: how is a 10 m water layer compartmented against sloshing and against a pane failure
   dumping a pool onto the farm, and what sealed cover keeps it from boiling into vacuum? Ice
   behaviour if heating fails?
3. Crops under blue light: where does red light come from (mirrors bypassing the water, lamps)?
4. Net load sign: with ballast slightly heavier than 1 atm-equivalent the roof would hang toward the
   floor and could carry its net load as hoop tension like a second hull instead of needing ties.
   Which is lighter overall?
5. What working stress is right for 50 to 100 year panes in humid air (static fatigue analysis per
   NASA-STD-5018), and is heat-tempered aluminosilicate (the Shuttle design study's choice for its
   pressure panes, F8) better than fused silica for the pressure panes,
   keeping silica outboard for radiation resistance?
6. Micrometeoroid flux for the ship's actual environment, to size the debris pane and the repair
   fleet (Shuttle-era rates apply to low Earth orbit only).
7. Rib spacing optimum: glass mass falls with smaller bays, rib and seal mass and seal length rise.
8. Acrylic for the inner (scratch or spall) pane, as Orion and Gateway do (F4), given yellowing
   under radiation.
