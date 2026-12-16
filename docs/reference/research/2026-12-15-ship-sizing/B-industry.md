# Ship industry and processing (research 2026-12-15)

Research for the operator's question of 2026-12-15: "What about the industrial zones for processing
water/oil/etc.? Let's try to put some real numbers to things." These are sourced numbers and small
derivations only, not a design. Every source was read on 2026-12-15, after checking the host's
robots.txt for ClaudeBot, Claude-User and anthropic-ai. "pdftotext" means I extracted the PDF text
and copied the words from it. "page reader" means the words came through the WebFetch summariser:
check those against the page before they go into a dated finding. Lines marked **derived** are my
arithmetic. The script that does all of it is
`r2-derive.js` in this folder
(`node r2-derive.js`), and each input is named there.

**Already in the repository, not redone here** (pointers only, not re-read today):
- Chondrite element tables (Lodders 2021), metal in ordinary chondrites (Vernazza 2016), iron
  meteorite composition (Sanchez 2021), O'Leary/Ross asteroid recipes, and molten regolith
  electrolysis energy: `docs/reference/research/2026-11-13-slag/A-composition-and-extraction.md`,
  entries A1 to A7 and A19 to A25.
- NASA SP-413 Table 3-2, every row with its quotation:
  `docs/reference/findings/2026-11-06-space-program-sources.md`, S3 and S8.
- UK employment densities (36 m2 a worker of general industry):
  `docs/reference/research/2026-11-13-mothership-sizes/A-space-rows.md`, A12.
- Electrolysis at about 55 kWh per kg of hydrogen (DOE), ISS 98% water recovery (NASA 2023), steel by
  arc furnace 0.18 MWh/t and by hydrogen 3.48 MWh/t: the sizes research README, sections 8.1 and 11.
- The ship's per-person budget, including "Industry and repair: about 0.5 kW, an estimate with no
  source": `docs/design/closed-loop-test.md`, section 6.3.

Assumptions used in derivations: world population 8.2 billion (the closed-loop document's figure),
6.9 billion in 2010, US population 333 million in 2022, ISS crew of 7. Water's latent heat about
2,400 kJ/kg at the low pressures of a distiller and a chondrite heat capacity of 0.8 to 1.1 kJ/kg K
at 0 to 600 C are textbook-range assumptions, not sourced here.

## Short answer

1. **Asteroid feedstock.** Measured water: Ivuna (CI) **12.73 wt%**, Ryugu **6.84 wt%** (almost all
   in clay structure), Murchison (CM) **9 wt%**, Bennu about **6 to 8.5 wt%** (derived from its
   0.84 to 0.95 wt% hydrogen). Carbon: Bennu **4.5 to 4.7 wt%**, Ryugu **4.63**, Ivuna **3.31**.
   Nitrogen: Bennu **0.23 to 0.25 wt%**. Metal: H chondrites about 17 wt% iron-nickel, L 8, LL 4;
   iron meteorites about 91% Fe, 8% Ni, 0.5% Co (slag notes A4, A5).
2. **Water out of rock.** Clay water comes out at **300 to 800 C** (most by 600 C; Murchison keeps 1
   of its 9 wt% at 600 C). The release reaction costs about **2,800 kJ per kg** (0.78 kWh/kg).
   With the rock heated to 600 C: **about 2.0 to 3.8 kWh of heat per kg of water (0.9 to 1.7 kWh a
   pound)** (derived), heat that can be sunlight or reactor heat, not electricity. One resident's
   make-up water at ISS-grade 98% recovery (0.62 t, 1,370 lb, a year) needs **5.5 to 10 t of
   carbonaceous rock a year** and about **140 to 270 W of heat**, continuously (derived). Prototypes
   are tiny: TransAstra's 8 kW solar test drove 130 g of volatiles out of a 1.32 kg simulant; DLR's
   lunar ice rig recovered **2 to 8 g of water an hour** at **15 to 44 kWh per kg**. No asteroid
   water plant has been demonstrated at scale (a negative finding).
3. **Water treatment.** ISS: 98% recovery; its urine distiller works at a heat-pump COP of about
   4, about **170 Wh per kg** (derived); NASA's ground vapour-compression distiller measured **80.5
   Wh per litre** at 16.7 L/h in a 1.5 m3 rack. Earth's biology does it for **0.3 to 0.64 kWh per m3**
   (activated sludge) or **0.4 to 1.15** (membrane bioreactor): **70 to 200 times less per litre**.
   Seawater reverse osmosis **2.7 to 4.0 kWh/m3** (thermodynamic minimum 1.06); thermal distillation
   **11 to 15 kWh-equivalent/m3**. For one resident's 85 L (22 gal) a day: distilling it all costs
   **6.8 kWh a day (285 W)**, a bioreactor **34 to 98 Wh a day** (derived). **No primary source gave
   a treatment plant's floor area per person** (a negative finding); SP-413's 4 m2 a person stays.
4. **Metals.** Carbonyl (Mond) refining: Lewis's NASA apparatus 0 to 250 C at up to 10 atm; Inco's
   Copper Cliff plant **68 atm and 156 C** (trade press). **No published kWh per tonne was found**;
   the reaction heat alone is **755 kWh/t of nickel and 871 kWh/t of iron** (derived from NIST).
   Aluminium electrolysis: **15.1 kWh/kg** typical, **11.7** best, **6.0** theoretical (DOE), plus
   about 5.6 kWh-equivalent/kg (mostly heat) to refine the alumina. Molten regolith electrolysis:
   100 to 135 kWh per kg of oxygen measured (already in the slag notes).
5. **"Oil" from carbon.** Hydrogen dominates: **Sabatier methane 27.6 kWh/kg**, **methanol 10.4
   kWh/kg**, **olefins via methanol-to-olefins 30 to 33 kWh/kg** (electrolysis only, derived; MTO
   needs 2.9 to 3.2 t of methanol a tonne of olefins). Fischer-Tropsch liquids: **52%** power to fuel
   in the base case (46 to 67%), about **69 MJ (19 kWh) per litre** of diesel equivalent. Fossil HDPE
   for comparison: **83.9 MJ/kg** primary energy (46.2 of it in the plastic). The world makes **430.9
   Mt** of plastic a year, **52.5 kg (116 lb) a person** (derived); making that from CO2 would cost
   **about 1,600 to 1,700 kWh a person a year, 180 to 200 W** (derived), so the ship must recycle.
6. **Material use.** World extraction **39 kg a person a day, 14.2 t a year** (derived); steel **209
   kg** a person in new products (2025; 225 kg crude steel, derived); cement **about 460 kg**
   (derived); glass **21 kg** (2014). Built-up stocks: **115 t a person** world average, **335 t** in
   industrial countries. In 2010 discarded stock was **14.5 Gt**, about **2.1 t a person a year**
   and **1.8% of the stock** (derived), and replacing it took about **36%** of what flowed into stocks:
   a maintenance-only economy needs roughly a third of a growing one's building materials (derived).
7. **Reserves.** ISS keeps a minimum **818 L** of drinking water in reserve, raised in 2026 to
   **1,413 L** (about 117 to 202 L, 31 to 53 gal, a person at 7 crew, derived). Fire water (US
   military code): hose streams for **60 minutes** (light and ordinary hazard) or **90** (extra), the
   sprinkler duration as NFPA 13 sets it, and the tank holds **120%** of the demand for that time.
   FEMA: one gallon (3.8 L) a person a day "for several days". NFPA 13 itself could not be read.
8. **Industrial floor.** SP-413: service industry 4, storage 5, waste and water 4, electrical 0.1
   m2 a person (heavy industry outside the habitat). The US has **3.5 m2 (37 sq ft) of enclosed
   manufacturing floor a person**, of which primary metals, chemicals and petroleum together are
   **0.54 m2** (derived from EIA 2022). A 1979 MIT study's space factory made about 100,000 t a year
   with a crew of 440 (ambiguous, see F38).

**For the ship's unsourced 0.5 kW of industry a person** (derived, comparison only): water make-up
from rock 0.14 to 0.27 kW of heat; plastics at Earth's rate from CO2 0.18 to 0.20 kW; steel at
Earth's rate 4 W by scrap or 83 W by hydrogen. Earth-rate new production alone would use most of
the 0.5 kW; the figure holds only if most material is recycled rather than made new.

## Findings

### 1. Asteroid feedstock

**F1. Ryugu and the CI chondrite Ivuna: water and carbon**
- Numbers: Ryugu total H2O 6.84 wt% (0.30 interlayer, 6.54 structural OH), total H 0.94 wt%, total C
  4.63 wt%. Ivuna (CI) total H2O 12.73 wt%, total C 3.31 wt%.
- Quote (pdftotext): "In contrast, Ryugu contains less H2O than Ivuna. The total H2O is 6.84 wt.% including 0.30 wt.% interlayer H2O and 6.54 wt.% structural-OH H2O (Data S6)." Also: "The total H2O for Ivuna is 12.73 wt.%" and "the total carbon is higher in Ryugu (4.63 wt.%) than in Ivuna".
- Source: Yokoyama et al., "The first returned samples from a C-type asteroid show kinship to the
  chemically most primitive meteorites", Science (Hayabusa2), NASA NTRS author copy,
  https://ntrs.nasa.gov/api/citations/20220009715/downloads/MainText_rev1_2_light.pdf ; NASA NTRS
  (copy of a Science paper); source date 9 June 2022; read 2026-12-15.
- Confidence: high (TG-MS and EMIA-Step on returned samples; one Ivuna sample).

**F2. At what temperature the clay gives up its water**
- Numbers: interlayer water gone by 170 C (Ryugu) or 350 C (Ivuna); structural OH 300 to 800 C; the
  main water peak near 600 C; carbonate CO2 at 600 to 800 C.
- Quote (pdftotext; the dash and degree glyphs did not extract and are rendered here): "Dehydroxylation of structural OH in saponite and serpentine occurs at 300 – 800 °C for Ryugu and at 350–800 °C for Ivuna." Also: "the major source is H2O from phyllosilicates (at ~600 °C, Fig. 6)".
- Source: as F1.
- Use: an extraction furnace runs at about 600 to 800 C, not the 100 C of ice.

**F3. Bennu (OSIRIS-REx): hydrogen, carbon, nitrogen**
- Numbers: H 0.84 to 0.95 wt%, C 4.5 to 4.7 wt%, N 0.23 to 0.25 wt% (Table 4), after drying at 120 C.
- Quote (pdftotext; the PDF's dash glyph is rendered as an en dash): "The sample is hydrated (0.84–0.95 wt.% H) and carbon-rich (4.5–4.7 wt.% C), with bulk elemental abundances similar to solar composition." Also: "Samples underwent heating at 120°C for 48 hours in an argon-flushed glovebox to remove adsorbed water."
- Source: Lauretta, Connolly et al., "Asteroid (101955) Bennu in the Laboratory: Properties of the
  Sample Collected by OSIRIS-REx", arXiv:2404.12536 (published in Meteoritics & Planetary Science,
  2024), https://arxiv.org/pdf/2404.12536 ; arXiv/MAPS; source date 18 April 2024 (v1); read
  2026-12-15.
- **Derived**: if all the hydrogen were water, 7.5 to 8.5 wt% H2O; if 81% of it is inorganic as in
  Ryugu (F1), 6.1 to 6.9 wt%. The same arithmetic on Ryugu's 0.94 wt% H gives 6.80, against its
  measured 6.84, which checks the method.
- Confidence: high for H, C, N; medium for the water derivation.

**F4. A CM chondrite (Murchison) heated step by step**
- Numbers: 9 wt% water unheated; 6 at 400 C; 1 at 600 C; 0.6 at 900 C (Karl Fischer titration).
- Quote (pdftotext): "Water content decreases with increasing heating temperature: from 9, 6, 1, 0.6 wt% for unheated, 400, 600, and 900°C-heated Murchison samples, respectively."
- Source: Nakamura, Matsuoka, Yamashita et al. (with Zolensky, NASA JSC), "Mineralogical, Spectral,
  and Compositional Changes During Heating of Hydrous Carbonaceous Chondrites", Lunar and Planetary
  Science Conference abstract, https://ntrs.nasa.gov/api/citations/20170001380/downloads/20170001380.pdf ;
  NASA NTRS / LPI; source date 20 March 2017; read 2026-12-15.
- Use: about 89% of a CM's water is out by 600 C. The derivation in section 2 uses this fraction for
  all three rock types (an assumption for CI and Ryugu).

**F5. Metal-bearing rock (pointer, already sourced in the repository)**
- From the slag notes, not re-read: H/L/LL ordinary chondrites about 17 / 8.3 / 4.1 wt% iron-nickel
  metal (A4, derived from Vernazza et al. 2016 volume percentages); average iron meteorite Fe 90.6,
  Ni 7.9, Co 0.5 wt% (A5, Sanchez et al. 2021, after Buchwald 1975); "about 20% metallic iron-nickel
  alloy" in non-carbonaceous asteroids and M-types "about 99% metal" (A6, Ross 2001); CI water
  equivalent 16.6 wt% upper bound and C 4.13 wt%, CM 10.3 and 2.32 (A2, derived from Lodders 2021).
- Note: F1's measured 12.73 wt% for Ivuna sits below the 16.6 wt% upper bound, as expected (some
  hydrogen is organic).

### 2. Water out of hydrated rock

**F6. The energy of the release reaction, and why heating whole rocks fails**
- Numbers: about 2,800 kJ per kg of volatile released from hydrated silicates (0.78 kWh/kg,
  derived); electric heating judged infeasible at scale.
- Quote (pdftotext): "Note that our review of the literature has shown that the volatile release reaction for hydrated silicate minerals is about 2,800 kJ/kg and is approximately the same for release of carbon dioxide and sulfur dioxide from carbonates and sulfates." Also: "However, the raw power requirements are still so high as to make electrically driven approaches infeasible."
- Source: J. C. Sercel (ICS Associates / TransAstra), "Asteroid Provided In-situ Supplies (APIS)",
  NIAC Phase I Final Report, https://www.nasa.gov/sites/default/files/atoms/files/niac_sercel_phase_i_final_report_tagged.pdf ;
  NASA NIAC; source date 29 February 2016; read 2026-12-15.
- Confidence: medium (a literature-review value inside a concept report, no reference table given).

**F7. The largest asteroid-simulant demonstration found (solar, 8 kW)**
- Numbers: 1.32 kg high-fidelity CI simulant; 220 g spalled off; 130 g of volatiles lost; nearly 15
  minutes of combined operation above 8 kW; excavation 0.7 mm/s.
- Quote (pdftotext): "Before this demonstration the simulant had a mass of 1.32 kg. After the test 220 grams of spall material was collected in the vacuum tank" ... "The remaining 130 grams of mass loss was volatile material." Also: "nearly 15 minutes of combined operation at power levels in excess of 8 kW" (the report spells quartz "quarts" in this sentence).
- Source: as F6.
- **Derived**, low confidence: about 2 kWh of concentrated sunlight for 130 g, about 15 kWh per kg
  of volatiles, but the 15 minutes is combined operation and part of the 130 g may be CO2 and SO2.
  Cryotrapping of water was shown only on "a low fidelity sample".

**F8. The best measured extraction rig (lunar icy regolith, not hydrated rock)**
- Numbers: up to 13 kg of simulant a run at 5 wt% ice; 22.88 to 66.33 g of water recovered per kWh
  (15 to 44 kWh/kg, derived); 2.06 to 7.76 g an hour; peak 73% recovery.
- Quote (pdftotext): "Energy-wise, recovery energy efficiency reached 66.33 g/kWh for the icy glass beads simulant and 22.88 g/kWh for the icy regolith simulant experiments." Also: "The resulting average water recovery rate corresponds from 2.06 g/h to up to 7.76 g/h".
- Source: Kiewiet et al. (four authors, DLR Institute of Space Systems), "Demonstration of integrated lunar water
  extraction and capturing system: overview of results from the LUWEX project", Advances in Space
  Research (open access, CC BY-NC-ND), https://elib.dlr.de/215814/1/1-s2.0-S0273117726000669-main.pdf ;
  DLR / COSPAR; accepted 13 January 2026; read 2026-12-15.
- Use: the state of the art for a whole system is grams an hour. Ice sublimes far below clay's 600
  C, so hydrated rock will not do better per kg.

**F9. A widely quoted low estimate that does not apply to clay water (caution)**
- Numbers: 2 MJ/kg (0.56 kWh/kg) for 10% water; 5.4 MJ/kg for 2%; 20 MJ/kg when water is released
  only near 400 C at 2%.
- Quote (pdftotext; the cp unit is printed this way in the source): "Assuming the target asteroid to have water content of 10%, rest 90% being basalt (cp = 0.84 kg kJ-1K-1), the total process would require 2000 kJ/kg." It assumes ice raised "to melt and evaporate into +50oC steam".
- Source: Janhunen, Merikallio, Paton, "EMMI - Electric Solar Wind Sail Facilitated Manned Mars
  Initiative", arXiv:1409.1036v2, https://arxiv.org/pdf/1409.1036 ; Finnish Meteorological
  Institute / arXiv; source date 20 February 2015; read 2026-12-15.
- Use: do not use the 2 MJ/kg for carbonaceous asteroids; it heats rock only to +50 C and treats the
  water as ice. Its own Mars case (400 C) gives 20 MJ/kg, closer to the derivation below.

**Derived (section 2): heat per kg of water from rock.** Rock heated from 0 to 600 C at 0.8 to 1.1
kJ/kg K (assumption), 89% of its water released (F4), plus 2,800 kJ/kg (F6), no heat recovered:

| Rock | Water recovered | Heat per kg of water | Rock for 0.62 t water a year |
|---|---|---|---|
| CI (Ivuna, F1) | 11.3 wt% | 2.0 to 2.4 kWh | 5.5 t |
| CM (Murchison, F4) | 8.0 wt% | 2.4 to 3.1 kWh | 7.8 t |
| Ryugu-like (F1) | 6.1 wt% | 3.0 to 3.8 kWh | 10.2 t |

The floor, with perfect heat recovery from the spent rock, is the reaction heat, 0.78 kWh/kg. The
0.62 t a year is one comfortable resident's loss at 98% recovery (closed-loop-test.md, 6.3). At 2
to 3.8 kWh/kg that is 1,240 to 2,360 kWh of heat a year, 140 to 270 W continuous.

### 3. Water treatment aboard and on Earth

**F10. ISS today: recovery and the urine processor**
- Numbers: urine recovery 85% to 87% now, 90% targeted; with the Brine Processor about 98% overall;
  the WPA made about 17,900 L in two years (February 2024 to February 2026).
- Quote (pdftotext): "Targeted final percent recovery from US pretreated urine in the UPA is planned for 90%; however, further analysis of returned samples is required." Also: "BPA has processed brine generated by the UPA to further remove water to add to that recovered by the Distillation Assembly and thereby achieve ~98% water recovery."
- Source: Williamson, Wilson (NASA MSFC), Luong (Boeing), Chen (Aerospace Corp.), "Status of ISS
  Water Management and Recovery", ICES-2026-425,
  https://ntrs.nasa.gov/api/citations/20260004140/downloads/2026%20Status%20of%20ISS%20Water%20FINAL.pdf ;
  NASA NTRS / ICES; source date July 2026 (conference 12 to 16 July 2026); read 2026-12-15.
- Negative finding: neither this paper nor BVAD 2022 gives the WRS racks' electrical power.

**F11. How efficient the ISS distiller is**
- Numbers: vapour compression with a COP of about 4.0 on the latent heat; the bowl heaters take 40 to
  50% of process power; the UPA runs a 25% duty cycle for ISS needs.
- Quote (pdftotext): "Current system is energy efficient with a COP of approximately 4.0 (based on the latent energy of the product stream) but stationary bowl heaters consume 40-50% of the total process power." Also: "Current UPA runs on a 25% duty cycle to meet ISS needs."
- Source: Layne Carter (ISS Water Subsystem Manager), "ISS Water Recovery System, Vapor Compression
  Distillation Process in Microgravity" (presentation),
  https://ntrs.nasa.gov/api/citations/20190033326/downloads/20190033326.pdf ; NASA NTRS; source date
  16 October 2019; read 2026-12-15.
- **Derived**: about 2,400 kJ/kg latent heat (assumption) over COP 4 is about 170 Wh per kg of
  distillate.

**F12. A measured vapour-compression distiller: energy, rate, size**
- Numbers: 80.5 Wh per litre at 16.7 L/h; recoveries 94% and 91%; 300 kg; rack 1 x 0.7 x 1.9 m,
  1.5 m3.
- Quote (pdftotext): "running the WFRD at a brine temperature of 50oC gave an average production rate of 16.7 L/hr. The specific energy consumption was 80.5W-hr/L. Data Analysis shows that the water recovery rates were 94% and 91%, respectively."
- Source: Delzeit, Flynn (NASA Ames), Carter, Long (NASA MSFC), "Results and Interpretation of the
  WFRD ELS Distillation Down-Select Test Data",
  https://ntrs.nasa.gov/api/citations/20100027529/downloads/20100027529.pdf ; NASA NTRS; source date
  31 March 2010; read 2026-12-15.
- **Derived**: one resident's 85 L a day (1.7 L lost at 98%) distilled at 80.5 Wh/L is 6.8 kWh a
  day, 285 W. One such rack (16.7 L/h, about 400 L a day) serves about 4 or 5 residents if every
  litre is distilled.

**F13. Consumables and recovery rates (BVAD)**
- Numbers: WPA expendables about 472 kg a year of resupply; UPA recovers about 70% (Russian) or 85%
  (US) of urine water; advanced processors recover 95 to more than 99% of greywater.
- Quote (pdftotext): "These expendable parts on the WPA represent an associated resupply requirement of approximately 472 kg/year (1,040 lbm/year)" Also: "Most advanced physicochemical water processors recover up to 95 to more than 99% of the water from the input greywater stream."
- Source: Life Support Baseline Values and Assumptions Document, NASA/TP-2015-218570 Rev 2,
  https://ntrs.nasa.gov/api/citations/20210024855/downloads/BVAD_2.15.22-final.pdf ; NASA; source
  date February 2022; read 2026-12-15.
- Use: physicochemical water recovery has a filter-bed supply chain (about 0.5 t a year for the
  ISS's processor; BVAD cites it to Carrasquillo 2005 and does not give the crew size), part of the
  "equipment replacement" loop that does not close.

**F14. Earth's wastewater plants: energy per cubic metre**
- Numbers: 0.4 to 0.9 kWh per m3 in general; 0.6 to 1.5 at the three plants studied.
- Quote (page reader): "WWTP energy consumption generally ranges from 0.4 to 0.9 kWh/m3 treated wastewater"
- Source: Kłosok-Bazan, Rak, Boguniewicz-Zabłocka, Kuczuk, Capodaglio, "Evaluating Energy Efficiency
  Parameters of Municipal Wastewater Treatment Plants...", Energies 17(22):5745,
  https://www.mdpi.com/1996-1073/17/22/5745/html ; MDPI (peer reviewed); source date 17 November
  2024; read 2026-12-15.

**F15. Membrane bioreactor against conventional activated sludge**
- Numbers: MBR 0.4 to 1.15 kWh per m3; conventional activated sludge (CAS) 0.3 to 0.64.
- Quote (page reader): "energy consumption for MBRs is between 0.4 and 1.15 kWh per cubic meter" and "CAS processes consume 0.3 to 0.64 kWh per cubic meter"
- Source: EurekAlert! highlight of Gao, Jin, Xiao, "Techno-Economic and Environmental Impact
  Assessment of Membrane Bioreactors for Wastewater Treatment: A Review", Engineering, doi
  10.1016/j.eng.2025.05.001, https://www.eurekalert.org/news-releases/1097470 ; Higher Education
  Press; source date 8 September 2025; read 2026-12-15.
- Confidence: medium (a press summary of a peer-reviewed review; the review itself not read).
- **Derived**: one resident's 85 L a day at these rates is 34 to 98 Wh a day, against 6.8 kWh a day
  to distil it (F12): biology is about 70 to 200 times cheaper per litre.

**F16. Desalination energy (reverse osmosis and thermal)**
- Numbers: seawater RO 2.70 kWh/m3 at the best US plant (Carlsbad), 3.3 US typical, 4.00 global
  typical; thermodynamic minimum 1.06; MSF 15.0 kWh-equivalent/m3 (4.0 electric, 11.05 thermal);
  MED-TVC 11.00 (1.00 electric, 10.00 thermal).
- Quote (pdftotext): "A value of 2.7 kWhe/m3 (with energy recovery) at the Carlsbad facility for the RO unit operation" ... "The resulting weighted CT energy intensity used in this is report is 3.3 kWhe/m3, which includes energy recovery." (typo "this is report" in the source)
- Source: U.S. DOE, "Bandwidth Study on Energy Use and Potential Energy Saving Opportunities in U.S.
  Seawater Desalination Systems",
  https://www.energy.gov/sites/default/files/2017/12/f46/Seawater_desalination_bandwidth_study_2017.pdf ;
  U.S. DOE; source date October 2017; read 2026-12-15. Table 6-1 gives the 1.06 minimum; section
  3.1.2 the MSF figure; section 4.2.3 the MED-TVC figure.
- Use: RO is for salty water. The ship's waste water is not seawater, so RO and distillation figures
  bound the physicochemical route; the brine is what the biological loop must take back.

**F17. Treatment plant floor area per person (mostly a negative finding)**
- No primary source read today gives a treatment plant's area per population equivalent for
  activated sludge or MBR. EPA's MBR fact sheet (2007,
  https://www.epa.gov/sites/default/files/2019-08/documents/membrane_bioreactor_fact_sheet_p100il7g.pdf)
  says only that "less space is required" (pdftotext), with no number.
- Search snippet only (not read): constructed wetlands "1.1 ± 0.5 m2 PE−1" to "7.8 ± 4.7 m2 PE−1"
  depending on aeration design (source page not identified; do not cite).
- Keep SP-413's 4 m2 a person ("40,000 m2 for waste and water treatment and recycling", finding
  2026-11-06, S8), which is a 1975 estimate "By analogy with Earth-like situations".

### 4. Metals

**F18. Why carbonyl refining suits asteroid metal (Lewis, for NASA)**
- Quote (pdftotext): "The only reagent necessary is carbon monoxide, which is released upon heating every known class of meteorite." Also: "It is indeed remarkable that the low-energy route to ironmaking also gives a natural and highly effective route to making pure metal separates."
- Also: cobalt needs "the high pressures necessary for cobalt carbonyl formation".
- Source: J. S. Lewis (Lunar and Planetary Laboratory, University of Arizona), "Extraction of
  volatile and metals from extraterrestrial materials" (NASA Space Engineering Research Center
  report), https://ntrs.nasa.gov/api/citations/19910015913/downloads/19910015913.pdf ; NASA NTRS;
  source date 1990; read 2026-12-15.
- Confidence: high that this is the claim; no energy figure is given.

**F19. Lewis's laboratory conditions**
- Numbers: gas mixtures compressed to 10 atm; 0 to 250 C.
- Quote (pdftotext; "presssure" is spelled so in the source): "compressing the mixtures to a presssure of 10 atmospheres; and regulating temperatures over the range 0 to 250°C."
- Source: J. S. Lewis, "Extraction of Volatiles and Metals From Extraterrestrial Ores",
  https://ntrs.nasa.gov/api/citations/19910015891/downloads/19910015891.pdf ; NASA NTRS; source date
  1989; read 2026-12-15.

**F20. An industrial carbonyl plant (Inco, Copper Cliff)**
- Numbers: about 68 atm and 156 C in the reactor.
- Quote (page reader; "1,0000" is the source's typo for about 1,000 psi): "high pressure (1,0000 psi or 68 atm) and relatively low temperature (156C)."
- Source: Canadian Mining Journal staff, "Specialty Products To Fill Nickel Niches",
  https://canadianminingjournal.com/featured-article/specialty-products-to-fill-nickel-niches ;
  Canadian Mining Journal (trade press); source date 1 April 2000; read 2026-12-15. A 2002 article
  from the same journal says only that the process "consumes relatively low energy levels" (page
  reader, https://canadianminingjournal.com/featured-article/operations-special-products).
- Confidence: medium (trade press, not the operator's own document).
- **Negative finding**: no source read today gives carbonyl refining's energy per tonne.

**F21. Carbonyl reaction heat (NIST thermochemistry)**
- Numbers (gas, standard enthalpy of formation): Ni(CO)4 -601.58 kJ/mol; Fe(CO)5 -727.85 kJ/mol; CO
  -110.53 kJ/mol.
- Quote (the WebBook's HTML table, fetched directly, tags stripped): "ΔfH°gas -601.58 kJ/mol" (Ni(CO)4, Chase 1998), "ΔfH°gas -727.85 kJ/mol" (Fe(CO)5, Chase 1998), "ΔfH°gas -110.53 ± 0.17 kJ/mol" (CO, CODATA).
- Source: NIST Chemistry WebBook, SRD 69, entries C13463393, C13463406 and C630080,
  https://webbook.nist.gov/cgi/cbook.cgi?ID=C13463393&Units=SI&Mask=1 ; NIST; data reviewed 1978
  (carbonyls) and 1984 (CO); read 2026-12-15.
- **Derived**: Ni + 4 CO -> Ni(CO)4 releases 159.5 kJ/mol, so decomposing it back to metal takes at
  least **755 kWh per tonne of nickel**; Fe + 5 CO -> Fe(CO)5 releases 175.2 kJ/mol, **871 kWh per
  tonne of iron**, before heat losses and gas compression. This is heat at about 150 to 250 C, and
  the formation step gives the same heat back. Compare 180 kWh/t for an arc furnace on scrap and
  3,480 kWh/t by hydrogen (sizes README 8.1).

**F22. Aluminium electrolysis (Hall-Héroult)**
- Numbers (on-site, US, 2010): current typical 23,388 Btu per lb of aluminium; state of the art
  18,109; thermodynamic minimum 9,271; alumina refining 8,660 per lb of aluminium.
- Quote (pdftotext; Table 3-2 is a table with no sentence, so the definition is quoted): "All estimates are for on-site energy use (i.e., energy consumed within the plant boundary)." The electrolysis row reads "23,388" (current typical), "18,109" (state of the art, Table 4-2) and "9,271" (thermodynamic minimum).
- Source: U.S. DOE, "Bandwidth Study on Energy Use and Potential Energy Saving Opportunities in U.S.
  Aluminum Manufacturing",
  https://www.energy.gov/sites/prod/files/2017/12/f46/Aluminum_bandwidth_study_2017.pdf ; U.S. DOE;
  source date September 2017; read 2026-12-15. The table's layout was jumbled in extraction; the
  electrolysis row was confirmed by its consumption, 24.92 TBtu a year, in both tables.
- **Derived**: 15.1 / 11.7 / 6.0 kWh per kg; alumina refining about 5.6 kWh-equivalent per kg of
  aluminium, mostly fuel heat.
- The International Aluminium Institute's statistics page (read; robots allow) defines the measure,
  "Primary aluminium smelting energy intensity is reported as AC and DC power used for electrolysis
  by the Hall-Héroult" (page reader), but its values load by script and could not be read. A search
  snippet only (Statista citing IAI) gives a 2021 world average of 14,114 kWh/t; not verified.

**F23. Molten regolith electrolysis (pointer)**
- Already in the slag notes, not re-read: a 25 kg NASA demonstration measured "0.3 Mols O2/kW-hr",
  about 104 to 135 kWh per kg of oxygen (A19, 2026); modelled plants 50 to 125 kWh/kg (A20); a
  plant study 114 kWh per kg of oxygen, about 56 per kg of total product, metal and oxygen together
  (A25).

### 5. "Oil" aboard: carbon chemistry from CO2 and water

**F24. Fischer-Tropsch liquids from co-electrolysis**
- Numbers: power-to-fuel efficiency 46 to 67%; base case (80% electrolysis efficiency) 52%; about
  69 MJ per litre of diesel equivalent in total, 59 of it for co-electrolysis.
- Quote (pdftotext): "The results from the process simulations indicated a power-to-fuel efficiency that varied between 46% and 67%, with a decisive share of the energy consumption of the co-electrolysis process within the energy balance." Also: "The assumed base case electrolysis efficiency of 80% resulted in a PtL efficiency of 52%".
- Source: Peters, Wegener, Samsun, Schorn, Riese, Grünewald, Stolten (Forschungszentrum Jülich), "A
  Techno-Economic Assessment of Fischer-Tropsch Fuels Based on Syngas from Co-Electrolysis",
  Processes 10(4):699, doi 10.3390/pr10040699,
  https://mdpi-res.com/d_attachment/processes/processes-10-00699/article_deploy/processes-10-00699.pdf ;
  MDPI (peer reviewed); source date 4 April 2022; read 2026-12-15.
- Confidence: medium (process simulation, not a plant).
- **Derived**: 69 MJ/L is 19.2 kWh per litre (73 kWh a US gallon). Stoichiometry alone (3 H2 per
  CH2 unit at 55 kWh/kg H2) gives 23.7 kWh per kg of hydrocarbon, consistent.

**F25. Methanol to olefins (the route to polyethylene and polypropylene)**
- Numbers: 2.9 to 3.2 t of methanol per tonne of olefins.
- Quote (page reader): "Converting one tonne of olefins through the MTO process requires approximately 2.9 to 3.2 tonnes of methanol"
- Source: The Global Methanol Alliance (Methanol Institute), "Methanol-to-Olefins (MTO)",
  https://methanol.org/what-chemicals-mto ; industry association; no date on the page (footer ©
  2026); read 2026-12-15. A licensor figure of 2.6 to 2.7 t/t for DMTO-II came from a search
  snippet only.
- **Derived**: methanol from CO2 + 3 H2 needs 0.189 kg H2 per kg, 10.4 kWh/kg at 55 kWh/kg H2; so
  olefins cost 30 to 33 kWh per kg (electrolysis only) and consume 4.0 to 4.4 kg of CO2 per kg.
  Sabatier methane (CO2 + 4 H2) needs 0.503 kg H2 per kg, 27.6 kWh per kg of methane.

**F26. Polyethylene's energy today (fossil, cradle to gate)**
- Numbers (per kg of polymer, primary energy, gross calorific value): HDPE 83.9 MJ (46.2 in the
  polymer, 37.7 process); LDPE 86.8; LLDPE 81.7; PP 78.4.
- Quote (pdftotext): "The primary energy demand (system input) in MJ/kg indicates the cumulative energy requirements at the resource level, accrued along the entire process chain (system boundaries), quantified as gross calorific value (upper heating value, UHV)." Table 6 row: "Total primary energy demand [MJ UHV] 83.9 86.8 81.7 78.4".
- Source: Plastics Europe, "Eco-profile of Polyolefins: HDPE, LDPE, LLDPE, PP" (in
  https://plasticseurope.org/wp-content/uploads/2026/03/PE-and-PP.zip) ; Plastics Europe (industry
  association); source date January 2026; read 2026-12-15.
- **Derived**: 83.9 MJ is 23.3 kWh of primary (mostly fossil) energy per kg; the CO2 route of F25 is
  30 to 33 kWh of electricity per kg, before polymerisation.

**F27. World plastic production**
- Numbers: 430.9 Mt in 2024 (370.6 Mt in 2018).
- Quote (pdftotext; chart labels, no sentence): "2024 World plastics production" ... "430.9 Mt".
- Source: Plastics Europe, "Plastics the Fast Facts 2025",
  https://plasticseurope.org/de/wp-content/uploads/sites/3/2025/10/PE_TheFacts_25_digital-A4.pdf ;
  Plastics Europe; source date October 2025; read 2026-12-15.
- **Derived**: 52.5 kg a person a year; made new from CO2 at 30 to 33 kWh/kg, 1,575 to 1,733 kWh a
  person a year, 180 to 198 W continuous.
- Negative: the OECD Global Plastics Outlook was not read (OECD keeps its PDFs under a path its
  robots.txt disallows to all readers).

### 6. Material use per person

**F28. World material use (UNEP International Resource Panel)**
- Numbers: 30 to 106 billion tonnes since 1970; 23 to 39 kg per person per day; +60% by 2060;
  low-income countries use six times less than high-income ones.
- Quote (page reader): "growth in resource use since 1970 from 30 to 106 billion tonnes" and "from 23 to 39 kilogrammes of materials used on average per person per day"; "low-income countries consume six times less materials and generate 10 times less climate impacts than those living in high-income countries."
- Source: International Resource Panel, "Global Resources Outlook 2024 - Press release",
  https://resourcepanel.org/news-events/global-resources-outlook-2024-press-release ; UNEP IRP;
  source date 1 March 2024; read 2026-12-15. (unep.org refuses ClaudeBot and anthropic-ai, so the
  report itself was not read.)
- **Derived**: 39 kg a day is 14.2 t a person a year, food, fuel and building materials together.

**F29. Steel per person (worldsteel)**
- Numbers: 209 kg of steel in new products per person in 2025; world crude steel 1,849 Mt in 2025.
- Quote (pdftotext; the sentence is split across overlapping text in the PDF): "Globally, 209 kg of steel" (the rest of the sentence, "was used in new products per person in 2025", is from a search snippet of the same booklet). The crude steel table reads "2025 1 849" (million tonnes).
- Source: worldsteel, "World Steel in Figures 2026",
  https://worldsteel.org/wp-content/uploads/World-Steel-in-Figures-2026.pdf ; World Steel
  Association; source date 2026; read 2026-12-15.
- **Derived**: 225 kg of crude steel a person (1,849 Mt over 8.2 billion). At 0.18 MWh/t by scrap or
  3.48 by hydrogen, 209 kg costs 38 or 727 kWh a person a year.

**F30. Cement (USGS)**
- Numbers: world cement production 3.9 billion t in 2024, 3.8 billion t in 2025 (estimated).
- Quote (pdftotext, table row): "World total (rounded) 3,900,000 3,800,000" (thousand metric tons, 2024 and 2025).
- Source: U.S. Geological Survey, Mineral Commodity Summaries 2026, "Cement",
  https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-cement.pdf ; USGS; source date January 2026;
  read 2026-12-15.
- **Derived**: about 463 kg a person a year.

**F31. Glass**
- Numbers: 150 Mt in 2014, about 21 kg a person.
- Quote (page reader): "Global glass production grew to 150 million tonnes (Mt) in 2014, equating to approximately 21 kg per person."
- Source: Westbroek, Bitting, Craglia, Azevedo, Cullen, "Global material flow analysis of glass: From
  raw materials to end of life", Journal of Industrial Ecology 25(2):333-343, doi 10.1111/jiec.13112,
  abstract at https://ideas.repec.org/a/bla/inecol/v25y2021i2p333-343.html ; RePEc listing of a
  Wiley journal; source date April 2021; read 2026-12-15.

**F32. Stocks, and what maintenance alone takes (Krausmann et al.)**
- Numbers (2010): in-use stocks 792 Gt; 115 t a person world average, 335 t in industrial
  countries, 38 t in the rest of the world (outside China); half of all extraction builds stocks;
  primary inputs to stocks 36 Gt a year plus 4.8 Gt recycled; discarded stock 14.5 Gt a year, half
  of it concrete; recycling 12% of inflows.
- Quote (the PMC full-text HTML, fetched directly, tags stripped): "Average material stocks in industrial countries amounted to 335 Mg/cap (± 4%) in 2010" and "We find that outflows from stocks increased from 0.8 Pg/yr in 1900 to 14.5 Pg/yr (± 7%) in 2010, half of which was concrete". Also: "The other half of global resource extraction is used to build up more or less long-lived material stocks."
- Source: Krausmann et al., "Global socioeconomic material stocks rise 23-fold over the 20th century
  and require half of annual resource use", PNAS 114(8):1880-1885, doi 10.1073/pnas.1613773114,
  https://pmc.ncbi.nlm.nih.gov/articles/PMC5338421/ ; PNAS via PubMed Central; source date 2017;
  read 2026-12-15.
- **Derived**: stock turnover 14.5 / 792 = 1.8% a year; discarded stock 2.1 t a person a year
  (2010); replacing it took 36% of the 40.8 Gt that flowed into stocks. An industrial-country stock
  of 335 t turning over at 1.8% needs about 6 t a person a year just to maintain. A maintenance-only
  ship needs roughly a third of the building materials of a growing economy, but the larger its
  stock per person, the larger that third.

### 7. Storage and reserves

**F33. ISS water reserve**
- Numbers: a minimum of 818 L of potable water held in reserve; raised to 1,413 L in 2026 for a new
  evaporative cooler; 2,558 L stored in total at the time of writing.
- Quote (pdftotext): "Finally, a reserve of a minimum of 818 L (1803 lbs) of potable water is stored on ISS" and "in early 2026, the ISS Program has agreed to increase this reserve to 1413 liter in preparation for enhanced contingency vehicle cooling capabilities".
- Source: as F10.
- **Derived**: 117 L (31 gal) a person at 818 L, 202 L (53 gal) at 1,413 L, for a crew of 7
  (assumption).
- Negative findings: no submarine water-reserve rule and no NASA-STD-3001 contingency duration in
  days could be read today (the standard's briefs give 2.5 L a crewmember a day for drinking, a
  search snippet only).

**F34. Fire water: duration and tank size (US military facilities code)**
- Numbers: sprinkler supply duration per NFPA 13; hose streams 950 L/min (250 gpm) for 60 minutes at
  light and ordinary hazard, 1,900 L/min (500 gpm) for 90 minutes at extra hazard (ceilings up to
  18.3 m); tanks hold 120% of the demand for the duration.
- Quote (pdftotext): "The water supply must be capable of providing the minimum duration requirements of NFPA 13 for the protection method selected." Also: "The total usable supply stored must be equal to 120% of the Facility's maximum required Fire Water Demand for the applicable duration specified in this UFC plus any applicable domestic or industrial demand." (change markers removed). Table 9-4 rows: "Light 250 (950) 500 (1900) 60", "Ordinary 250 (950) 500 (1900) 60", "Extra 500 (1900) 500 (1900) 90".
- Source: UFC 3-600-01, "Fire Protection Engineering for Facilities", 8 August 2016, Change 6, 6 May
  2021, https://www.wbdg.org/FFC/DOD/UFC/ufc_3_600_01_2016_c6.pdf ; U.S. Department of Defense via
  WBDG; source date 6 May 2021; read 2026-12-15.
- **Derived**: hose streams alone, 68 m3 (18,000 gal) for a light-hazard area and 205 m3 (54,000
  gal) for an extra-hazard area, before the sprinkler demand is added.
- Negative: NFPA 13's own duration table was not read (nfpa.org disallows its document paths to all
  readers).

**F35. Household emergency water (FEMA)**
- Quote (page reader): "Store at least one gallon of water per person per day for several days, for drinking and sanitation."
- Source: Ready.gov, "Water", https://www.ready.gov/water ; FEMA; last updated 22 February 2021;
  read 2026-12-15.

### 8. Industrial floor area per person

**F36. SP-413 (pointer)**
- Already in the repository (finding 2026-11-06, S3 and S8), not re-read: service industry 4 m2 a
  person, storage 5, waste and water treatment 4, electrical 0.1, communications 0.05; the settlement
  did its heavy work in a separate zero-g factory, so these are light industry only.

**F37. US manufacturing floor (EIA)**
- Numbers (2022): 12,387 million sq ft of enclosed manufacturing floor in all; primary metals 669;
  chemicals 1,124; petroleum and coal products 133.
- Quote (pdftotext, footnote): "in the total row, (12,387 million square feet) divided by (73,966.6 square feet) equals 167,467, which is the number of reporting establishments (weighted)".
- Source: U.S. EIA, 2022 Manufacturing Energy Consumption Survey, Table 9.1 "Enclosed floorspace and
  number of establishment buildings, 2022",
  https://www.eia.gov/consumption/manufacturing/data/2022/pdf/Table9_1.pdf ; U.S. EIA; released March
  2026; read 2026-12-15.
- **Derived** (333 million people): 3.5 m2 (37 sq ft) of manufacturing floor a person; primary metals
  0.19, chemicals 0.31, petroleum and coal 0.04 m2 a person, 0.54 together. The US imports many
  manufactured goods, so this understates what a self-sufficient economy needs; it supports the
  space program's 6 m2 a person of heavy industry as generous rather than short.

**F38. A space manufacturing facility (MIT for NASA, 1979)**
- Numbers: the reference factory, sized to build one 10 GW solar power satellite a year, outputs
  about 100,000 t a year; the summary's conclusion states an operating crew of 440 "Based on 9
  SPS/year".
- Quote (pdftotext of a 1979 scan; the text layer is OCR with spaced letters and errors, here as
  extracted): "output of the.reference Shr' i s therefore roushly 100,000 tons per year" (read as
  "reference SMF is therefore roughly"), and, with the letter spacing removed, "Based on 9 SPS/year the SMF will require non-recurring costs of $11.6 billion" ... "and an operating crew of 440."
- Source: MIT Space Systems Laboratory, "Extraterrestrial processing and manufacturing of large space
  systems. Volume 3: Executive summary" (NASA CR),
  https://ntrs.nasa.gov/api/citations/19790025058/downloads/19790025058.pdf ; NASA NTRS; source date
  September 1979; read 2026-12-15.
- Confidence: low for any ratio: the 100,000 t is for one satellite a year and the crew of 440 is
  stated for nine, so tonnes per worker could be about 230 or about 2,000 (derived). No floor area
  is given.

## Could not read, and negative findings

- OECD Global Plastics Outlook: OECD's PDFs sit under `/content/dam/oecd/`, disallowed to all.
- UNEP's own Global Resources Outlook pages: unep.org refuses ClaudeBot and anthropic-ai (the IRP's
  press release on resourcepanel.org was used).
- NFPA 13 and 22: nfpa.org disallows its document paths to all readers; UFC 3-600-01 was used.
- Science.org and nature.com refuse anthropic-ai and ClaudeBot: Yokoyama et al. was read on NTRS.
- German Environment Agency power-to-liquids papers: the PDF links returned HTML or 404.
- IAI smelting energy values: loaded by script; DOE's bandwidth study used instead.
- Garenne et al. 2014 (CI/CM water by thermogravimetry): HAL put up a bot challenge, ISTerre's copy
  was 404. A search snippet gives CI "around 20 wt.%" and CM "9 wt.%" (not verified; F1 and F4 are
  measured values instead).
- Coimbra repository (Cardoso et al. 2021, MBR 0.33 kWh/m3): unreachable.
- The EPA archive host `19january2021snapshot.epa.gov` refuses ClaudeBot and anthropic-ai; a copy
  fetched by mistake was deleted unread, and the live epa.gov copy was used.
- No source for: carbonyl refining's energy per tonne; a treatment plant's floor area per person; a
  demonstrated asteroid water plant beyond grams; ISS water racks' electrical power; submarine water
  reserves in days.
