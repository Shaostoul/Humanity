# The chemistry, wound-care and garden-measure words, checked line by line

**Researched 2026-12-22.** The question: are the short descriptions of chemicals, metals, gases,
poisons and wound care that HumanityOS shows (in its chemistry, medical, garden and tower data) true,
and do they warn a person who might act on them in real life?

The list came from the people translating the app into Chinese, who wrote down what read wrong to them:
doubts from their own knowledge, not facts. This is the second half of that list. The food, plant and
first-aid half is [`2026-12-22-food-and-first-aid-wording.md`](2026-12-22-food-and-first-aid-wording.md),
written the same day.

**This is not medical or safety advice, and nobody who wrote it is a doctor or a chemist.** It records
what official sources said on the day they were read.

**How the pages were read.** Every page below was read on 2026-12-22, after its site's robots.txt. The
page itself was read, not a search result, unless the entry says so. CDC and NIOSH pages refuse `curl`
and were read through a fetching tool whose model quotes the page, so spot-check their wording in a
browser. Each source is quoted briefly, with its own date where the page gives one. No second reader
has checked these lines yet.

**Reused, not researched again:** the finding above, for comfrey (number 20), oral rehydration salts,
stitches, infected wounds, activated charcoal, potassium iodide, potassium permanganate and hydrogen
sulfide.

## Short answer

- **Most of the doubts were right.** Thirty-six lines changed in the data files for them, and one
  more in the item list that repeated a garden line.
- **The ones that could hurt somebody:** slaked lime was called a mild base (it burns skin and eyes);
  TNT was called safe to handle; trichloroethylene was called a probable cause of cancer (it is a known
  one); radiation was called lethal above 6 gray (half of people die at 2.5 to 5); beryllium copper had
  no word about its dust; phosphine's fire risk was put the wrong way round; and the game told players
  to put antiseptic on the wound itself, which NI Direct and MedlinePlus say not to do.
- **The rest were wrong facts**, such as nylon as the first synthetic polymer and curium glowing red.
- **Eight doubts needed nothing here**, because the finding above had already corrected those lines.

## Findings

"Said" is the line before, "Now" the line since. The CSV files are split on commas, so their lines use
semicolons where a comma would go.

### A. The ones that could hurt somebody

**1. Slaked lime** (`compounds.csv`, `calcium_hydroxide`). Right: it is not mild. NIOSH Pocket Guide,
"Calcium hydroxide", https://www.cdc.gov/niosh/npg/npgd0092.html (last reviewed October 30, 2019), lists
"eye, skin burns; skin vesiculation" (blisters), and for first aid, eyes: "Irrigate immediately". The
row's own pH is 12.4.

- Said: "Mild base used in mortar and water treatment"
- Now: "Strong base used in mortar and water treatment; it burns skin and eyes so wear gloves and
  goggles and rinse a splash at once with plenty of water"

**2. Trichloroethylene** (`compounds.csv`, `trichloroethylene`). Right: it is a known cause of cancer.
National Cancer Institute, "Trichloroethylene (TCE)",
https://www.cancer.gov/about-cancer/causes-prevention/risk/substances/trichloroethylene (updated
December 9, 2024): "Prolonged or repeated exposure of trichloroethylene causes kidney cancer". The World
Health Organization's cancer agency, IARC, agrees; its Monograph 106 (2014) is quoted in
https://pmc.ncbi.nlm.nih.gov/articles/PMC3867557/: "TCE is carcinogenic to humans (Group 1)". The same
NCI page says dry cleaners use it as a spot remover, not as the main cleaning fluid.

- Said: "Industrial degreaser; dry cleaning solvent; probable carcinogen"
- Now: "Industrial degreaser; spot remover in dry cleaning; known to cause kidney cancer in people"

`docs/user/skills/water_chemistry.md` repeated "probable carcinogen" and was corrected too.

**3. TNT** (`compounds.csv`, `tnt`). Right: "safe to handle" is wrong, though "stable" has a true core.
EPA technical fact sheet, "2,4,6-Trinitrotoluene (TNT)" (May 2012),
https://19january2021snapshot.epa.gov/sites/static/files/documents/technical_fact_sheet_tnt.pdf, credits
its wide use to "its insensitivity to shock and friction", and also says it "Primarily damages the liver
and blood systems if inhaled or ingested." NIOSH, https://www.cdc.gov/niosh/npg/npgd0641.html (October
30, 2019), gives the ways in as "inhalation, skin absorption, ingestion, skin and/or eye contact". The
CDC's toxic substances agency adds that it gets in more slowly through the skin than by mouth
(https://wwwn.cdc.gov/TSP/PHS/PHS.aspx?phsid=675&toxid=125, reviewed March 18, 2014).

- Said: "Standard military explosive; stable and safe to handle; reference for blast yield"
- Now: "Standard military explosive; hard to set off by a knock but never handle it: it can still
  explode and it is poisonous through the skin and harms the liver and blood; reference for blast yield"

**4. Radiation sickness** (`toxins.csv`, `radiation_acute`, description and symptoms). Right: "lethal
above 6 Gray" makes 5 gray sound survivable. CDC, "Acute Radiation Syndrome: Information for Clinicians",
https://www.cdc.gov/radiation-emergencies/hcp/clinical-guidance/ars.html (April 23, 2024): "The LD50/60
is about 2.5 to 5 Gy (250 to 500 rads)." LD50/60 is the dose that kills half of people within 60 days.
Also: "Death may occur in some individuals at 1.2 Gy (120 rads)." It puts the dose that kills everyone at
about 10 gray. The page does not say whether its figures are with or without hospital care.

- Said: "...lethal above 6 Gray whole body", and in the symptoms "death (>6 Gy lethal)"
- Now: "...about half of people die within 60 days after 2.5 to 5 Gray to the whole body; some can die
  after 1.2 Gray", and in the symptoms "death (possible from about 1.2 Gy)"

**5. Beryllium copper** (`alloys.csv`, `beryllium_copper`). Right: there was no warning. OSHA,
"Beryllium", https://www.osha.gov/beryllium/health-effects (no date): "occupational exposure to beryllium
causes lung cancer in humans". It names dust and fume as the danger and chronic beryllium disease as the
other illness. Its questions page, https://www.osha.gov/beryllium/faqs, says that handling solid pieces
with no visible dust does not count as skin contact under its rule, so a finished tool is not the danger;
cutting it is.

- Said: "Non-sparking tools; springs; highest strength copper alloy"
- Now: the same, then "never grind or file or weld it: breathing its dust or fume can cause lung disease
  and lung cancer"

`docs/user/making/metals_and_alloys.md` said this row carried no warning, and now says it does.

**6. Phosphine** (`gases.csv`, `phosphine`). Right: "pyrophoric at low concentrations" is the wrong way
round. NIOSH, https://www.cdc.gov/niosh/npg/npgd0505.html (October 30, 2019): "May ignite SPONTANEOUSLY
on contact with air.", with a lower explosive limit of 1.79 percent, so more gas means more danger. The
International Chemical Safety Card 0694, https://www.inchem.org/documents/icsc/icsc/eics0694.htm (April
2013): "The technical product often ignites spontaneously at room temperature". It is deadly far below
that: NIOSH's immediate danger level is 50 parts per million.

- Said: "Extremely toxic fumigant; pyrophoric at low concentrations; semiconductor dopant"
- Now: "Extremely toxic fumigant; can catch fire by itself in air and can explode once it is about 1.8
  percent of the air; semiconductor dopant"

**7. Antiseptic** (`treatments.ron`, `antiseptic_0`, two lines). Right, and further than the doubt went:
the line promised too much, and it also put antiseptic on the wound. NI Direct (the Northern Ireland
government's site; the page is adapted from the NHS), "Cuts and grazes",
https://www.nidirect.gov.uk/conditions/cuts-and-grazes (no date): "avoid using antiseptic as it may
damage the skin and slow healing". MedlinePlus, on open surgical wounds,
https://medlineplus.gov/ency/patientinstructions/000040.htm (reviewed 1/1/2026), bars alcohol, peroxide,
iodine and antibacterial soap: "These can damage the wound tissue and slow healing." NHS, https://www.nhs.uk/conditions/cuts-and-grazes/ (2 April 2026):
"Clean the wound by rinsing it with bottled or tap water". Ireland's HSE,
https://www2.hse.ie/conditions/wounds/clean/ (15 July 2026), says 5 to 10 minutes under running tap
water. The guide `docs/user/skills/bleeding_and_wounds.md` already said the same, with one exception from
the CDC: a bite that could carry rabies.

- Said: "You clean your wounds with antiseptic.", and "Antiseptic cleans a wound so that it does not go
  bad..."
- Now: "You rinse your wounds with clean water, wipe the skin around them with antiseptic and cover
  them.", and "Antiseptic cleans the skin around a wound, which makes the wound less likely to go bad,
  ... In life, rinse the wound itself under clean running water and keep antiseptic out of it: it can
  harm the skin and slow healing (NI Direct, MedlinePlus)."

**8. Bleeding** (`wounds.ron`, `bleeding`). Right: "stops it now, and in life so does pressing" reads as
if a press works at once. NHS, the page above: "Press firmly either side of it", for something stuck in
the cut, and 999 if "you have a cut and cannot stop the bleeding" or the blood spurts. MedlinePlus,
https://medlineplus.gov/ency/article/000043.htm (reviewed 10/14/2025), puts a time on it: "cannot be
stopped (for example, after 10 minutes of pressure)".

- Said: "A Bandage or a Medkit stops it now, and in life so does pressing firmly on it; if it spurts or
  will not stop, call an ambulance (NHS). You do not heal while it bleeds."
- Now: "In the game a Bandage or a Medkit stops it at once. In life, press firmly on it with a clean
  cloth and keep pressing; if something is stuck in it, leave it in and press either side of it. Call an
  ambulance if it spurts, or if 10 minutes of pressing has not stopped it (NHS, MedlinePlus). You do not
  heal while it bleeds."

**9. Defibrillator** (`treatments.ron`, `defibrillator_0`). Right enough to change: the person needs to
know the signs, and the machine decides about the shock. British Heart Foundation, "Cardiac arrest",
https://www.bhf.org.uk/informationsupport/conditions/cardiac-arrest (9 June 2026): "when your heart
suddenly stops pumping blood around your body". Its page on defibrillators says the machine asks for a
shock only when one is needed.

- Said: "A defibrillator is for someone whose heart has stopped. Yours has not, so it would do nothing,
  and you keep it."
- Now: "A defibrillator is for cardiac arrest: the heart has stopped pumping blood, and the person has
  collapsed and is not breathing normally. Yours is beating, so it would do nothing, and you keep it."

**10. Acute lead poisoning** (`toxins.csv`, `lead_acute`, name and description). Right: the row was named
acute and described the slow kind, which the row `lead_poison` already covers. MedlinePlus, "Lead
poisoning", https://medlineplus.gov/ency/article/002473.htm (reviewed 1/8/2025): "A single high dose of
lead can cause severe emergency symptoms." Belly pain and cramps are "usually the first sign of a high,
toxic dose of lead". It says to call 911 at once for severe signs such as seizures.

- Said: "No safe blood lead level in children; lowers IQ; cumulative bone storage"
- Now: "A large dose at once: belly pain and cramps usually come first and later vomiting and weakness
  and seizures or coma; call an ambulance; most lead poisoning is slow instead; no blood lead level is
  known to be safe for children". The name is "Acute Lead Poisoning" (was "Lead Acute Poisoning").

**11. Brown recluse** (`toxins.csv`, `brown_recluse_venom`, name and description). Right: loxoscelism is
the illness, not the venom. NIOSH, "Venomous Spiders at Work",
https://www.cdc.gov/niosh/outdoor-workers/about/venomous-spiders.html (dated September 28, 2026): "This
skin lesion will require professional medical attention."

- Said: "Loxoscelism"; "Dermonecrotic venom; skin lesion can grow for weeks; rarely fatal"
- Now: "Brown Recluse Venom"; "Venom that kills skin; the illness it causes is called loxoscelism; the
  sore can grow for weeks and needs a doctor; rarely fatal"

**12. Comfrey in the tower** (`aeroponic_configs.ron`). Right: it left out breastfeeding. The European
Medicines Agency monograph of 31 January 2024 (number 20 of the finding above) covers both.

- Said: "...10 days at most, not in pregnancy."
- Now: "...10 days at most, not while pregnant or breastfeeding."

### B. Wrong or unclear facts

**13. Silica** (`compounds.csv`, `silica`). Right, with a disagreement. USGS Open-File Report 01-128,
glossary, https://pubs.usgs.gov/of/2001/of01-128/Glossary.htm (2001): "Feldspars are the most widespread
of any mineral group and constitute 60%" of the crust. A later USGS report (Open-File Report 2019-1035)
calls quartz the most abundant single mineral; that is from a search excerpt, because the report itself
could not be opened. Feldspar is a group of minerals and quartz is one, so both can be true. The new words
hold either way.

- Said: "...most abundant mineral in earths crust"
- Now: "...quartz is its common form and one of the most common minerals in the earths crust along with
  the feldspars"

**14. Octane** (`compounds.csv`, `octane`). Right. US Energy Information Administration, "Octane in
depth", https://www.eia.gov/energyexplained/gasoline/octane-in-depth.php (no date): "This iso-octane has
been assigned the reference value of 100 for testing purposes." Normal heptane is the 0. The row's boiling
point is that of straight-chain octane, which is a different molecule.

- Said: "Gasoline reference compound; defines octane rating scale"
- Now: "Part of gasoline; the octane rating is set by a branched form called isooctane which counts as
  100 while heptane counts as 0"

**15. Nylon** (`compounds.csv`, `nylon_66`). Right. Science History Institute, "History and Future of
Plastics",
https://www.sciencehistory.org/education/classroom-activities/role-playing-games/case-of-plastics/history-and-future-of-plastics/
(no date): "In 1907 Leo Baekeland invented Bakelite, the first fully synthetic plastic". What nylon was
first at is fiber: the same institute, https://www.sciencehistory.org/stories/magazine/nylon-a-revolution-in-textiles/
(October 3, 2008), calls it the "first commercially viable synthetic fiber".

- Said: "Strong synthetic fiber; gears and bearings; first commercial synthetic polymer"
- Now: "Strong synthetic fiber; gears and bearings; the first fully synthetic fiber to sell widely"

**16. Tungsten hexafluoride** (`compounds.csv` and `gases.csv`). Right: it is not a gas at the 0 C of
STP. NIST, gas properties database,
https://www.nist.gov/pml/sensor-science/fluid-metrology/database-thermophysical-properties-gases-used-semiconductor-20:
"N.B.P [2] 290.25 K", its boiling point, which is 17.1 C. "Densest known" was dropped too: no source read
here ranks the gases. NOAA CAMEO Chemicals, https://cameochemicals.noaa.gov/chemical/1672: "Decomposes in
water giving hydrofluoric acid, another corrosive material."

- Said: "Densest known gas; used in semiconductor manufacturing; highly toxic", and "Densest known gas at
  STP; chemical vapor deposition of tungsten in chip fabrication"
- Now: "One of the heaviest gases known; turns liquid below about 17 C (63 F); used in semiconductor
  manufacturing; highly toxic and makes hydrofluoric acid with water", and the same idea for the gas row,
  ending "lays down tungsten in chip making"

**17. Carbon steel** (`alloys.csv`, `carbon_steel`). Right: 0.5 to 1.5 percent carbon is tool and spring
steel. A US Navy training text, https://navyaviation.tpub.com/14018/css/Chromium-Nickel-Or-Stainless-Steels-41.htm
(no date): "ranging from 0.50 to 1.05 percent are classed as high-carbon steel". TWI, the welding
institute, says more carbon raises the risk of weld cracks
(https://www.twi-global.com/technical-knowledge/job-knowledge/weldability-of-materials-carbon-manganese-and-low-alloy-steels-019).
The row `mild_steel` is the building steel.

- Said: "General-purpose structural steel with 0.5-1.5% carbon"
- Now: "High-carbon steel with 0.5-1.5% carbon; hard and wear resistant; springs and blades and tools;
  cracks easily when welded; buildings use low-carbon steel instead"

**18. Stainless 304 and 316** (`alloys.csv`, two rows). Right: 316 resists salt water better, it is not
immune. Australian Stainless Steel Development Association, its page on boats,
https://www.assda.asn.au/component/content/article?id=170 (no date), expects crevice corrosion in 316 in
seawater above 10 to 15 C, "making it unsuitable for immersed applications where crevices exist". NASA
Kennedy Space Center, https://public.ksc.nasa.gov/corrosion/forms-of-corrosion/, says the molybdenum is
there "to reduce pitting", not to end it.

- Said (304): "...pits in salt water where 316 does not". Said (316): "Marine-grade stainless; molybdenum
  adds pitting resistance"
- Now (304): "...pits in salt water; 316 resists that better". Now (316): the same, then "but in seawater
  it can still rust in tight gaps such as under bolts"

**19. Tin bronze, C510** (`alloys.csv`, `tin_bronze`). Right. The Copper Development Association,
https://alloys.copper.org/alloy/C51000 (no date), names it "C51000 Phosphor Bronze, 5% A" and lists sleeve
bushings, springs and electrical connectors. Bell metal has far more tin: University of Cambridge,
https://www.phase-trans.msm.cam.ac.uk/2005/bell/bell.html (2005): "about 22-24 wt% of tin is often known
as bell metal".

- Said: "Load-bearing bushings and gears; good fatigue resistance; traditional bell metal"
- Now: "Also called phosphor bronze; bushings and springs and electrical connectors; good fatigue
  resistance; bell metal is a different bronze with about 22% tin"

**20. Soman** (`toxins.csv`, `soman`). Right that "ages" is unclear: the poison does not go stale, the
enzyme it holds changes so that antidotes stop working.
A review of nerve agent antidotes, https://pmc.ncbi.nlm.nih.gov/articles/PMC7968514/ (December 31, 2020),
says the half-time "can range from around 2 min with soman".

- Said: "Nerve agent that ages rapidly making treatment difficult after exposure"
- Now: "Nerve agent that locks onto a nerve enzyme for good within minutes (called aging) so the
  antidotes must be given at once"

**21. PCBs** (`toxins.csv`, `pcb_mixture`). Right: it named no country. EPA, "Learn about Polychlorinated
Biphenyls", https://www.epa.gov/pcbs/learn-about-polychlorinated-biphenyls (updated April 16, 2026):
"manufacturing and importation was banned in the U.S. in 1979", and older products may still hold them.

- Said: "...banned 1979"
- Now: "...the US banned making them in 1979 but older electrical equipment can still hold them"

**22. Aflatoxin** (`toxins.csv`, `aflatoxin_b1`). Right: "corn|peanuts|tree nuts" showed raw bars in a
sentence. Now "corn and peanuts and tree nuts". No claim changed.

**23. Silver** (`elements.csv`, `Ag`). Right about heat, wrong about electricity. Los Alamos National
Laboratory, https://www.lanl.gov/science-engineering/periodic-table/element/silver: "Silver has the highest
electrical conductivity of all metals". Heat: MIT NanoEngineering Group,
https://web.mit.edu/nanoengineering/research/thermalmaterials.shtml (no date): "The most thermally
conductive 3D material is diamond (k~2000 W/m-K)." The row gives silver 429.

- Said: "Highest electrical and thermal conductivity of any element; precious metal"
- Now: "Conducts electricity and heat better than any other metal; diamond (carbon) conducts heat better
  still; precious metal"

**24. Thulium** (`elements.csv`, `Tm`). Right. Promethium, a lanthanide too, exists in nature only in
traces (Los Alamos, its promethium page). Among the stable ones USGS Fact Sheet 087-02 (2002),
https://pubs.usgs.gov/fs/2002/fs087-02/, names two together: "Even the two least abundant REE (Tm, Lu) are
nearly 200 times more common than gold."

- Said: "Rarest naturally occurring lanthanide; ..."
- Now: "One of the two rarest stable lanthanides; ..."

**25. Curium, einsteinium and rutherfordium** (`elements.csv`). All right. Los Alamos,
https://www.lanl.gov/science-engineering/periodic-table: curium "rapidly tarnishes in air and glows purple
in the dark"; einsteinium-252 has "a half-life of 471.7 days"; rutherfordium-267 "has a half-life of around
48 minutes". For rutherfordium the sources differ: the Royal Society of Chemistry,
https://periodic-table.rsc.org/element/104/rutherfordium, says 267 "may have a half life of over an hour".

- Said: "glows red"; "very short-lived"; "seconds-long half-life"
- Now: "glows purple in the dark"; "its longest-lived form has a half-life of about 472 days"; "its
  longest-lived form has a half-life of about an hour"

### C. US measures with no metric beside them

No source is needed for these beyond the definitions (1 inch is 2.54 cm, 1 pound is 453.6 g, 1 US gallon
is 3.785 litres, 1 square foot is 0.0929 square metres). The US figures themselves were not checked again.

**26.** Added beside the US measure:

- `pests.ron`, potassium bicarbonate: "A tablespoon (15 ml) to a US gallon (3.8 litres) of water". The
  same words in `items.csv`, `potassium_bicarbonate_0`, got the same metric. "US" matters: an imperial
  gallon is a fifth bigger.
- `weeds.ron`, sawdust: "an inch (2.5 cm)" and "a pound of nitrogen for every 50 pounds of sawdust (20 g
  for every kilogram)".
- `weeds.ron`, bark: "Two to three inches (5 to 7.5 cm)".
- `soil_ph.ron`, wood ash: "20 pounds of wood ash per 1,000 square feet (97 g a square metre)". The exact
  figure is 97.6; it is a limit, so it is rounded down.
- `aeroponic_configs.ron`, two rows: "Net cups, 3 inch (7.6 cm)".

## Checked, and left alone

- **Corrected already by the finding above**, and read again here: potassium iodide (only the thyroid,
  only radioactive iodine), activated charcoal (hospital only, some poisons), potassium permanganate, both
  hydrogen sulfide rows (they now say it kills), the advanced medkit (stitches only where needed), the
  infected wound (see a doctor urgently), and oral rehydration salts (the amount the packet says).
- **Comfrey on broken skin:** the tower's note already says unbroken skin only.
- **Silver's electrical conductivity, the pitting resistance of 316 and the soman antidotes:** the sources
  agree with the words, so those parts stay.
- **Every number the game computes with**, such as the 6 percent that antiseptic takes off the chance of a
  wound going bad. Only words changed.

## Still unknown, and what would settle it

- **Which gas is the densest.** Not claimed any more. A table of gas densities at one stated temperature
  would settle it.
- **Whether quartz or a feldspar is the most common single mineral.** The full text of USGS Open-File
  Report 2019-1035 would settle what the USGS says now.
- **Whether the CDC's radiation figures assume hospital care.** The US Radiation Emergency Medical
  Management site or the Nuclear Regulatory Commission's glossary would settle it.
- **Rutherfordium's half-life.** 48 minutes at Los Alamos, over an hour at the Royal Society of Chemistry.
  The newest evaluated nuclear data table would settle it. "About an hour" covers both.

## Sources not reached

- https://monographs.iarc.who.int/list-of-classifications: the table never loads for this reader. Hoped
  for: IARC's own listing of trichloroethylene. https://www.ncbi.nlm.nih.gov/books/NBK294276/ (Monograph
  106) gave a browser check.
- https://pubs.usgs.gov/of/2019/1035/ofr20191035.pdf: 403. Hoped for: quartz's place in the crust.
- https://www.nrc.gov/reading-rm/basic-ref/glossary/lethal-dose-ld.html: 403. Hoped for: the lethal
  radiation dose without care.
- https://www.cdc.gov/niosh/docs/99-126/: 403. Hoped for: the NIOSH alert on phosphine.
- https://physics.aps.org/articles/v6/76: 403. Hoped for: diamond's heat conductivity against copper's.
- https://www.nhsinform.scot/: 403. Hoped for: Scotland's words on antiseptic.
- The American Chemical Society's nylon landmark page: came back empty. Hoped for: what nylon was first at.
- PubChem, https://bssa.org.uk/, https://nickelinstitute.org/ and https://education.jlab.org/: robots.txt
  bars this reader. Hoped for: hazard classes, stainless steel in seawater, and element facts.

## What it means for the project

**Certain** (the sources say it): every quoted fact above, and the unit conversions. No id, number,
column or structure changed; only words did.

**Judgement calls:**

- TNT, lead and lime now say what to do in life ("never handle it", "call an ambulance", "wear gloves and
  goggles"). They name no phone number, because the number differs by country.
- For antiseptic the line takes the stricter side. NI Direct and MedlinePlus keep it out of
  the wound; the NHS and HSE pages read here clean with water and do not name it.
- The ten minutes for bleeding is MedlinePlus's figure; the NHS gives no time and says to call when it
  cannot be stopped.
- The Chinese, and every later translation, has to follow the new English.

**This is not medical or safety advice.** For a real poisoning, burn, wound or illness, call your local
emergency number, poison centre or doctor.
