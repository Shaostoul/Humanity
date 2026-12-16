# Ship utilities: power and data distribution (research 2026-12-15)

Every figure below carries a verbatim quote, its URL, publisher, the page's own date where shown,
and "read 2026-12-15". "Computed" marks arithmetic done here from the quoted figures, not a source
figure. "Search summary only" marks a figure seen only in a search result, not read at the source.
Nothing here is a design; the numbers are for the designer.

## Short answer

**Medium voltage (MV) and feeders**
- IEC standard MV system voltages (Series I): **10, 11, 20, 22, 30, 33 kV**, equipment rated 12, 24
  and 36 kV; low voltage **230/400 V** (F1).
- One 300 mm2 aluminium XLPE single-core circuit (trefoil, buried, IEC 60287 basis): **425 A at 11 kV
  = about 8.1 MVA**; **435 A at 33 kV = about 24.9 MVA**; copper at 33 kV 555 A = about 31.7 MVA
  (computed from F2, F3). In free air: 510 A (9.7 MVA) and 520 A (29.7 MVA) (computed).
- Ring main units (RMUs): gas-insulated, "up to 24 kV and 630 A", that is about **12 MVA at 11 kV,
  24 MVA at 22 kV** through one unit (computed from F4).
- UK practice: MV circuits "normally operated radially (i.e. as open rings)", each section back-fed
  under a first-circuit outage within **6 switching operations**; group demand of 12 to 60 MW
  mostly restored within **15 minutes** (F5, F6).

**Substations**
- UK distribution transformers: **200 to 1,500 kVA** in the DNO's table; largest ground-mounted
  unit **1,000 kVA** (F7, F8).
- Packaged secondary substation, 1 x 1,000 kVA: **3.0 x 2.36 m** (about 7.1 m2, **7 m2 per MVA**);
  walk-in 2 x 1,250 kVA: **5.4 x 3.26 m** (17.6 m2, also 7 m2 per MVA) (F9, computed).
- A packaged 33/11.5 kV primary substation, **12 MVA** (options 7.5, 15, 20 MVA): site **17 x 13 m,
  5.5 m high**, that is **18 m2 per MVA at 12 MVA, 11 m2 per MVA at 20 MVA** (F10, computed).
- A UK DNO caps one 33/11 kV transformer at 29 MVA, 58 MVA with two (search summary only, F11).
- Gas-insulated substations are "about 60% to 75% smaller in footprint" than air-insulated (F12).

**Diversity (what sizing without it costs)**
- UK after-diversity maximum demand (ADMD) per gas-heated home: **0.9 to 2.3 kW** (1 to 5
  bedrooms); one home's own maximum demand = 2 x ADMD + 8 kW, so **11.4 kW for a 3-bedroom
  home** (F13, F14).
- The home grid's **58 to 66 kVA** per home is **34 to 39 times** a 3-bedroom ADMD of 1.7 kW. For
  500 homes: **29 to 33 MVA undiversified versus about 0.85 MW** by UK ADMD (computed, power factor
  taken as 1).
- US NEC Table 220.84 multifamily demand factor: **41% for 12 units** in a published worked example.
  The NEC text itself was not read (F16, negative).

**Batteries**
- Tesla Megapack 2 XL: **3,916 kWh / 979 kW** (4-hour) or 3,854 kWh / 1,927 kW (2-hour); **8.8 x 1.65
  x 2.785 m**, 38,100 kg max; round trip 93.7% / 92.0%; 480 V AC. That is **3.7 m2 per MWh** of
  enclosure footprint (F17, computed).
- NFPA 855 (2023, TIA 23-1): ESS units **at least 3 ft (914 mm) apart** unless fire and explosion
  testing (UL 9540A) shows less is adequate (F18).

**DC distribution**
- ISS: **160 V DC primary** (regulated 115 to 173 V; "near the highest practical limit before
  plasma arcing becomes a concern"), **120 V DC secondary**, 6.25 kW per DC-DC converter unit; 76 kW
  US plus 29 kW Russian (28 V) = 105 kW (F19).
- Data-centre and telecom DC: **380 V nominal, 260 to 400 V DC normal service range** (ETSI EN
  300 132-3-1; EMerge Alliance) (F20, F21). A current 51.2 Tb/s switch's power supplies accept
  **240 to 380 V DC** (F25).

**Data**
- XGS-PON: **10 Gbit/s symmetric** (9.95328 Gbit/s line rate); **1:64 physical split minimum**,
  256-way logical; **20 km** minimum reach, 60 km logical, 40 km differential (F22).
- GPON: 2.4 down / 1.2 up Gbit/s; split 1:64 physical, 1:128 logical; 20 km physical, 60 km logical
  (F23).
- At 1:64 a full XGS-PON port gives about **156 Mbit/s each** if all 64 homes pull at once, 311 at
  1:32 (computed); 500 homes need **8 ports at 1:64** (computed). One 16-port OLT card: 89 W, two
  100G uplinks; 256 ports and 32,768 ONTs per chassis at 1:128 (F24).
- Leaf/spine switch: Arista 7060X6, **64 x 800G, 51.2 Tb/s, 2RU, 640 W typical / 2,218 W max** (F25).
- Data centres: average **PUE 1.52** (2026); largest sites 1.45; 23% below 1.3. Average modal rack
  **over 11 kW**, 7.8 kW without the new super-dense sites (F26). UPS efficiency "95% or higher"
  (F27). Floor area per rack: no primary source read (F27, negative).
- US FCC fixed broadband benchmark **100/20 Mbit/s**, kept in 2026; the 1,000/500 long-term goal
  was abolished (F28).

**Lighting**
- Best-practice LED luminaire efficacy: **158 lm/W** (troffer), 133 lm/W (outdoor area light) from
  2020 components; 90th-percentile listed troffer **131 lm/W**; DOE 2050 goal 214 lm/W (F29).
- Melanopic DER of typical white LEDs (Ra 80): **0.41 at 2700 K, 0.45 at 3000 K, 0.63 at 4000 K,
  0.87 at 6500 K** (Ra 90: 0.45, 0.49, 0.66, 0.94) (F30).
- Recommended daytime minimum **250 lux melanopic EDI** at the eye (F31). Photopic lux needed:
  **about 556 lux at 3000 K, 397 at 4000 K, 287 at 6500 K** (Ra 80) (computed: 250 / DER). At
  158 lm/W, 556 lux is 3.5 W per m2 of lit plane if every lumen landed there (computed; real rooms
  lose some).
- Daylight: luminous efficacy of total solar radiation **110 lm/W**, extraterrestrial 94 lm/W
  (F32). So 1,000 W/m2 of sunlight is about **110,000 lux** (computed, 1,000 W/m2 assumed).

**Turf and pasture light**
- Bermudagrass minimum DLI: **23.3 to 39.8 mol/m2/day** by cultivar at high mowing (TifEagle 33.7,
  Tifway 23.3), more at low mowing (TifEagle 38.5); lawn-height summer minimums 19.6 to 21.0
  (bermudagrass), **10.3 to 11.8** (zoysiagrass, St. Augustinegrass) (F33).
- Creeping bentgrass putting green: **30 mol/m2/day** (F34). Tall fescue and Kentucky bluegrass: no
  minimum-DLI study found; turfgrasses could not acclimate to 4 mol/m2/day (F34, negative).
- Pasture: open-field summer PAR **36 to 44 mol/m2/day** (Missouri); all 43 forages yielded the same
  or more at **45% of full sun (about 16 to 20 mol/m2/day, computed)**, 31 of 43 at 20% (about 7 to
  9, computed), without root competition (F35). Cool-season forages are light-saturated below full
  sun (F35).
- For scale: 30 mol/m2/day is **521 umol/m2/s for 16 hours** (computed).

**Stirling converters**
- NASA ASC-1: **38% efficiency, 88 W AC, 850 °C hot, 90 °C cold** (about 56% of Carnot, computed) (F36).
- KRUSTY (2018): converters rated 80 W at 650/100 °C made **about 90 W** at **about 35% component,
  25% system efficiency**; 33% at 640 °C hot and 60 °C cold; reactor 5.0 kWt, fuel to 880 °C (F37).

## Findings

### Medium-voltage distribution

**F1. IEC standard voltages (IEC 60038:2009).**
Table 3 is titled "AC three-phase systems having a nominal voltage above 1 kV and not exceeding 35
kV and related equipment"; its Series I rows read (highest voltage for equipment, then nominal
system voltages, kV): "12 11 10", "24 22 20", "36 33 30" (the 36/33/30 row footnoted "The
unification of these values is under consideration."). Notes: "It is recommended that in any one
country, the ratio between two adjacent nominal voltages should be not less than two." and "In a
normal system of series I, the highest voltage and the lowest voltage do not differ by more than
approximately ±10 % from the nominal voltage of the system." Low voltage: "The value of 230/400 V is
the result of the evolution of 220/380 V and 240/415 V systems".
Source: IEC 60038 Edition 7.0 2009-06, IEC, copy incorporated by reference in US law at
https://law.resource.org/pub/us/cfr/ibr/inc/iec/iec.60038.2009.pdf (Public.Resource.Org). Read
2026-12-15. A consolidated edition with Amendment 1:2021 exists (search summary only); not read, so
any change to these rows is unchecked.

**F2. 11 kV aluminium XLPE cable ampacity (Prysmian).**
"Physical & Electrical Characteristics - Aluminium 6.35/11 kV", "Single Core Light Duty Screened
Unarmoured" (product 1CALX11LD). For 240 and 300 mm2: "In Ground, Direct Buried (A)" 380 and 425;
"In Ground, in Singleway Ducts (A)" 340 and 375; "In Free Air, Unenclosed & Spaced from Wall (A)"
440 and 510.
Rating basis, same guide: "The current ratings indicated in this manual have been based on the
calculation procedures as recommended in IEC 60287 and the following assumptions." Listed: "Max.
continuous conductor temp. = 90°C", "Ambient air temperature = 40°C", "Ambient ground temperature =
25°C", "Depth of laying = 0.8m", "Thermal resistivity of soil = 1.2°C.m/W", three single cores "in
trefoil formation touching throughout".
Source: Prysmian Australia, "Medium Voltage Guide V1",
https://australia.prysmian.com/sites/australia.prysmian.com/files/2025-11/Medium%20Voltage_Guide_V1.pdf
("© PRYSMIAN 2024", code ANZ/250409, posted 2025-11). Read 2026-12-15.
Computed: 11 kV x 425 A x √3 = 8.1 MVA buried; 9.7 MVA in air.

**F3. 33 kV XLPE cable ampacity (Prysmian, same guide).**
Aluminium 19/33 kV single core light duty, 240 and 300 mm2: "Direct Buried" 385 and 435 A; "in
Singleway Ducts" 370 and 415 A; "Unenclosed & Spaced" 455 and 520 A. The copper single-core table at
19/33 kV gives 490 and 555 A buried, 580 and 665 A in air.
Caution: in this guide the aluminium single-core 33 kV page prints product code "1CCUX33LD" (the
copper code), an apparent typo; the values sit about 22% below the copper table, as aluminium
should. Same source, same rating basis as F2. Read 2026-12-15.
Computed: 33 kV x 435 A x √3 = 24.9 MVA (aluminium, buried); copper 555 A = 31.7 MVA.

**F4. Ring main units (ABB).**
"A Ring Main Unit (RMU) is a totally sealed, gas-insulated compact switchgear unit." and "The rated
voltage and current ranges for RMUs typically reach up to 24 kV and 630 A respectively."
Source: ABB, Distribution Automation Handbook (prototype) 1MRS757959, Section 3,
https://library.e.abb.com/public/7dca4ffad2206d36c1257be30048d4be/DAHandbook_Section_3_Power_distribution_systems_757959_ENa.pdf
(undated). Read 2026-12-15.

**F5. Open rings, back-feeding and switching limits (UK DNO standard).**
"Circuits are normally operated radially (i.e. as open rings)." "circuits that interconnect between
different primary substations shall not be designed to operate in parallel". Circuits feeding more
than one substation "shall be capable of being back fed under first circuit outage conditions" and
restored "using no more than 6 HV switching (i.e. opening /closing) operations." "Circuits shall
include facilities for sectionalising the network at intervals not exceeding 2km". A normal open
point able to carry "25% or more of the maximum demand" of a primary "should be provided with
tele-control facilities."
Source: National Grid Electricity Distribution, ST: SD4A/6 "Design of National Grid Electricity
Distribution's 11kV and 6.6kV Networks", March 2023,
https://commercial.nationalgrid.co.uk/downloads-view-reciteme/628374. Read 2026-12-15.

**F6. N-1 restoration times (ENA EREC P2, as summarised in the same standard).**
"Under first circuit outage conditions, known as "N-1" conditions, the demand must be restored
within the following timescales": up to 1 MW, on completion of repair; "Group Demand up >1MW to
12MW: The Group Demand minus 1MW must be restored within 3 hours."; "Group Demand > 12MW up to
60MW: The Group Demand minus 12MW or 2/3rd of the group demand, whichever is lower, must be restored
within 15 minutes."
Source: as F5 (SD4A/6, March 2023). Read 2026-12-15. EREC P2 itself is paywalled; not read.

### Substations

**F7. Distribution transformer ratings in use (UK DNO).**
The voltage-change table under "Conventional Ground Mounted Transformers" lists "1500 kVA 3φ",
"1000 kVA 3φ", "800 kVA 3φ", "750 kVA 3φ", "500 kVA 3φ", "315 kVA 3φ", "300 kVA 3φ", "200 kVA 3φ".
Source: National Grid Electricity Distribution, POL: SD4/10 "Relating to 11kV and 6.6kV Network
Design", October 2023, https://commercial.nationalgrid.co.uk/downloads-view-reciteme/648887.
Read 2026-12-15. (IEC 60076's preferred-rating list is paywalled; not read.)

**F8. Largest ground-mounted unit and ring-tee connection (UK DNO).**
"Ground mounted substations shall normally be connected using a ring – tee arrangement." "The
maximum name plate rating for NGED ground mounted transformers is 1000kVA." Substations "rated at
800kVA or above shall be "ringed" into the HV network (e.g. using a RMU or equivalent)."
Source: as F5 (SD4A/6, March 2023). Read 2026-12-15.

**F9. Packaged secondary substation footprints (ABB concrete CSS).**
Table, "L W H ... All measurements in mm (above ground)": "CSS-CN.2 1 x 1000 kVA 3000 2360 2230";
"CSS-CC.2 1 x 1000 kVA 3000 2360 1780"; "CSS-CW.1 1 x 1250 kVA 3900 2500 2640"; "CSS-CW.4 2 x 1250 kVA
5400 3260 2640"; "CSS-CN.1 1 x 400 kVA 3000 1360 2030". "The concrete walls have a thickness of 80 mm."
Source: ABB, "PowerIT Compact Secondary Substations, CSS: Technical catalogue for concrete
substations", 1VNA000009Z0010,
https://library.e.abb.com/public/8bf73f9a78974a15b1cb1c75e855b4c9/CSS_Technical%20Catalogue_Concrete_English_1VNA000009Z0010.pdf
(undated). Read 2026-12-15.
Computed: 7.1 m2 for 1 MVA; 17.6 m2 for 2.5 MVA; about 7 m2 per MVA either way.

**F10. A packaged 33/11.5 kV primary substation and its site (UK).**
"the specification detailed herein describes the 12 MVA installation that was built for Take
Charge. The proposed solution is also able to be uprated to 20 MVA by changing the rating of the
transformer." "The nominal transformer rated power shall be 12 MVA, however, the Supplier shall also
provide options for 7.5 MVA, 15 MVA or 20 MVA." Schedule: "Overall Site Dimensions", "Length mm
17,000", "Width mm 13,000", "Height mm 5,500".
Source: National Grid Electricity Distribution, "Take Charge, Compact Connection Solution:
Specification", Rev. V1, 31 May 2023, https://commercial.nationalgrid.co.uk/downloads-view-reciteme/634074.
Read 2026-12-15. Computed: 221 m2, so 18 m2 per MVA at 12 MVA, 11 m2 per MVA at 20 MVA. This is a
single-transformer unit (no N-1 pair).

**F11. Primary transformer pair limits (UK DNO), search summary only.**
Search summary of Electricity North West ES217 "33kV connections up to 90MVA": load on one 33/11 kV
transformer capped at 29 MVA; "If the Network permits a second 33/11kV transformer then the
capacity may be increased to 58MVA."
https://www.enwl.co.uk/globalassets/get-connected/cic/icpsidnos/g81-policy/policy-library-documents/design-and-planning/es217---33kv-connections-up-to-90mva.pdf
Search summary only (the site answers automated readers with a bot challenge; not read).

**F12. Gas-insulated versus air-insulated footprint.**
"GIS substations are about 60% to 75% smaller in footprint compared to AIS substations."
Source: T&D World, Chiranjeevi Bala Kotharu and William A. Munn (Burns & McDonnell), 6 Sept 2024,
https://www.tdworld.com/substations/article/55138424/burns-mcdonnell-why-gas-insulated-switchgear-gis-substations-are-key-to-meeting-accelerating-us-power-demand.
Read 2026-12-15. An ABB brochure claiming "only 10 to 20 percent of a conventionally built AIS
substation footprint" (to 170 kV) was search summary only; the PDF returned Access Denied.

### Diversity

**F13. UK after-diversity maximum demand per home.**
"The ADMD of a property is the maximum demand that is assumed at the time at which peak demand
occurs on the substation or LV circuit." Table 2 "Estimated ADMD Values (kW) for Domestic
Properties", Gas Central Heating, 1 to 5 bedrooms: "0.9+A+E 1.3+A+E 1.7+A+E 2.0+A+E 2.3+A+E" (A =
direct heating, E = EV charge points).
Source: Western Power Distribution (now National Grid ED), ST: SD5A/5 "Design of Low Voltage
Domestic Connections", November 2020, https://commercial.nationalgrid.co.uk/downloads-view-reciteme/475213.
Read 2026-12-15. A later SD5A/6 (October 2022) amended the heat-pump ADMDs (search summary only).

**F14. One home's maximum demand versus its ADMD; small groups.**
"Properties with Gas Central Heating or other Non-Electric Heating: MD = 2 x ADMD + 8kW";
"Properties with Economy 10 Electric Heating or a Heat Pump: MD = ADMD (day) + 4kW". Summing ADMDs
"is likely to under estimate the load if applied to a low number of connections (less than 20)".
Source: as F13. Read 2026-12-15. Computed: 3-bedroom gas home, ADMD 1.7 kW, MD 11.4 kW (6.7 times).

**F15. How a DNO measures diversity on a feeder.**
"Diversity Factor = Feeder Maximum Demand / Total Transformer Capacity" and "Group Demand is the
estimated After Diversity Maximum Demand (ADMD) of a group of connections."
Source: as F5 (SD4A/6, March 2023). Read 2026-12-15.

**F16. US NEC multifamily optional method: partial, and a negative finding.**
Worked example (12 units): "Total Calculated Load = 460,800VA x 0.41 [Table 220.84]." The article
also says "Use the demand factors of Table 220.84, based on the number of dwelling units."
Source: EC&M, Mike Holt, "Multifamily Dwelling Unit Service and Feeder Calculations", 1 Dec 2009,
https://www.ecmweb.com/code-basics/multifamily-dwelling-unit-service-and-feeder-calculations.
Read 2026-12-15 (secondary source quoting the NEC).
Negative: the NFPA 70 text (Table 220.84, the single-dwelling method of 220.82) was not readable
without an account; forum and magazine snippets citing "23%" for 62 or more units were search
summary only.

### Battery storage

**F17. Containerised grid battery (Tesla Megapack 2 XL).**
"4-Hour 979 kW 3916 kWh"; "2-Hour 1927 kW 3854 kWh"; "Width: 8800 mm (346 ½ in) Depth: 1650 mm (65
in) Height: 2785 mm (110 in)"; "Maximum Weight 38,100 kg (84,000 lb)"; "Round-Trip Efficiency 2-Hour:
92.0% 4-Hour: 93.7%"; "Nominal AC Voltage 480 V AC 3-phase"; "NRTL listed to UL 1973, UL 9540, UL
9540A".
Source: Tesla, "Megapack 2 XL Datasheet", Rev. 1.5.1, February 10, 2023, filed with the Connecticut
Siting Council (petition 1607),
https://portal.ct.gov/-/media/csc/3_petitions-medialibrary/petitions_medialibrary/mediapetitionnos1601-1700/pe1607/petitionersubmissions/supplement-attachment-a---megapack_2_xl_datasheet.pdf.
Read 2026-12-15 (tesla.com refuses automated readers). Computed: 14.5 m2 enclosure, 3.7 m2 per MWh,
9.7 kg per kWh; with a 0.914 m gap along one long side, about 22.6 m2 per unit, 5.8 m2 per MWh.

**F18. Spacing between ESS units (NFPA 855).**
"15.3.1 ESS Spacing. Individual ESS units shall be separated from each other by a minimum of 3 ft
(914 mm) unless smaller separation distances are documented to be adequate based on fire and
explosion testing complying with 9.1.515.13." Testing "shall be conducted on a representative ESS in
accordance with UL 9540A or equivalent test standards."
Source: NFPA, Tentative Interim Amendment TIA 23-1 to NFPA 855 (2023 edition), issued 25 August
2023, effective 14 September 2023, https://docinfofiles.nfpa.org/files/AboutTheCodes/855/TIA_855_23_1.pdf.
Read 2026-12-15. (The PDF prints the cross-reference as "9.1.515.13", a strikethrough rendered as
text; 15.13 is the new section.) The full standard was not read.

### DC distribution

**F19. ISS primary and secondary buses (NASA).**
"The full U.S.-built system consists of a 160-Volt dc primary network, and a more tightly regulated
120-Volt dc secondary network." The primary is "regulated anywhere between 173 and 115 Volts" and
"generally set at approximately 160 Volts, which is near the highest practical limit before plasma
arcing becomes a concern." "Each of the DDCUs can deliver up to 6.25 kW of power." The US arrays
"will deliver a total of 76 kW of continuous power"; the Russian segment "at least 29 kW, giving the
Station a total projected capability of 105 kW." Russian side: "a 28-Volt and 120-Volt
Russian-built portion".
Source: NASA/TM-2000-210209, Gietl, Gholdston, Manners and Delventhal, "The Electric Power System
of the International Space Station", June 2000,
https://ntrs.nasa.gov/api/citations/20000063506/downloads/20000063506.pdf. Read 2026-12-15.
A secondary voltage of 124 to 124.5 V appears in other summaries (search summary only).

**F20. 400 V DC interface for telecom and data-centre equipment (ETSI).**
"The voltage at interface A3 defined in the present document is DC voltage between 260 V and 400
V." Normal service range: "minimum voltage: 260 VDC; maximum voltage: 400 VDC." "For example, 336 V
is a nominal voltage defined with 168 lead-acid battery cells multiplied by the nominal cell voltage
2 V."
Source: ETSI EN 300 132-3-1 V2.1.1 (2012-02), ETSI,
https://www.etsi.org/deliver/etsi_EN/300100_300199/3001320301/02.01.01_60/en_3001320301v020101p.pdf.
Read 2026-12-15. A later EN 300 132-3 (V2.3.1, 2023) exists (search summary only; not read).

**F21. 380 V DC in data centres (EMerge Alliance).**
"Presented dc architectures are generally referred to in this paper as 380 Vdc distribution
architectures or topologies, representing the normal operating voltage of the described
distribution systems with lead acid batteries. 400 Vdc is the upper limit of the allowable voltage
in normal operation". Equipment supplies "meet the input voltage range of 260-400 Vdc as specified by
ETSI EN300-132- 3-1, ITU-T L1200 and the EMerge Alliance Data/Telecom Center Standard Version 1.0".
Source: EMerge Alliance white paper "380 Vdc Architectures for the Modern Data Center", 2013, hosted
by LBNL's Center of Expertise,
https://datacenters.lbl.gov/sites/default/files/380VdcArchitecturesfortheModernDataCenter.pdf.
Read 2026-12-15. The EMerge standard itself was not read.

### Data networks

**F22. XGS-PON (ITU-T G.9807.1, 02/2023).**
"XGS-PON: A passive optical network (PON) system that operates at a nominal line rate of 10 Gbit/s
downstream and upstream." (line rate "9.95328 Gbit/s" each way). "1:64 split (subject to the overall
loss budget) shall be the minimum requirement for XGS-PON"; "the XGS-PON TDMA control function should
support a 256-way (or possibly more) logical split." "XGS-PON must support the maximum fibre distance
of at least 20 km." The TC layer must support "the maximum fibre distance of 60 km" and "the maximum
differential fibre distance of up to 40 km."
Source: ITU-T Recommendation G.9807.1 (02/2023), ITU, https://www.itu.int/rec/T-REC-G.9807.1-202302-I
(PDF via the ITU download link). Read 2026-12-15. Amendment 1 (05/2025) not read.
Computed: 9.95 Gbit/s / 64 = 156 Mbit/s per home with all pulling at once; / 32 = 311.

**F23. GPON (ITU-T G.984.1, 03/2008).**
"The most important bit rate is 1.2 Gbit/s up, 2.4 Gbit/s down". "Split ratios of up to 1:64 are
realistic for the physical layer, given current technology. However, anticipating the continued
evolution of optical modules, the TC layer must consider split ratios up to 1:128." "In GPON, the
maximum logical reach is defined as 60 km." "two options are defined for the physical reach: 10 km
and 20 km."
Source: ITU-T Recommendation G.984.1 (03/2008), ITU, https://www.itu.int/rec/T-REC-G.984.1-200803-I.
Read 2026-12-15.

**F24. OLT port density (a current line card).**
"16-port GPON /XGS PON/Combo line card"; "On-board 2 x 100G uplink ports"; "It provides up to 256 OLT
ports in one MXK-F1421/V16 chassis." "With 128 splits per PON, one MXK-F1421/V16 chassis fully
equipped with V-LC-COMBO-16 line card can support up to 32K ONTs concurrently." "Power Requirements
89W (Without SFP)".
Source: Zhone Technologies (formerly DZS), V-LC-COMBO-16 datasheet, © 2025,
https://zhone.com/wp-content/uploads/V-LC-COMBO-16_datasheet.pdf. Read 2026-12-15.

**F25. Leaf/spine switch (Arista 7060X6).**
"64 ports of 800G in 2RU"; "Up to 51.2 terabits per second"; "Up to 21.2 billion packets per
second"; "Latency from 700ns"; "Under 16W typical per 800G port". Typical/max power draw "640W/2218W"
(64-port models), "348W/1136W" (32-port, 25.6 Tbps, 1RU). Power supply input options include
"240-380 VDC".
Source: Arista Networks, 7060X6 Series datasheet, Oct 9, 2026 (04-0053-11),
https://www.arista.com/assets/data/pdf/Datasheets/7060X6-Datasheet.pdf. Read 2026-12-15.

**F26. Data-centre PUE and rack density (Uptime Institute, 2026).**
"The 2026 industry average PUE is 1.52". "the average annual PUE of respondents' largest data
centers ... was 1.45"; "almost one in four respondents (23%) work in a data center averaging below
1.3 PUE." "For the first time, the average of modal (most typical) rack densities surpassed 11 kW in
our sample". "Without these high-density facilities, the average modal density sits at 7.8 kW, up
from 7.5 kW in 2025."
Source: Uptime Institute, "Uptime Institute Global Data Center Survey 2026", Keynote Report 209,
July 2026,
https://datacenter.uptimeinstitute.com/rs/711-RIA-145/images/UptimeInstitute.GlobalDataCenterSurvey.2026.pdf.
Read 2026-12-15.

**F27. UPS efficiency and power per floor area (US DOE); floor area per rack (negative).**
"Among double conversion systems (the most commonly used data center system), UPS efficiency has
improved from 85% to 90% in the 1990s, to 95% or higher in 2023." Example: "a 15,000-square-foot data
center with IT equipment operating at 100 Watts/square foot requires 13,140 megawatt-hours".
Source: US DOE (FEMP), "Best Practices Guide for Energy-Efficient Data Center Design", revised July
2024, https://www.energy.gov/sites/default/files/2024-07/best-practice-guide-data-center-design.pdf.
Read 2026-12-15. (100 W/ft2 is about 1.08 kW/m2, computed.)
Negative: no primary source for floor area per rack was read. An archived ENERGY STAR FAQ assumes
"28 ft2" per rack including aisles and a share of cooling and power rooms (search summary only; the
archive host refuses this reader). NVIDIA's DGX SuperPOD guide recommends "32” x 48” (800 mm x 1,200
mm) racks" but gives no aisle widths (docs.nvidia.com, updated Nov 19, 2025, read 2026-12-15).

**F28. US fixed broadband benchmark (FCC, 2026).**
"We maintain 100/20 Mbps as our benchmark in defining advanced telecommunications capability for
fixed broadband." "we adopt our proposal from the Notice to abolish without replacement the
long-term goal of 1,000/500 Mbps established in the 2024 Report."
Source: FCC 26-55, "2026 Section 706 Report", GN Docket No. 25-223, adopted August 13, 2026,
released August 14, 2026, https://docs.fcc.gov/public/attachments/FCC-26-55A1.pdf. Read 2026-12-15.

### Lighting

**F29. LED luminaire efficacy (US DOE).**
Table 2.5 (2020 status): "Luminaire Efficacy (lm/W) 158 133 133" for troffer, outdoor area light and
A-lamp, 2050 goal "214"; "Top performance mid-power PC-LED packages can reach 210 lm/W at CCTs
between 3000-4000 K." The DOE adds "typical products do not meet these high end performance values."
Market: "The 90th percentile initial efficacy of currently listed Troffer products has increased
from 72 lm/W to 131 lm/W."
Source: US DOE, "2022 Solid-State Lighting R&D Opportunities", February 2022,
https://www.energy.gov/sites/default/files/2022-02/2022-ssl-rd-opportunities.pdf. Read 2026-12-15.
Negative: the DesignLights Consortium's SSL V5.1 minimum efficacy table was not read.

**F30. Melanopic DER of typical white LEDs (CIE S 026 basis).**
Table "Colour Code CCT [K] amel,v MDER R": "827 (Ra 80) 2700 0.37 0.41 0.45"; "830 (Ra 80) 3000 0.41
0.45 0.50"; "840 (Ra 80) 4000 0.57 0.63 0.69"; "865 (Ra 80) 6500 0.79 0.87 0.96"; Ra 90 at 2700,
3000, 4000, 6500 K: MDER 0.45, 0.49, 0.66, 0.94. "The uncertainty of the factors is approx. ± 0.04."
"MEDI = MDER ∙ Ev". Based on "CIE S 026/E:2018".
Source: TRILUX, "Human Centric Lighting: assessment variables" product information,
https://www.trilux.com/fileadmin/Downloads/Brochures/HCL/23_26-TwoPager_HCL_EN_230321.pdf (no date
printed; file name suggests 2023-03-21). Read 2026-12-15. A manufacturer's figures for its own LED
spectra; another maker (Fagerhult) quotes 1.18 at 6500 K for one diode (search summary only).

**F31. 250 lux melanopic EDI, and what it costs with real LEDs.**
"Throughout the daytime, the recommended minimum melanopic EDI is 250 lux at the eye measured in the
vertical plane at approximately 1.2 m height". Where standards set 300 to 400 lux horizontal,
"achieving an average melanopic EDI of 250 lux in the vertical plane required an approximately 50%
increase in horizontal illuminance and energy output when using an ‘off-the shelf’ tuneable white LED
(6,500 K; melanopic DER = 0.83)."
Source: Brown et al., "Recommendations for daytime, evening, and nighttime indoor light exposure to
best support physiology, sleep, and wakefulness in healthy adults", PLOS Biology, 17 Mar 2022,
doi 10.1371/journal.pbio.3001571, https://pmc.ncbi.nlm.nih.gov/articles/PMC8929548/. Read 2026-12-15.

**F32. Daylight for scale (luminous efficacy of sunlight).**
"Equation (5) indicates a luminous efficacy for total solar radiation of 110 lumens/watt." "The
luminous efficacy of extraterrestrial solar radiation is approximately 94 lumens/watt."
Source: S. Treado and T. Kusuda, "Solar Radiation and Illumination", NBS Technical Note 1148,
National Bureau of Standards (now NIST), November 1981,
https://nvlpubs.nist.gov/nistpubs/Legacy/TN/nbstechnicalnote1148.pdf. Read 2026-12-15.
Computed: at an assumed 1,000 W/m2, about 110,000 lux; at the solar constant (1,361 W/m2,
assumed) x 94 lm/W, about 128,000 lux above the atmosphere.

### Turfgrass and pasture light

**F33. Warm-season turfgrass minimum DLI (University of Florida IFAS).**
"DLI requirement (mol m-2 d-1)*", mowing height "High Low": "Jones Dwarf bermudagrass 39.8 47.3";
"TifEagle bermudagrass 33.7 38.5"; "Champion bermudagrass 30.6 31.9"; "Tifway bermudagrass 23.3
32.6"; "Celebration bermudagrass 18.5 26.4"; "SeaDwarf seashore paspalum 15.6 27.0"; "*Reduced to 93%
observed DLI". Lawn heights, "Summer Winter Spring": "Tifway hybrid bermudagrass 21.0 10.6 17.9";
"Celebration common bermudagrass 19.6 8.8 14.9"; "Floratam St. Augustinegrass 11.8 8.5 11.6"; "JaMur
zoysiagrass (japonica) 10.3 6.8 10.5".
Source: J. Bryan Unruh, UF/IFAS Extension, "Daily Light Requirements" (bermudagrass and lawn grass
decks), FTGA 2015,
https://wfrec.ifas.ufl.edu/media/wfrecifasufledu/docs/pdf/turfgrass/Daily_Light_Requirements_Bermudagrass_FTGA_2015_Unruh.pdf
and https://wfrec.ifas.ufl.edu/media/wfrecifasufledu/docs/pdf/turfgrass/Daily_Light_Requirements_Lawn_Grasses_FTGA_2015_Unruh.pdf.
Read 2026-12-15. (The Clemson figure of 32.6 for TifEagle greens, Bunnell 2005, was search summary
only.)

**F34. Cool-season turfgrass DLI, and a negative finding.**
"a minimum DLI requirement was estimated to be 30 mol m-2 d-1." (creeping bentgrass putting greens).
Source: Travis Russell, MS thesis, University of Arkansas, May 2018, "Determining the Light
Requirements of Various Turfgrass Systems ...", https://scholarworks.uark.edu/etd/2778. Read 2026-12-15.
Michigan State (Kentucky bluegrass and fine fescues at 10, 8 and 4 mol m-2 d-1): "none of these
turfgrasses could fully acclimate to the low light of 4-mol m-2 d-1." Source: T. Valentino and N. S.
Lang, ASA-CSSA-SSSA annual meeting abstract, 2007,
https://scisoc.confex.com/scisoc/2007am/techprogram/P34562.HTM. Read 2026-12-15.
Negative: no study giving a minimum DLI for tall fescue or Kentucky bluegrass was found.

**F35. Pasture forages under shade.**
"The ambient photosynthetic active radiation (PAR) in an open field during the growing season
ranged from 36 to 44 mol m-2 day-1 from June to September". Forages grown at "non-shade (100% of full
sunlight), moderate shade (45%), and dense shade (20%) without competition for water and nutrients.
Annual forage yield (g pot-1) was equal to or higher under moderate shade for all 43 forages and
under dense shade for 31 forages".
Source: Pang, Van Sambeek, Navarrete-Tindall, Lin, Jose and Garrett, "Responses of legumes and
grasses to non-, moderate, and dense shade in Missouri, USA. I.", Agroforestry Systems 93:11-24
(online 25 Jan 2017), USDA Forest Service copy at
https://www.fs.usda.gov/nrs/pubs/jrnl/2017/nrs_2017_pang_002.pdf. Read 2026-12-15. Pots, not a grazed
sward. Computed: moderate shade about 16 to 20 mol/m2/day; dense about 7 to 9.
Also: "all cool- season forages are light-saturated at less than full sun." Source: Fike, Downing
and Munsell, Virginia Cooperative Extension CSES-146P, first published March 2021, reviewed October
2026, https://pubs.ext.vt.edu/CSES/CSES-146/CSES-146.html. Read 2026-12-15.

### Stirling converters

**F36. NASA Advanced Stirling Convertor (ASC, for the ASRG).**
"The ASC-1 established 38% efficiency (88 WAC power output, 850°C Thot and 90°C Tcold)." "The ASRG
generator design ... incorporates a pair of ASC convertors each of which is integrated to a General
Purpose Heat Source (GPHS)." "The high heat-to-electric conversion efficiency of the ASC reduced the
ASRG fuel requirements by a factor of 4 compared to thermoelectric systems".
Source: Wong, Wilson, Collins and Wilson, "Advanced Stirling Convertor (ASC) Technology Maturation",
NASA Glenn and Sunpower, 2015, https://ntrs.nasa.gov/api/citations/20150021860/downloads/20150021860.pdf.
Read 2026-12-15. The flight-variant prediction of "34 percent" at about 650 °C was search summary
only; no whole-ASRG efficiency was read. Computed: 38% is about 56% of Carnot between 850 and 90 °C.

**F37. KRUSTY / Kilopower reactor test (2018).**
"5.0 kW(thermal), with a fuel temperature up to 880°C. Each 80-W(electric)–rated Stirling converter
produced ~90 W(electric) at a component efficiency of ~35% and an overall system efficiency of
~25%." Converters were "rated at 80 W(electric) for Thot = 650°C and Tcold = 100°C"; with the chiller
holding Tcold near 60 °C, output was "~85 W(electric) at Thot = ~640°C", thermal input "~265 W, which
indicates the converters were operating at ~33% efficiency at this state point."
Source: Poston, Gibson, Sanchez and McClure, "Results of the KRUSTY Nuclear System Test", Nuclear
Technology 206:sup1, S89-S117, published online 4 Jun 2020, open access via NASA NTRS,
https://ntrs.nasa.gov/api/citations/20205009351/downloads/09-Results%20of%20the%20KRUSTY%20Nuclear%20System%20Testv2.pdf.
Read 2026-12-15. Computed: 33% is about 52% of Carnot between 640 and 60 °C.

## Sites that refused or blocked automated reading (not used)

tesla.com (403), electrical-installation.org (Access Denied), enwl.co.uk (bot challenge),
elandcables.com (robots.txt disallows ClaudeBot), webarchive.library.unt.edu (robots.txt disallows
ClaudeBot), usga.org and ecmag.com (403), ukpowernetworks.co.uk and spenergynetworks.co.uk (Access
Denied to the robots check).
