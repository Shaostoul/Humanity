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
browser. Each source is quoted briefly, with its own date where the page gives one. A second reader (a
separate AI pass, told to refute the new lines and to find its own sources) checked the second pass below;
what it caught is marked in place.

**Reused, not researched again:** the finding above, for comfrey (number 20), oral rehydration salts,
stitches, infected wounds, activated charcoal, potassium iodide, potassium permanganate and hydrogen
sulfide.

## Short answer

- **Most of the doubts were right.** Sixty-one lines changed in the data files for them, plus the Library
  guides that repeated them. The second pass, from number 27 down, covers the poisons table, the food
  lines and the garden notes.
- **The ones that could hurt somebody:** slaked lime was called a mild base (it burns skin and eyes);
  TNT was called safe to handle; trichloroethylene was called a probable cause of cancer (it is a known
  one); radiation was called lethal above 6 gray (half of people die at 2.5 to 5); beryllium copper had
  no word about its dust; phosphine's fire risk was put the wrong way round; and the game told players
  to put antiseptic on the wound itself, which NI Direct and MedlinePlus say not to do.
- **The rest were wrong facts**, such as nylon as the first synthetic polymer and curium glowing red.
- **The poisons table named treatments nobody should try at home**, and one of them, the plain disodium
  salt of EDTA for lead, has killed people when it was given by mistake. Its Treatment column now says so,
  and the life-saving first aid for a snake bite, a jellyfish sting and a swallowed poison is in the cells
  that needed it.
- **The last row of the poisons table had been cut off mid-line since v0.121.3** and is now complete.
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

## Second pass: the poisons table, the food lines and the garden notes

The translators' second reader read `data/chemistry/toxins.csv` afterwards and wrote down seven more
doubts, six of them about treatment. Players see that table's Symptoms and Treatment columns, so every
treatment cell was read again here, and the ones below were checked at a source. The same pass took the
food and first-aid lines the earlier finding had left open. A second reader (a separate AI pass, told to
refute the new lines and find its own sources) then went over every new safety line; what it caught is
marked in place.

**27. Every Treatment cell at once** (`data/i18n/en.json`, `things.field.antidote_hint`). The column is
headed Treatment, and its hint said only "What treats it." Most of what the column names is a drip, an
antivenom or a chelating agent a hospital gives.

- Said: "What treats it."
- Now: "What treats it. Most of it only a hospital can give: call your local emergency number or poison
  centre first."

(The first draft said "None of it is first aid", which the second reader rightly called wrong: vinegar on
a jellyfish sting, CPR and a snakebite bandage are first aid.)

**28. Phosgene** (`phosgene_weapon`, symptoms and treatment). Right: "delayed pulmonary edema 24-48
hours" could let someone feel safe for a day. ATSDR medical management guideline for phosgene,
https://wwwn.cdc.gov/TSP/MMG/MMGDetails.aspx?mmgid=1201&toxid=182 (last reviewed October 21, 2014; an
archived page): a patient "may be free of symptoms for 30 minutes to 48 hours before respiratory damage
becomes evident." Also "There is no antidote for phosgene. Treatment is supportive." and "Victims should
be kept warm and quiet; any activity subsequent to exposure may increase the likelihood of death."

- Said: "...|delayed pulmonary edema 24-48 hours|death", treatment "No antidote; immediate rest and
  oxygen therapy"
- Now: "...|fluid in the lungs 30 minutes to 48 hours later|death", treatment "No antidote; call an
  ambulance even if you feel well because the lungs can fill hours later; keep still and warm; oxygen in
  hospital"

**29. Lead, the acute row** (`lead_acute`, treatment). Right: "EDTA + DMSA + dimercaprol chelation" reads
as all three together and does not say which EDTA. ATSDR lead case study,
https://archive.cdc.gov/www_atsdr_cdc_gov/csem/leadtoxicity/patient_treatment.html (last reviewed May 24,
2023): "Only CaNa2EDTA (also known as calcium disodium versenate or edetate calcium disodium) is
appropriate for chelation." and "Na2EDTA (disodium ethylenediaminetetraacetic acid) is not appropriate for
chelation." The plain disodium salt has killed: CDC, MMWR 55(08), reviewed 3/2/2006,
https://www.cdc.gov/mmwr/preview/mmwrhtml/mm5508a3.htm, reports three deaths from hypocalcaemia, two of
them children, and says the two brand names "were used interchangeably; this improper use of drug names
likely resulted in the inappropriate administration of Na2EDTA." Which drugs go together is on the FDA
label for Calcium Disodium Versenate, revised 09/2023,
https://www.accessdata.fda.gov/drugsatfda_docs/label/2023/008922s022lbl.pdf: "When the blood lead level is
> 70 mcg/dL or clinical symptoms consistent with lead poisoning are present, it is recommended that
Calcium Disodium Versenate be used in conjunction with BAL (dimercaprol)." It adds that used alone it "may
aggravate symptoms in patients with very high blood lead levels."

- Said: "EDTA + DMSA + dimercaprol chelation"
- Now: "Call an ambulance; in hospital calcium disodium EDTA with dimercaprol when the blood level is very
  high or there are symptoms and succimer when it is milder; never the disodium salt: it has killed"

**30. Lead, the slow row** (`lead_poison`, treatment and description). The same EDTA point. The
description now also says why its deadly dose reads 0.

- Said: "EDTA or DMSA chelation therapy"; "...no safe blood level"
- Now: "Stop the exposure; calcium disodium EDTA or succimer in hospital when a doctor finds the blood
  level high"; "...no blood level is known to be safe; the deadly dose reads 0 because the harm builds up
  over years instead of from one dose"

**31. Cadmium** (`cadmium_poison`, treatment). Right: chelation is not the answer. ATSDR cadmium case
study, https://archive.cdc.gov/www_atsdr_cdc_gov/csem/cadmium/Treatment.html (last reviewed May 23, 2023):
"There is no specific antidote for acute cadmium poisoning." For long exposure it says "the most important
intervention is prevention of further exposure."

- Said: "EDTA chelation (limited efficacy)"
- Now: "No antidote; stop the exposure; supportive care in hospital"

**32. Carbofuran** (`carbofuran`, treatment). Right that the capitals overstated it, and the sources
disagree. EPA, *Recognition and Management of Pesticide Poisonings*, sixth edition 2013, chapter 6,
https://www.epa.gov/sites/default/files/documents/rmpp_6thed_ch6_carbamates.pdf: "Pralidoxime is probably
of little value in N-methyl carbamate poisonings and is not indicated in isolated carbamate poisonings.
Atropine alone usually is effective." The same chapter says to "Consider pralidoxime in cases of mixed
carbamate/organophosphate poisoning and cases of an unknown pesticide". The CHEMM countermeasure database
reportedly lists pralidoxime as contraindicated for carbamates; its pages answered 404 to this reader, so
that is second hand. The new line follows the EPA, which is the stricter of the two about using it alone.

- Said: "Atropine (NOT pralidoxime - carbamates spontaneously reverse)"
- Now: "Atropine in hospital; pralidoxime is not given for a carbamate alone; doctors consider it with
  atropine when the pesticide is mixed or unknown"

**33. Hexavalent chromium** (`chromium_vi`, treatment). Right: neither ascorbic acid nor chelation is
proven. ATSDR chromium case study,
https://archive.cdc.gov/www_atsdr_cdc_gov/csem/chromium/treating_and_managing_chromium_exposure.html (last
reviewed May 24, 2023): of ascorbic acid, "no clinical trials have been conducted to confirm the efficacy
of this treatment"; "Chelation with ethylenediaminetetraacetic acid (EDTA) does not seem to be of clinical
benefit."; and "Induction of vomiting is contraindicated, owing to the potential corrosive effects of the
chromium compounds".

- Said: "Ascorbic acid (reduces to Cr-III); chelation"
- Now: "No proven antidote; supportive care in hospital; never make them vomit"

**34. Green potatoes** (`solanine`, treatment and description) **and glyphosate** (`glyphosate`,
treatment). Right: "gastric lavage" named a procedure in a column a reader might take as first aid, and
for solanine the row's own 120 minutes reads too soon. MedlinePlus, "Green potato poisoning", reviewed
10/14/2025, https://medlineplus.gov/ency/article/002875.htm: the effects are "often delayed 8 to 10
hours", and "Seek immediate medical help." The methanol page below adds the rule for every swallowed
poison: "Do not make the person throw up unless Poison Control or a health care professional tells you
to." The onset column still reads 120 minutes, which is a number the game computes with and was left
alone; the description now carries the 8 to 10 hours.

- Said: "Supportive care; gastric lavage" (both rows)
- Now, solanine: "Call poison control or get medical help at once; supportive care in hospital", and the
  description adds "the signs are often delayed 8 to 10 hours after eating"
- Now, glyphosate: "Call poison control; supportive care in hospital"

Neither line claims there is no antidote, because neither page read here says so in those words.

**35. Death cap** (`amatoxin`, treatment). Right: "Silibinin (milk thistle extract)" invites somebody to
buy milk thistle. The drug is a drip: NIH trial record NCT00915681,
https://clinicaltrials.gov/study/NCT00915681, "A Phase II Multi-Center Open-Label Clinical Trial ... With
Intravenous Silibinin (Legalon SIL) for Amatoxin Induced Hepatic Failure" (started 2009-11-10, terminated;
its intervention reads "20 mg/kg continuous IV is over 24 hours"). The row's own description already says
the illness looks mild at first.

- Said: "Silibinin (milk thistle extract) + N-acetylcysteine"
- Now: "Call poison control and go to hospital at once even before you feel ill; silibinin by drip and
  N-acetylcysteine there"

**36. Oleander** (`oleandrin`, treatment). Right: Digibind is gone. The product FDA lists today is
DigiFab, digoxin immune Fab (ovine), https://www.fda.gov/vaccines-blood-biologics/approved-blood-products/digifab
(BLA 103910, approved August 31, 2001). The line names the drug and not the brand, because the labelled use
is digoxin, not oleander.

- Said: "Digoxin-specific antibody fragments (Digibind)"
- Now: "Digoxin immune Fab in hospital; call poison control"

**37. Box jellyfish** (`box_jellyfish_venom`, treatment). Right to lead with the ambulance, and the order
matters. healthdirect Australia, "Sea creature stings", last reviewed September 2025,
https://www.healthdirect.gov.au/sea-creature-stings: "Call triple zero (000) and ask for an ambulance",
"Pour or spray vinegar onto the sting for at least 30 seconds", "Then pick off the tentacles", and
anti-venom is held at hospitals. Its jellyfish page (last reviewed October 2024,
https://www.healthdirect.gov.au/jellyfish-stings) says "If the person is unconscious, do cardiopulmonary
resuscitation (CPR)"; the line says "not breathing normally", which is how CPR is taught.

- Said: "Vinegar (stops nematocyst discharge); antivenom"
- Now: "Call an ambulance; pour vinegar on the sting for at least 30 seconds then pick off the tentacles;
  CPR if they are not breathing normally; antivenom in hospital"

**38. Taipan, both rows** (`taipan_venom` and `inland_taipan_alt`, treatment). Right: "Polyvalent taipan
antivenom" runs two products together, and the second reader was right that the line left out the part
that saves the life. healthdirect Australia, "Snake bites", last reviewed October 2024,
https://www.healthdirect.gov.au/snake-bites: "Call triple zero (000) and ask for an ambulance", "First,
put a roller bandage (10cm to 15cm wide) over the bite.", "The bandage should be tight", "Stop the limb
from moving by using splints.", "Do not wash the bite area", "Do not cut the wound.", "Do not try to suck
the venom (poison) out." The polyvalent product is "Polyvalent Snake Antivenom (Australia and Papua New
Guinea) (Seqirus)", for a bite where the snake is unidentified (healthdirect's medicines entry, data
updated December 2026).

- Said: "Polyvalent antivenom (CSL)", and "Polyvalent taipan antivenom"
- Now, both: "Call an ambulance; bandage firmly over the bite and up the whole limb and splint it and keep
  still; do not wash or cut or suck it; in hospital taipan antivenom or the polyvalent one when the snake
  is unknown"

The other snake rows keep their plain antivenom line, because the pressure bandage is Australian advice for
Australian snakes and is not what is advised for a pit viper bite in the United States.

**39. Methanol** (`methanol_poison`, treatment). Right to say where: ethanol in this column could be read
as a drink. MedlinePlus, "Methanol poisoning", reviewed 1/8/2025,
https://medlineplus.gov/ency/article/002680.htm: the hospital gives "antidotes to reverse the effect of the
poison (fomepizole or ethanol)" and "the person will likely need dialysis (kidney machine)". Folate is not
on that page, so it left the line.

- Said: "Fomepizole or ethanol + folate; hemodialysis"
- Now: "Fomepizole or ethanol by drip in hospital with dialysis; never drink alcohol to treat it; call
  poison control"

**40. Brown recluse** (`brown_recluse_venom`, treatment). Dapsone's benefit is disputed, and the row lists
hemolysis and kidney failure, so the line now says to get help at once. NIOSH, "Venomous Spiders at Work"
(September 28, 2026), https://www.cdc.gov/niosh/outdoor-workers/about/venomous-spiders.html: "This skin
lesion will require professional medical attention."

- Said: "No antivenom in US; wound care and dapsone"
- Now: "No antivenom in the US; get medical help right away; a doctor treats the wound and watches the
  blood and kidneys"

**41. The cut-off last row** (`staph_enterotoxin_b`). Certain, as the list said: the row ended mid-line
after its third cell and had been that way since v0.121.3 (commit `819fc324f`). The Library pads a short
row, so it showed as an entry with nothing in it. The loader
(`src/gui/pages/library/things.rs`, `Table::parse`) takes any row and pads it, and no test pins the row, so
completing it was safe. CDC, "About Staph Food Poisoning", Oct. 28, 2026,
https://www.cdc.gov/staph-food-poisoning/about/index.html: "Symptoms usually start suddenly within 30
minutes to 8 hours after eating contaminated food.", "They last 24 hours or less.", "Severe illness is
rare.", "Antibiotics are not used to treat Staph food poisoning because they do not affect the toxin.",
and "Even though cooking can kill Staph, it does not destroy the toxin in the food."

- Said: `staph_enterotoxin_b,Staphylococcal Enterotoxin B,Staphylococcus aureus food`
- Now: source "Staphylococcus aureus growing in food left warm", category `biological`, deadly dose empty,
  onset 30 minutes, symptoms "Nausea|vomiting|stomach cramps|diarrhea", treatment "Antibiotics do not
  touch the toxin; drink plenty of fluids; see a doctor if it is severe", and a
  description carrying the 30 minutes to 8 hours, the day or less, and that cooking does not undo the toxin

The deadly dose is left empty rather than 0 (the second reader's catch: a 0 sorts as the deadliest thing in
the table). An empty cell is already used in this file for aflatoxin's onset.

**42. Hydrogen sulfide** (`gases.csv`, `hydrogen_sulfide`). This refines number 3 of the earlier finding,
which the list said could be read as a dust mask. NIOSH Pocket Guide,
https://www.cdc.gov/niosh/npg/npgd0337.html (last reviewed October 30, 2019), at the dangerous
concentrations recommends "(APF = 10,000) Any self-contained breathing apparatus that has a full facepiece"
"operated in a pressure-demand or other positive-pressure mode". Its immediately dangerous level is 100
parts per million.

- Said: "...never go in after someone without breathing gear and training..."
- Now: "...never go in after someone yourself: only trained rescuers with full self-contained breathing
  apparatus can go in..."

**43. Bitter cassava** (`items.csv`, `plants.csv`, `food_system.ron`). Right: "days of soaking or
fermenting" told nobody how many days, or that cooking still comes after. FSANZ (Food Standards Australia
New Zealand), "Cassava", last updated 2 October 2025,
https://www.foodstandards.gov.au/consumer/prevention-of-foodborne-illness/cassava, gives soaking six days
then grating and fermenting four days, which removes 98 percent of the cyanogenic glycosides, and soaking
three days then drying three days, which removes about 86 percent. Of boiling, steaming, baking and frying
it says "None of these are reliable".

- Said: "...bitter kinds or any you are not sure of need days of soaking or fermenting first..."
- Now: "...bitter kinds or any you are not sure of need six days of soaking then grating and four days of
  fermenting and then cooking because shorter ways leave more of the poison in and cooking alone is not
  reliable"
- The page read again the same day, before merging: this pass had first offered the three-day way as an
  equal choice. It leaves about 14 percent of the poison in, against 2 percent, so the line no longer offers
  it. The page also lists a flour method (ground, wetted 1 to 1.25 by weight, spread 1 cm thin and stood
  5 hours at 30 C), which the line leaves out: it is for flour, not for a root.

**44. Fresh fava beans** (`food_system.ron`, `legumes_fresh`). Right: the dry and cooked rows carried the
favism warning and the fresh row did not, though fresh fava beans are the best-known trigger. Sources are
number 7 of the earlier finding (MedlinePlus on G6PD deficiency; the Singapore Food Agency on cooking).

- Said: "Never eat green beans or runner beans raw: boil them until soft."
- Now: the same, then "Fresh fava beans are never safe for anyone with G6PD deficiency (favism), and
  cooking does not change that."

**45. St John's wort** (`aeroponic_configs.ron`). Right: the note said it weakens medicines and left out
the reaction that can kill. NCCIH (part of the NIH), "St. John's Wort and Depression: In Depth", last
updated December 2017, https://www.nccih.nih.gov/health/st-johns-wort-and-depression-in-depth: "Combining
St. John's wort with certain antidepressants can lead to a potentially life-threatening increase of
serotonin".

- Said: "Weakens many medicines, birth control pills included: ask a doctor first."
- Now: "Weakens many medicines, birth control pills included, and taken with some antidepressants it can
  raise serotonin to a life-threatening level: ask a doctor first."

**46. Cucumeris mites** (`pests.ron`) **and the aquaponic tank** (`grow_media.ron`). Both right, neither
dangerous. The mites' note said they live "on the bran in the sachet"; UMass Extension, which the file's own
comment quotes, says only that sachets "contain food", so the note now says food (the Rust comment in
`crates/humanity-systems/src/farming/pest_tests.rs` says the same). The tank's note credited its fish with
"B12 ... and omega-3: the gaps no plant fills", but plants do give an omega-3. MedlinePlus, "Omega-3 fats -
Good for your heart", reviewed 4/30/2026, https://medlineplus.gov/ency/patientinstructions/000767.htm:
"Oily fish, such as salmon and tuna, contain two kinds of omega-3s. These are EPA and DHA." and "You can
get another kind of omega-3, ALA, in some oils, nuts, and plants."

- Now, the mites: "...living on the food in the sachet and on pollen while there are none..."
- Now, the tank: "...and the omega-3s EPA and DHA: plants make neither, and seeds like flax give only the
  shorter omega-3 ALA."

## Third pass: who to call, peeling, and the antiseptic (the same day)

A second reader of the Chinese put 74 risky lines back into English and found these. Each page below was
read on 2026-12-22.

**47. Oleander, methanol and carbofuran** (`toxins.csv`). Right: the Treatment cells said "call poison
control" or named nobody, for poisons that stop the heart or the breathing. MedlinePlus says "Seek immediate
medical help" for oleander (https://medlineplus.gov/ency/article/002884.htm) and methanol
(https://medlineplus.gov/ency/article/002680.htm), and "Get medical help right away" for insecticides,
carbamates among them (https://medlineplus.gov/ency/article/002832.htm). That page also says to flush skin or
eyes "with lots of water for at least 15 minutes". Poison Control (https://www.poison.org/) says when to call
911: "If the individual collapses, has a seizure, has trouble breathing or can't be awakened". The three cells
now start "Get medical help at once" and name those four signs; carbofuran's has the rinsing too.

**48. Every cassava root is peeled** (`items.csv`, `plants.csv`, `food_system.ron`). Right: "peel" was said of the
sweet kinds only. Food Standards Australia New Zealand (number 43's page) says cassava is sold with a statement
that it "must be fully cooked (and peeled in the case of cassava) before eating", with no exception for a kind.
The lines now say to always peel it.

**49. Antiseptic** (`items.csv`, `recipes.csv`). Right: "Wound disinfectant solution" went against this finding's own
corrected line, which keeps antiseptic out of the wound. The item now says it cleans the skin around a wound.

## Fourth pass: rinse first, go before you feel ill, and a real antiseptic (the same day)

The same reader again. Each page below was read on 2026-12-22.

**50. Every poison's Treatment** (`en.json`, `things.field.antidote`). Found while checking the next two: 57 of the
78 rows name a drug and nobody to call. The label beside every row now reads "Treatment (get medical help
at once)" (first written "first", see number 55), and its hint gives the signs that mean an ambulance (number 47's source). One label, so no row can miss it.

**51. Insecticides that go in through the skin** (`toxins.csv`: carbofuran, parathion, chlorpyrifos, malathion).
Right: rinsing came third, and clothes were not named. The EPA
(https://www.epa.gov/pesticide-incidents/first-aid-case-pesticide-exposure): "drench area with water and remove
contaminated clothing". The safety card for carbofuran (https://www.inchem.org/documents/icsc/icsc/eics0122.htm):
"Remove contaminated clothes. Rinse and then wash skin with water and soap." Its 15 minutes is MedlinePlus's
(number 47). Clothes and rinsing now come first, with getting help, in all four rows.

**52. Feeling well after methanol or oleander** (`toxins.csv`). Right for both. Methanol: the UK's toxicology overview
(https://www.gov.uk/government/publications/methanol-properties-incident-management-and-toxicology/methanol-toxicological-overview)
gives a "latent period of varying duration from 12 to 24 hours and occasionally up to 48 hours", in which patients
"describe no overt signs or symptoms". Oleander: no official page read gives a time; a published case had its first
signs four hours after drinking an oleander infusion (Toxicology Reports 2023, PubMed 37885923). Both rows now
say to go even if the person feels well.

**53. The defibrillator** (`treatments.ron`). Wording only: "it would do nothing" could be read as "a shock to a beating
heart does no harm". It now says you do not need one.

**54. The antiseptic recipe** (`recipes.csv`, `craft_antiseptic`). Right that salt water is not an antiseptic. An electric
current through salt water does make one: weak sodium hypochlorite, which is bleach, and Dakin's solution, a
dilute bleach, is "a long-standing topical antiseptic" (International Wound Journal 2020, PubMed 31721437). So the
ingredients stay and the line says what is done to them. It also says to buy it ready made, because the same current
makes chlorine and hydrogen (EPA, https://www.epa.gov/sites/default/files/2020-09/documents/8.11_chlor-alkali.pdf:
"used in the manufacture of chlorine, hydrogen, and sodium hydroxide").

## Fifth pass: the poisons that act within minutes (the same day)

**55. "First" became "at once"** (`en.json`, `things.field.antidote`). Right: "get medical help first" argued with rows where
rinsing, fresh air or CPR cannot wait for a phone call.

**56. The fast poisons say what to do now** (`toxins.csv`, 33 rows: every one whose own onset is 30 minutes or less and
that named nobody to call, and yew's taxine, which kills without warning; slow lead, asbestos and aflatoxin, and
ordinary food poisoning, are left as they were). Right. When it is an ambulance:
"Call 911 for emergency medical help immediately if someone stops breathing, collapses, or has a seizure" (New York
State, https://www.health.ny.gov/environmental/emergency/chemical_terrorism/nerve_agents.htm). By group:

- Nerve agents: the same page (fresh air, "quickly wash", soap and water) and https://www.ready.gov/chemical: "Cut off
  clothing normally removed over the head".
- Cyanide: NIOSH, https://www.cdc.gov/niosh/ershdb/emergencyresponsecard_29750038.html: "Avoid mouth-to-mouth
  resuscitation regardless of route of exposure".
- Lewisite: NIOSH, https://www.cdc.gov/niosh/ershdb/emergencyresponsecard_29750006.html: washing "within minutes of
  exposure" is "the only way to limit injury". Chlorine: https://medlineplus.gov/ency/article/002772.htm.
- Blue-ringed octopus, cone snails, sea snakes: https://healthdirect.gov.au/sea-creature-stings (ambulance, pressure
  bandage, keep still) and https://www.poisonsinfo.nsw.gov.au/bites-and-stings/blue-ringed-octopus-cone-snails (CPR).
  Funnel-web spider: https://healthdirect.gov.au/spider-bites (an ambulance and the same bandage).
- Cobras, mambas and pit vipers: https://medlineplus.gov/ency/article/000031.htm and
  https://www.nhs.uk/conditions/snake-bites/ (still, loose splint, rings off, no cutting, sucking or tying). The
  pressure bandage is not given for these, because neither page gives it.
- Shellfish and pufferfish: https://medlineplus.gov/ency/article/002851.htm. Nicotine: 002510 there ("wash with soap
  and lots of water for at least 15 minutes"). Widow spiders: 002858. Strychnine: NIOSH card 29750018.
- Radiation: https://www.cdc.gov/radiation-emergencies/about/index.html (get inside) and https://www.ready.gov/radiation
  ("Removing your outer layer of clothing can remove up to 90% of radioactive material").
- No page of its own was read for batrachotoxin, curare, aconitine, hemlock, yew, manchineel, muscarine, palytoxin,
  nightshade, formaldehyde or the deathstalker: their rows carry the general rule above and the drug they already had.

**57. "Clothes it got on"** (the four insecticides), wider than "soaked" and the EPA's own "contaminated clothing". And the
antiseptic recipe now says to buy "a ready made skin antiseptic", so nobody reads it as household bleach.

## Sixth pass: eyes, fresh air for coral poison, and harm that comes before the signs (the same day)

**58. Palytoxin** (`toxins.csv`). Right: the row never said to leave the room. The CDC's report on aquariums in Alaska
(https://www.cdc.gov/mmwr/preview/mmwrhtml/mm6431a4.htm): most cases "appear to be related to inhalation or to skin
exposures through cuts on the hands and fingers", some after hot water was poured on the coral.

**59. Eyes** (the four nerve agents, lewisite). Right: only soap and water was named. New York State's page (number 56)
says to "flush your eyes with large amounts of water"; NIOSH's lewisite card, "for at least 15 minutes".

**60. Cyanide.** Right: "no mouth-to-mouth" alone could leave a helper doing nothing. Two first-aid sheets of Monash
University (https://www.monash.edu/hsw/info-docs/chemical-management/first-aid-for-cyanide-poisoning) say to start chest
compressions and never mouth-to-mouth; the site refuses this reader, so they were read through a search summary.

**61. Manchineel.** Right, and number 56 was wrong that the row had the ambulance rule: it does now. Of 97 people who ate
the fruit, one had a swollen larynx (Toxicon 2019, PubMed 30826471).

**62. Mustard gas and paraquat.** Right: both do their harm while the person feels fine. NIOSH on mustard
(https://www.cdc.gov/niosh/ershdb/emergencyresponsecard_29750008.html): it "damages cells within minutes of contact;
however, the onset of pain and other health effects is delayed until hours after exposure". Paraquat: "If you were
exposed, get medical care immediately", with signs "within several days to several weeks"
(https://www.cdc.gov/chemical-emergencies/chemical-fact-sheets/paraquat.html); washing without scrubbing, 15 minutes for
the eyes, and charcoal quickly are UF Health's (https://ufhealth.org/conditions-and-treatments/paraquat-poisoning).

**63. Smaller ones.** Formaldehyde: rinsing moved up beside fresh air. Widow spiders: "antivenom (rare)" read as if it
hardly existed; MedlinePlus (002858) says it "must be used carefully" because of allergic reactions, so the row says
"sometimes". Every MedlinePlus page used here says not to make a person vomit unless told to, so the hint beside every
poison says it once. Nightshade is unchanged: no source was read on when physostigmine is used.

**64. The order of two rows** (lewisite, paraquat; a seventh pass). Right: lewisite's ambulance came after a quarter of an
hour of rinsing, and now comes with the fresh air. Paraquat's charcoal could be read as something to do before going.
The CDC does allow it on the way ("Actions you can take before going to the hospital may include swallowing activated
charcoal or Fuller's earth") and also says to "Get medical care as quickly as possible" (number 62's page), so the row
says it can help and never to delay the hospital for it.

**65. Who must not be given charcoal** (paraquat; an eighth pass). Right, and a gap in number 64's own line. The
toxicologists' position paper: "Unless a patient has an intact or protected airway, the administration of charcoal is
contraindicated" (Clinical Toxicology 2005, PubMed 15822758). Poison Control goes further
(https://www.poison.org/articles/activated-charcoal): "It is not recommended to use these products at home to treat a
poisoning." The CDC's paraquat page allows it before the hospital. The row takes the careful reading of the three: only
when a poison centre or a doctor says so, and only for someone fully awake who can swallow.

**Open question:** the reader recalls guidance, the WHO's for South-East Asia among it, that does advise a pressure bandage
for snakes whose venom mainly paralyses. It was not read; the cobra and mamba rows keep number 56's sources.

**66. The painkiller recipe** (`recipes.csv`, `craft_painkillers`; read 2026-12-22, each site's robots.txt first). It
makes tablets from water, coal and salt and said only "Extract and tablet analgesic compounds". Coal and salt are where
aspirin's chemistry starts, so the ingredients stay and the line says the steps:
- phenol comes out of coal tar (Science History Institute,
  https://www.sciencehistory.org/stories/magazine/picric-acids-volatile-history/);
- phenol and sodium hydroxide, then carbon dioxide under pressure, give mostly salicylic acid
  (Mohammad and others, 2025, https://pmc.ncbi.nlm.nih.gov/articles/PMC12175050/); the lye comes from salt water and a
  current (number 54);
- salicylic acid is what the industry makes aspirin from
  (https://pmc.ncbi.nlm.nih.gov/articles/PMC11640782/), and Bayer's laboratory made it from acetic anhydride and
  salicylic acid in 1897 (German Patent and Trade Mark Office,
  https://www.dpma.de/en/explore/milestones/brands-with-history/aspirin).

The recipe does not list the acetic anhydride, so the line names it. "Never try this at home" is this project's judgement.

**67. The antivenom recipe** (`recipes.csv`, `craft_antivenom`). Wrong, and removed: it brewed antivenom from water,
antiseptic and table salt. Antivenoms "are made by immunizing donor animals such as horses or sheep with snake venoms",
and the antibodies are then taken from the animals' plasma (World Health Organization, no date,
https://www.who.int/teams/control-of-neglected-tropical-diseases/snakebite-envenoming/antivenoms). The game has no such
animals or work, so antivenom is bought at the shop, and its description says what it is. The price is the game's own.

Not reached for these two: https://www.ncbi.nlm.nih.gov/books/NBK524896/ (a browser check; it was to say that coal tar was
phenol's only source before the First World War), https://www.thechemicalengineer.com and
https://www.organic-chemistry.org (both refuse this reader).

## Checked, and left alone

- **Corrected already by the finding above**, and read again here: potassium iodide (only the thyroid,
  only radioactive iodine), activated charcoal (hospital only, some poisons), potassium permanganate, both
  hydrogen sulfide rows (they now say it kills), the advanced medkit (stitches only where needed), the
  infected wound (see a doctor urgently), and oral rehydration salts (the amount the packet says).
- **Comfrey on broken skin:** the tower's note already says unbroken skin only.
- **Silver's electrical conductivity, the pitting resistance of 316 and the soman antidotes:** the sources
  agree with the words, so those parts stay.
- **Every number the game computes with**, such as the 6 percent that antiseptic takes off the chance of a
  wound going bad, and the poisons table's deadly doses and onset times. Only words changed. Two of those
  numbers deserve the operator's eye: `solanine` says the harm starts in 120 minutes where MedlinePlus says
  8 to 10 hours (the description now says so), and `lead_poison` keeps a deadly dose of 0, as the other
  slow poisons do.
- **Antifreeze in methanol's "Comes from" cell.** The reader doubted it, but MedlinePlus (number 39) lists
  antifreeze among the products methanol is found in, so it stays.
- **The other snake and spider rows.** Their antivenom lines match the sources read here; only the two
  taipan rows needed the bandage, because that first aid is for Australian snakes.

## Still unknown, and what would settle it

- **Which gas is the densest.** Not claimed any more. A table of gas densities at one stated temperature
  would settle it.
- **Whether quartz or a feldspar is the most common single mineral.** The full text of USGS Open-File
  Report 2019-1035 would settle what the USGS says now.
- **Whether the CDC's radiation figures assume hospital care.** The US Radiation Emergency Medical
  Management site or the Nuclear Regulatory Commission's glossary would settle it.
- **Whether pralidoxime is ever given for a carbamate alone.** The EPA says it is not indicated; CHEMM
  reportedly calls it contraindicated. CHEMM's own pages answered 404 and an unknown host to this reader,
  so a working CHEMM page would settle how far apart they are.
- **When Digibind left each market.** The FDA lists DigiFab as the approved product; the 2011
  discontinuation of Digibind comes from a published study of adverse-event reports, not from the FDA, so
  the line names no brand.
- **Whether a deadly dose of staphylococcal enterotoxin B is published anywhere.** Figures for inhaled
  doses in people are quoted in military handbooks this reader could not open; the cell is left empty.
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
- https://chemm.hhs.gov/phosgene.htm, https://chemm.hhs.gov/countermeasure_pralidoxime.htm and
  https://chemm.nlm.nih.gov/countermeasure_pralidoxime.htm: 404 and an unknown host. Hoped for: CHEMM's own
  words on phosgene and on pralidoxime with carbamates.
- https://www.tga.gov.au/resources/artg/74899: no answer in 30 seconds, and https://www.seqirus.com.au/products:
  timed out. Hoped for: the antivenom's register entry and the maker's own list (healthdirect was used).
- https://ods.od.nih.gov/factsheets/Omega3FattyAcids-Consumer/: 403. Hoped for: the NIH's own page on ALA
  against EPA and DHA (MedlinePlus was used).
- https://www.poison.org/articles/mushroom-poisoning and its death cap article: 404. Hoped for: a poison
  centre's words on amatoxin.
- The ANZCOR marine envenomation guideline PDFs: 404 to this reader. Hoped for: the Australian
  resuscitation council's own jellyfish steps (healthdirect, which cites them, was used).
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
- The poisons table's Treatment column now mixes first aid with hospital treatment, because a reader who
  meets a snake bite or a jellyfish sting needs the first aid in front of them. Its hint says which is
  which.
- Where a drug's benefit is disputed (dapsone for a brown recluse bite, ascorbic acid for chromium), the
  line drops the drug rather than arguing it out in a game table.
- Bitter cassava now carries FSANZ's day counts. Whether a person can do six days of soaking and four of
  fermenting is theirs to judge; the line says plainly that cooking alone is not reliable.
- The Chinese, and every later translation, has to follow the new English, the Treatment hint included.

**This is not medical or safety advice.** For a real poisoning, burn, wound or illness, call your local
emergency number, poison centre or doctor.
