# Ship sizing for the homestead grid (research 2026-12-15)

This is the research behind
[mothership-master-plan.md](../../../design/mothership-master-plan.md), sections 3.17 (rings,
pairs and the train), 3.18 (every zone and line, with numbers), 3.19 (the colony module), 3.20
(modules of 100,000 and 1,000,000, the shape of a ring, and the hull's material; added 2026-12-16)
and 3.21 (a ribbed glass roof instead of end caps; added 2026-12-16).

The operator asked, on 2026-12-15:

> "We need to figure out how big each ring should be. How many we should have. How big the static
> not rotating structure should be. Would it be easier to just have ring ships without static
> sections? Could/should the rings/drums be undockable from the main static ship? ... What are all
> the zones/structures we're needing to account for? We have reactors, what about substations,
> routers, etc.? What about the industrial zones for processing water/oil/etc.? Let's try to put
> some real numbers to things."

## The files

| File | What it holds |
|---|---|
| [A-power-and-data.md](A-power-and-data.md) | 37 findings on power and data networks:<br>- medium-voltage cables and ring main units;<br>- substations and their footprints;<br>- diversity (how much a network plans per home);<br>- grid batteries and their fire spacing;<br>- DC buses;<br>- fibre networks, switches and data centres;<br>- LED efficacy and melanopic light;<br>- turf and pasture light;<br>- Stirling converters. |
| [B-industry.md](B-industry.md) | 38 findings on industry and water:<br>- asteroid water, carbon and nitrogen;<br>- the energy to get water out of rock;<br>- water treatment aboard and on Earth;<br>- carbonyl refining and aluminium;<br>- plastics and fuels from CO2 and water;<br>- material use a person;<br>- water and fire reserves;<br>- industrial floor area. |
| [C-spin-and-joints.md](C-spin-and-joints.md) | 35 findings on spinning parts and docking:<br>- how fast a drum may spin;<br>- the space station's rotary joints and roll rings;<br>- the largest bearings built;<br>- rotating seals and magnetic bearings (negative findings);<br>- counter-rotating pairs;<br>- the Stanford torus's and Kalpana One's shields;<br>- docking with rotating craft;<br>- all-rotating vehicles;<br>- detachable rotating modules (a negative finding). |
| [D-colony-population.md](D-colony-population.md) | 27 findings on how many people a lasting colony needs:<br>- genetics (Smith 2014, Moore 2002 and 2003, human effective-to-census ratios);<br>- founder populations (Tristan da Cunha, the Hutterites, Pitcairn);<br>- gene banks (a negative finding);<br>- skills and industry (Salotti 2020, Metzger 2013, small populations losing skills, the US occupation count);<br>- how fast colonies grow.<br>It was written for the colony module (master plan 1.9 and 3.19). |
| [E-hull-materials.md](E-hull-materials.md) | 30 findings on what the hull is made of (read 2026-12-16):<br>- maraging steels, their strength and their catches (stress cracking in humid air, the 260-inch case's failure, the ageing bake, cobalt);<br>- titanium alloy, aluminium 2219, 2195 and 7075, stainless and high-strength steel;<br>- what SP-413, O'Neill, MIT 1976, Kalpana One and the space station chose;<br>- asteroid metal as alloy feedstock (molybdenum is the gap);<br>- making titanium, aluminium and carbon fibre off Earth, and basalt fibre composite. |
| [F-glass-roof.md](F-glass-roof.md) | 41 findings on a ribbed glass roof over a ring (read 2026-12-16):<br>- windows that hold air in space: the Cupola, NASA-STD-5018's rules for glass, pitting on the Shuttle and the station;<br>- big pressure windows and roofs on Earth: airliner windows, aquarium acrylic, Eden, Biosphere 2's leak rate, Tokyo Dome's cables;<br>- light through water and glass as a shield: Pope and Fry, SP-413's chevron shield, radiation darkening;<br>- making glass off Earth, repair access (Leipzig's roof robot, the station's rail car), and domed heads against flat caps. |
| [glass-roof-panes.js](glass-roof-panes.js) | F's own arithmetic: pane thickness for a rib spacing, light through water, leaks, pressure ratios, domed against flat caps. |
| [ring-sizes.js](ring-sizes.js) | Rings of each size against the grid: homes, spin, mass, angular momentum, the push to turn one, the pair module, and the bearing loads. |
| [ring-power.js](ring-power.js) | One ring's draw for each lighting case. It also sizes the feeders, substations, batteries, radiators and fibre network. |
| [ring-zones.js](ring-zones.js) | Every row of `data/ship/space_program.toml` for one ring. Run it as `node ring-zones.js ../../../../data/ship/space_program.toml 496`. |
| [r2-derive.js](r2-derive.js) | The arithmetic behind B's derived figures. |
| [colony-module.js](colony-module.js) | The colony module's ring pair at several sizes: homes, spin, shield either way, hull wall in steel and carbon composite, spin energy, power and radiators. |
| [colony-locomotive.js](colony-locomotive.js) | The colony locomotive: the space program's bow rows for N people on decks of a given width. Run it as `node colony-locomotive.js 15882`. |
| [colony-any-size.js](colony-any-size.js) | A colony ring of N homes (added 2026-12-16): its size and spin, the air and its pressure at the axis, hull walls in steel, aramid and carbon composite, shield, spin energy, power, radiators and the works. Run it as `node colony-any-size.js 50000` for the 100,000 module or `500000` for the 1,000,000 module. |
| [ring-shapes.js](ring-shapes.js) | Why a drum is about as long as its radius (added 2026-12-16): shield and air per square metre of floor for drums, roofed bands and tubes holding 50,000 homes, and where steel stops holding itself. |
| [hull-materials.js](hull-materials.js) | The hull wall in each material of E at the three colony sizes, with the shield still or on the ring, and what the 100,000 module's hull would weigh (added 2026-12-16). |
| [glass-roof.js](glass-roof.js) | A roof close to the floor instead of end caps (added 2026-12-16, for 3.21): one vault against many, the ribs' and columns' loads, water on the roof against the air, how much radiation comes through open ends, domed caps and spin stability, and the air and nitrogen of a drum against a roof at every size. |
| [zone-view-distances.js](zone-view-distances.js) | How far away each part of a ship still reads as its own colour on a 2,560-pixel, 60 degree view (added 2026-12-16, for [ship-generator.md](../../../design/ship-generator.md)). |

Each scan quotes its sources word for word, with the URL, the publisher, the source's own date and
"read 2026-12-15". In the scans:
- **"derived"** or **"computed"** marks arithmetic done here.
- **"search summary only"** marks a figure seen only in a search result.
- **"page reader"** marks words that came through a page summariser. Check those against the
  source before they go into a dated finding.

## Checked against the sources (2026-12-15)

A scan is a claim. These quotes, the ones the design leans on most, were checked word for word
against their sources on 2026-12-15:
- **SP-413, Chapter 4:** "If instead of 0.95 +/- 0.05 g and 1 rpm, the design allows 0.85 +/- 0.15 g
  and 1.9 rpm some interesting possibilities emerge."
- **SP-413, Chapter 4:** "However, no attention in detail was given to this problem."
- **SP-413, Chapter 3:** "Although most people can adapt to rotation rates of about 3 rpm, there is
  reason to believe that such adaptation will be inhibited by frequent, repeated changes of the
  rate of rotation."
- **Globus and Hall 2017** (from the PDF's text): "Up to 2 rpm should be no problem for residents
  and require little adaptation by visitors." and "very few subjects, usually 10 or less".
- **NASA/TM-2010-216194** (from the PDF's text): "requires the CEV to be able to dock with a
  spacecraft rotating up to 0.4 deg/s".

## The short answer, with the design's numbers

**Derived** here unless a scan is named. The master plan holds the full argument.

**The ring**
- At Drum 1's 250 m radius, a ring 300 m long holds 496 homesteads, one sector.
- It spins at 1.89 rpm. That is NASA's relaxed 1975 case (C, F2), and "no problem for residents"
  by Globus and Hall (F3).

**Pairs**
- One ring cannot be turned without a steady push: 159 t-force at the hull for 90 degrees in a
  day.
- Two rings spinning opposite ways cancel, as in O'Neill's 1974 pairs (C, F15).
- Drum 1 becomes three pairs, about 1,980 m long, with 2,976 homes.

**The shield**
- A still shell around each pair: 16,700 t of water a person.
- On each spinning ring: 19,500 t a person. Kalpana One does it this way (C, F22) to avoid a
  shield passing the hull a few metres away.
- On the ring it also keeps the reactor, radiators and heat off the bearing. Joints built so far
  carry 60 kW, tested to 400 kW (C, F6 to F9). A ring draws up to 40 MW.

**Detachable cars**
- No published study has a populated drum that leaves its carrier (C, F32, a negative finding).
- A pair with its own shield, reactor and radiators is a car that can.
- A colony needs 2,000 to 10,000 people, so at least 3 to 10 cars.

**Power**
- A ring at full power with every home all-on draws:
  - 11 MW near a star;
  - 28 to 47 MW between the stars, depending on what the lamps light (A, F29 to F35);
  - 93 MW if the whole floor got crop light.
- Five 11 kV feeders (A, F2) and 31 block substations of about 1 MVA (A, F7 to F9) serve it.
- Without diversity that is 39 times what a UK network would plan (A, F13).

**Water**
- 42 m3 a day a ring. Biological treatment costs 0.7 to 2 kW a ring; distilling all of it costs
  141 kW (B, F12, F15).
- The losses come to 310 t a year, made up from 2,700 to 5,000 t of carbonaceous rock (B, F1 to
  F6).

**Industry**
- Making plastic at Earth's rate from CO2 would take 90 to 100 kW a ring (B, F24 to F27).
- The ship's unsourced 0.5 kW of industry a person holds only if most material is recycled.

## Negative findings

- No pressurised rotating seal for crew passage has been flown or tested (C, F13).
- No large magnetic bearing has been built (C, F14).
- No study has a populated drum that undocks from its carrier (C, F32).
- No primary source gives a water treatment plant's floor area a person (B, F17).
- No source gives carbonyl refining's whole-plant energy a tonne (B, F18 to F21).
- No asteroid water plant has been demonstrated at scale (B, F7 to F9).
- No primary source was read for a data centre's floor area per rack (A, F27).
- The US electrical code's multifamily table could not be read without an account (A, F16).
