# How much of a thing is lost when it is melted and used again?

**Researched 2026-12-22** (every source below was read on 22 December 2026, Pacific time).

**This is a reading of public sources by an AI working on the project.** It is not engineering
advice, and nobody who wrote it is a metallurgist. What it says the game should do is marked as a
judgement.

## The question

The home's recycler takes a worn-out hammer back to steel ([ore-to-parts.md](../../design/ore-to-parts.md)
sections 6 and 7). A real melt loses a little each time: scale, dross and dust. How much, for each
material, and how much power does the melting take?

## Short answer

- **Clean scrap metal comes back almost whole**: about 98% of steel (F1), 99% of thick aluminium (F2) and
  99% of copper (F3). Dirt, paint and thin foil are what cost metal: shredded cars gave up 6 to 7%
  (F1) and aluminium foil about 4% (F2).
- **Glass loses 2% (F4), titanium about 4% (F5), and plastic the most, 7 to 16%**, washing
  included (F6).
- **Gold and silver lose next to nothing**: a refiner's guide figures are a hundredth and a tenth of a
  percent (F7).
- **An arc furnace took about 0.7 kWh for each kilogram** of shredded cars it melted; the heat alone needs
  about 0.37 (F8).

## Findings

Numbers are given as each source prints them; its sentences are put in our own words.

**F1. Steel, 2% clean and 6 to 7% dirty.** The United States' waste model counts 2% of the steel lost when
steel scrap is made into new steel. A melt of shredded car scrap at a government research station lost 5.7
to 7.1% of the weight charged. A calculation of what must be lost gives 0.6% for clean scrap and 2.5% when
1% of it is dirt.
- Source: U.S. Environmental Protection Agency, "Documentation for WARM: Management Practices Chapters",
  version 16, December 2023, Exhibit 2-1, page 2-2,
  <https://www.epa.gov/system/files/documents/2024-01/warm_management_practices_v16_dec.pdf>.
- Source: U.S. Bureau of Mines, Report of Investigations 9130, 1987,
  <https://stacks.cdc.gov/view/cdc/10768/cdc_10768_DS1.pdf>.
- Source: U.S. Department of Energy, "Theoretical Minimum Energies To Produce Steel for Selected
  Conditions", 2000,
  <https://www.energy.gov/sites/prod/files/2013/11/f4/theoretical_minimum_energies.pdf>.

**F2. Aluminium, 1% in thick pieces, about 4% as foil, 9% as cans.** A European balance gives the metal lost
in remelting as 1.0% for thick pieces and 3.9% for foil. A study of American drinks cans has 9.3% lost:
thin, painted sheet is mostly surface, and the loss is at the surface.
- Source: U. Boin and M. Bertram, "Melting standardized aluminum scrap: a mass balance model for Europe",
  JOM, August 2005, Table IV,
  <https://alustory.international-aluminium.org//wp-content/uploads/2022/03/aluminium_scrap_recy_1192024928.pdf>.
- Source: U.S. Geological Survey, Circular 1196, chapter H, page H6,
  <https://pubs.usgs.gov/circ/2004/1196am/c1196a-m_v2.pdf>.
- Source: U.S. Department of Energy, a best-practice guide for metal casters, 2004: 1.25% lost in a stack
  furnace and 5.5% in an open one,
  <https://www.energy.gov/sites/default/files/2013/11/f4/doebestpractice_052804.pdf>.

**F3. Copper, 1%.** The same waste model.
- Source: EPA, as in F1, Exhibit 2-1.

**F4. Glass, 2%.** The same waste model. What a glass furnace sends up
the flue as dust is far less, under a tenth of a percent, so most of the 2% goes some other way.
- Source: EPA, as in F1, Exhibit 2-1; and EPA, AP-42, chapter 11.15, for the dust.

**F5. Titanium, about 4%.** A national laboratory's report puts the loss at 3.9%.
- Source: Lawrence Livermore National Laboratory, LLNL-TR-791617, pages 31 and 33,
  <https://www.osti.gov/servlets/purl/1603870>.

**F6. Plastic, 7 to 16%.** The waste model has 14 to 16% of three common plastics lost while scrap is made
into new pellets. A survey of American plants has 7.3% for HDPE, washing included.
- Source: EPA, as in F1, Exhibit 2-1.
- Source: Franklin Associates, a life cycle inventory of recycled PET and HDPE resin, 2011, Table 2-10.

**F7. Gold a hundredth of a percent, silver a tenth.** Guide figures for how much a good refinery may lose.
- Source: London Bullion Market Association, "The Alchemist", issue 101.

**F8. The power to melt scrap.** The arc furnace of F1 took 637 kWh for each short ton, 702 a tonne. The
least that physics allows for steel is 1,327 MJ a tonne, 369 kWh (computed). The casters' guide of F2 gives
450 kWh a ton for arc furnaces and 530 to 600 for induction ones.
- Source: Bureau of Mines and Department of Energy, as in F1 and F2.

## What we did about it

Judgements, not facts. The table is `data/printing/recycler.ron`; each number names its entry here.

- A home's scrap is its own clean tools, so the recycler loses what clean, thick scrap loses: steel 2%,
  aluminium and copper 1%, glass 2%, titanium 4%, gold 0.01%, silver 0.1%.
- **Plastic loses 7%**, the plants' figure: a home knows what its own things are made of, so it sorts
  better than a town does.
- **The plan's own guesses, which no source here gives:** iron, stainless steel and nickel lose what steel
  does; bronze what copper does; platinum what gold does; rubber 10%.
- **The power is F8's measured 0.7 kWh a kilogram**, so 7 kW at 10 kg an hour. It is an old furnace's
  figure for dirty scrap. The game asks nothing of the future here.

## What would change this

- A measured loss for small clean batches, since every figure above is from a factory.
- A source for nickel, stainless steel, bronze, platinum and rubber.
- Whether steel scrap must be sorted by alloy: copper gets into steel melted again and again, and nothing
  here models it.
