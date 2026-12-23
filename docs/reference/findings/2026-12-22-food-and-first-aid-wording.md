# The kitchen, garden and first-aid words, checked line by line

**Researched 2026-12-22.** The question: are the short descriptions of food, plants, medicines and
first aid that HumanityOS shows (in its recipes, plants, items, chemistry and medical data) true and
complete enough that a person who follows them in a real kitchen or garden is safe?

The list came from the people translating the app into Chinese. They wrote down 25 lines that looked
wrong or unfinished to them: doubts from their own knowledge, not facts. Each was checked here at an
official source, and the English corrected where it needed it. The other lines of the same kind were
then looked at for the same gap.

**This is not medical advice, and nobody who wrote it is a doctor.** It records what official sources
said on the day they were read.

**How the pages were read.** Every page below was read on 2026-12-22, after its site's robots.txt.
The page itself was read, not a search result. CDC and FDA pages refuse `curl` and were read through a
fetching tool whose model quotes the page, so spot-check their wording in a browser. Each source is
quoted briefly, with its own date where the page gives one. A second reader (a separate AI pass, told
to refute the new lines and to find its own sources) then checked the changed lines, twice; what it
caught is in its own section.

**Reused, not researched again:**
[`2026-11-21-cooking-safety-facts.md`](2026-11-21-cooking-safety-facts.md) (the FDA's bean rule, the
CDC's safe temperatures) and
[`2026-11-21-preserving-safety-facts.md`](2026-11-21-preserving-safety-facts.md) (the USDA's tested
canning times, drying at 60 C).

## Short answer

- **All 25 doubts led to a change.** Twenty-three were right. Two were half right: number 12, because
  bitter lupin can be made safe by soaking but not reliably at home, and number 24, because burns are
  not stitched but bites sometimes are.
- **The worst were missing steps, not wrong ones.** The danger was in what was left out: that potatoes
  are peeled before canning, that a canner needs more pressure higher up, that a slow cooker does not
  make kidney beans safe, that green beans and lima beans are cooked too, who must never eat fava
  beans, that St John's wort weakens other medicines, that comfrey stays off broken skin.
- **One reason was wrong.** Taro was said to need cooking "to break down calcium oxalate". Hong Kong's
  Centre for Food Safety says those crystals resist heat. Cooking edible taro does work, for another
  reason, and it does not make wild taro safe.
- **One line outside the list was wrong the dangerous way.** Boric acid was called a mild antiseptic.
  MedlinePlus says people who were treated with it on wounds got sick and some died.

## Findings: the 25 doubts, in the list's order

"Said" is the line before, "Now" the line since. The CSV files are split on commas, so their lines use
dashes and semicolons where a comma would go.

### A. The ones that could hurt somebody

**1. Canned potatoes** (`data/recipes.csv`, `can_potatoes`). Right: the peeling, the headspace and the
low-acid warning were missing. NCHFP, "Potatoes, White: Cubed or Whole",
https://nchfp.uga.edu/how/can/canning-vegetables-and-vegetable-products/potatoes-white-cubed-or-whole/
(no page date; adapted from the USDA guide, revised 2015): "Wash and peel potatoes." It also gives 1
inch of headspace, 35 minutes for pints, 10 lb on a weighted gauge up to 1,000 ft and 15 lb above, or
11, 12, 13 and 14 lb on a dial gauge up to 2,000, 4,000, 6,000 and 8,000 ft.

- Said: "Half-inch potato cubes boiled 2 minutes in a pint jar under fresh boiling water; a
  pressure canner vented 10 minutes then 35 minutes at 10 lb (weighted gauge at 0-1000 ft; USDA
  guide via NCHFP)"
- Now: "Washed and peeled potatoes in 1/2 inch (1.3 cm) cubes boiled 2 minutes then packed hot in
  a pint (473 mL) jar and covered with fresh boiling water with 1 inch (2.5 cm) headspace; a
  pressure canner vented 10 minutes then 35 minutes at 10 lb (69 kPa) on a weighted gauge up to 1000
  ft (300 m) or 15 lb (103 kPa) higher up; a dial gauge needs 11 lb (76 kPa) up to 2000 ft (600 m)
  rising to 14 lb (97 kPa) at 8000 ft (2400 m) (USDA guide via NCHFP). Low-acid food: never a
  boiling-water canner (CDC)"

**2. Canned applesauce and carrots** (`can_applesauce`, `can_carrots`). Right: neither said that
higher places need more. NCHFP, "Selecting the Correct Processing Time",
https://nchfp.uga.edu/how/can/general-information/selecting-the-correct-processing-time/ (no page
date): "The food may spoil if you fail to add process time for lower boiling-water temperatures at
elevations above 1,000 feet". The applesauce page
(https://nchfp.uga.edu/how/can/canning-fruits-and-fruit-products/applesauce/) gives pints 15 minutes up
to 1,000 ft, 20 up to 6,000 and 25 above, for apples that are washed, peeled and cored. The carrots
page (https://nchfp.uga.edu/how/can/canning-vegetables-and-vegetable-products/carrots-sliced-or-diced/)
has them washed, peeled and washed again, with the same pressures as potatoes.

- Said, applesauce: "Hot applesauce in a pint jar with 1/2 inch headspace; 15 minutes in a
  boiling-water canner at 0-1000 ft (USDA guide via NCHFP): apples are an acid food"
- Now, applesauce: "Apples washed and peeled and cored then cooked to a sauce and brought to a
  boil; fill it hot into a pint (473 mL) jar with 1/2 inch (1.3 cm) headspace; a boiling-water
  canner for 15 minutes up to 1000 ft (300 m) or 20 minutes up to 6000 ft (1800 m) or 25 minutes
  above that (USDA guide via NCHFP). Apples are an acid food"
- Said, carrots: "Sliced carrots in a pint jar with 1 inch headspace; a pressure canner vented 10
  minutes then 25 minutes at 10 lb (weighted gauge at 0-1000 ft; USDA guide via NCHFP). Low-acid
  food: never a boiling-water canner (CDC)"
- Now, carrots: "Washed and peeled carrots sliced into a pint (473 mL) jar then covered with
  boiling water with 1 inch (2.5 cm) headspace; a pressure canner vented 10 minutes then 25 minutes
  at 10 lb (69 kPa) on a weighted gauge up to 1000 ft (300 m) or 15 lb (103 kPa) higher up; a dial
  gauge needs 11 lb (76 kPa) up to 2000 ft (600 m) rising to 14 lb (97 kPa) at 8000 ft (2400 m)
  (USDA guide via NCHFP). Low-acid food: never a boiling-water canner (CDC)"

**3. Kidney beans** (`data/plants.csv`, `kidney_bean`). Right: it said "boiled hard" and no more. FDA,
"Bad Bug Book", second edition, 2012, https://www.fda.gov/media/83271/download: "Slow cookers should
not be used to cook these beans". It gives a soak of at least 5 hours, the water poured away, then at
least 30 minutes' boiling in fresh water; four or five raw beans can make a person ill.

- Said: "Large red dry bean of the common bean family - bush habit left on the plant until the
  pods rattle and the seed must be boiled hard before eating"
- Now: "Large red dry bean of the common bean family - bush habit left on the plant until the pods
  rattle - poisonous raw or half cooked: soak it 5 hours or more and pour the water away then boil
  it 30 minutes in fresh water - a slow cooker alone is not hot enough"

**4. The other common beans** (`bean`, `pinto_bean`, `navy_bean`, `runner_bean`, `tepary_bean`).
Right: none said they must be cooked. The FDA page above says the toxin "is found in many species of
beans", and WHO, "Natural toxins in food", 2 October 2023,
https://www.who.int/news-room/fact-sheets/detail/natural-toxins-in-food, says the same. For pods, BfR
(Germany's food safety institute), "Only enjoy cooked beans", 19 July 2021,
https://www.bfr.bund.de/en/press-release/only-enjoy-cooked-beans/: "beans cannot be eaten raw"; it adds
that gentle steaming is not enough. No official time for boiling green pods was found, so the lines say
"until soft".

- Said, `bean`: "Protein-rich legume - nitrogen-fixing companion plant"
- Now, `bean`: "Protein-rich legume - nitrogen-fixing companion plant - never eat pods or beans
  raw: boil fresh ones until soft and soak dry ones 5 hours or more then boil them 30 minutes in
  fresh water"
- Said, `runner_bean`: "Climbing scarlet runner that keeps setting pods in cool summers where
  common beans stall - regrows from tubers where winters are mild"
- Now, `runner_bean`: "Climbing scarlet runner that keeps setting pods in cool summers where
  common beans stall - regrows from tubers where winters are mild - never eat pods or beans raw:
  boil pods until soft and soak dry beans 5 hours or more then boil them 30 minutes in fresh water"
- Now, added at the end of `pinto_bean`, `navy_bean` and `tepary_bean`: "never eat it raw: soak it
  5 hours or more then boil it 30 minutes in fresh water because a slow cooker alone is not hot
  enough"

**5. Lima beans** (`lima_bean`). Right. NC State Extension, "Phaseolus lunatus" (undated),
https://plants.ces.ncsu.edu/plants/phaseolus-lunatus/: "Toxic, may be fatal if eaten raw." It names
hydrocyanic acid, says thorough cooking destroys it, and soaks the ripe seed for 12 hours. Hong Kong's
Centre for Food Safety, February 2008,
https://www.cfs.gov.hk/english/multimedia/multimedia_pub/multimedia_pub_fsf_19_01.html, lists lima
beans with cassava among plants that make cyanide. The 30 minutes is the FDA's bean rule, kept because
many beans carry lectins; "plenty of" water is our own reading.

- Said: "Butter bean wanting warmer soil than common beans - pods stop setting when nights stay
  above twenty-four Celsius"
- Now: "Butter bean wanting warmer soil than common beans - pods stop setting when nights stay
  above twenty-four Celsius - raw beans can release cyanide: soak dry ones 12 hours and pour the
  water away then boil them at least 30 minutes in plenty of fresh water until soft"

**6. Elderberries** (`elderberry`). Right: the unripe berries and the roots were missing, and how to
cook the ripe ones. University of Minnesota Extension, June 2026,
https://extension.umn.edu/cottage-food-connection/elderberries-safe-way: "Boil the elderberries for at
least 10 minutes." NCCIH, November 2024, https://www.nccih.nih.gov/health/elderberry, names raw or
unripe berries, leaves and stem as sources of cyanide. Penn State Extension, February 2025,
https://extension.psu.edu/elderberry-in-the-garden-and-the-kitchen, adds the twigs and roots, takes
only deep purple berries, and warns against red ones. A CDC report of 1984,
https://www.cdc.gov/mmwr/preview/mmwrhtml/00000311.htm, counts fresh flowers with the leaves and
roots, which is why the flowers are cooked too.

- Said: "Fast suckering shrub of damp ground cropping heavily by its third year - berries and
  flowers must be cooked and the raw stems and leaves are toxic"
- Now: "Fast suckering shrub of damp ground cropping heavily by its third year - pick only ripe
  dark purple berries off every stem and never red ones and boil them 10 minutes before eating and
  cook the flowers too - the leaves and stems and roots and unripe berries are poisonous"

**7. Fava beans** (`fava_bean`, and `legume_fava_bean_0` in `data/items.csv`). Right. MedlinePlus,
"Glucose-6-phosphate dehydrogenase deficiency", reviewed 13 April 2026,
https://medlineplus.gov/ency/article/000528.htm: "People with G6PD deficiency must strictly avoid
things that can trigger an episode." It names fava beans. The Singapore Food Agency, 29 August 2023,
https://www.sfa.gov.sg/food-safety-tips/food-risk-concerns/risk-at-a-glance/the-arch-enemy-of-g6pd-deficient-individuals-fava-beans,
says cooking does not remove the cause. The FDA (finding 3) adds that broad beans hold 5 to 10% of a
red kidney bean's toxin, so everyone else still boils them.

- Said, the plant: "Cold-hardy broad bean that grows in cool weather other beans refuse - a heavy
  nitrogen fixer"
- Now, the plant: "Cold-hardy broad bean that grows in cool weather other beans refuse - a heavy
  nitrogen fixer - never for anyone with G6PD deficiency (favism) because it can destroy their red
  blood cells and cooking does not help - everyone else boils it until soft"
- Now, the item: "Dry fava beans shelled and dried for storage: never for anyone with G6PD
  deficiency (favism); everyone else soaks then boils them until soft"

**8. Oral rehydration salts** (`ors_sachet_0`, `mix_ors`, `data/medical/treatments.ron`,
`data/medical/illnesses.ron`). Right: packets differ. The WHO's essential medicines list,
https://list.essentialmeds.org/medicines/540 (undated): "Powder for dilution in 200 mL, 500 mL, 1 L".
The danger of too little water, too much sodium in the blood, is in the WHO report that the how-to
`data/how_to/health/mix_ors_packet.json` already quotes. The game's own sachet is the one-litre one, so
the litre stays, beside the rule.

- Said, the sachet: "One sachet of oral rehydration salts: dissolve it in one litre of clean
  drinking water"
- Now, the sachet: "One sachet of oral rehydration salts for one litre of clean drinking water:
  other packets differ so always use exactly the amount of water the packet says"
- Now, the recipe: "Dissolve one whole sachet of oral rehydration salts in exactly the amount of
  clean drinking water its packet says (one litre for this one); too little water makes the drink
  dangerously salty; throw away what is left after 24 hours or sooner if the packet says so"

**9. Dry beans, lentils and chickpeas together** (`data/food_system.ron`, `legumes_dry`). Right. EFSA,
"Lectins in food: undercooked beans pose health risk", 28 January 2026,
https://www.efsa.europa.eu/en/news/lectins-food-undercooked-beans-pose-health-risk-says-efsa: "it is
advisable to cook them until they become soft". It soaks pulses 6 to 12 hours, changes the water, and
boils them at least half an hour. The line keeps the FDA's 5 hours as the least. `legumes_cooked` said
"Safe once they have boiled long enough" without a time, and was fixed with it.

- Said: "Dry beans, lentils, chickpeas and other pulses. Keep for a year or more, but must be
  soaked and cooked."
- Now: "Dry beans, lentils, chickpeas and other pulses. They keep for a year or more. Never eat
  them raw: soak them at least 5 hours, pour that water away, then boil them in fresh water for at
  least 30 minutes. A slow cooker alone is not hot enough. Boiling does not make bitter lupins safe,
  or fava beans safe for anyone with G6PD deficiency (favism)."

### B. Preparation, units and small slips

**10. Taro** (`taro`, `vegetable_taro_0`). Right, and the clearest wrong reason in the list. Hong
Kong's Centre for Food Safety, "Calcium Oxalate", September 2020,
https://www.cfs.gov.hk/english/multimedia/multimedia_pub/multimedia_pub_fsf_170_01.html: "Calcium
oxalate crystals cannot be dissolved in water and are heat resistant." Cooking edible taro works by
destroying enzymes that make the crystals sting, and does not make wild taro safe. The University of
Hawaii (Research Extension Series 114, January 1990,
https://www.ctahr.hawaii.edu/oc/freepubs/pdf/RES-114.pdf) finds the same sting in the corm and the
leaves, and calls its cause "not well understood". NC State Extension (undated,
https://plants.ces.ncsu.edu/plants/colocasia-esculenta/) names the oxalate, but its advice is the same:
boil for at least an hour. The sources disagree on the cause, so the line gives only the rule.

- Said: "Wetland aroid grown for starchy corms and edible leaves - must be cooked to break down
  calcium oxalate"
- Now: "Wetland aroid grown for starchy corms and edible leaves - raw taro burns the mouth and
  throat: boil corms and leaves until soft which can take an hour - never eat wild taro because
  cooking does not make it safe"

**11. Cassava** (`cassava` in `data/plants.csv` and `data/food_system.ron`, `vegetable_cassava_0`).
Right: "processed" told nobody what to do. FSANZ (Australia and New Zealand), updated 2 October 2025,
https://www.foodstandards.gov.au/consumer/prevention-of-foodborne-illness/cassava, on boiling,
steaming, baking or frying alone: "None of these are reliable". Hong Kong's Centre for Food Safety
(finding 5's page) says sweet cassava can be made safe by peeling and thorough cooking, and bitter
cassava needs more. FAO (1990, https://www.fao.org/4/t0207e/T0207E08.htm) warns that bitterness is not
a reliable sign of the cyanide, so the line treats an unknown root as bitter: our reading.

- Said: "Drought-hardy tropical shrub grown from stem cuttings for starchy storage roots - roots
  must be processed to drive off cyanide"
- Now: "Drought-hardy tropical shrub grown from stem cuttings for starchy storage roots - raw root
  and leaves release cyanide: peel sweet kinds and cut them small then soak and boil them until soft
  and pour the water away - bitter kinds or any you are not sure of need days of soaking or
  fermenting first and boiling alone does not make them safe"

**12. White lupin** (`lupin`, `legume_lupin_0`). Right about the peanut allergy, half right about
soaking. FDA, "Consumer Advice on Lupin", 4 January 2018,
https://www.fda.gov/food/food-additives-petitions/consumer-advice-lupin: "people with peanut allergies
are most at risk". The doubt said bitter lupin is eaten after long soaking in water. Industry does
that; BfR, 31 May 2017,
https://www.bfr.bund.de/en/press-release/lupin-seeds-health-impairments-possible-with-bitter-taste/,
found the poisonings came mostly from doing it badly at home, so the line does not suggest it.

- Said: "Cold-tolerant high-protein pulse for acid soil - only modern sweet cultivars are low
  enough in alkaloids to eat"
- Now: "Cold-tolerant high-protein pulse for acid soil - eat only seed sold as sweet: bitter seed
  is poisonous and soaking it at home is not a sure way to make it safe so never eat lupin that
  tastes bitter - can set off a dangerous reaction in people allergic to peanut"

**13. Mung beans** (`mung_bean`, `legume_mung_bean_0`). Right. FDA, "Selecting and Serving Produce
Safely", 5 March 2024,
https://www.fda.gov/food/buy-store-serve-safe-food/selecting-and-serving-produce-safely, says people
more easily hurt by food poisoning "should avoid eating raw" or lightly cooked sprouts, mung bean
among them.

- Said: "Fast warm-season pulse eaten dry or sprouted - short enough to catch a season between two
  cereals"
- Now: "Fast warm-season pulse eaten boiled or sprouted - short enough to catch a season between
  two cereals - cook the sprouts through because raw ones can carry harmful germs and are not for
  children or pregnant women or older people or anyone with weak immunity"

**14. Potatoes** (`potato`, `vegetable_potato_0`). Right. MedlinePlus, reviewed 29 January 2026,
https://medlineplus.gov/ency/article/002875.htm: "Never eat potatoes that are spoiled or green below
the skin." It allows a potato that is not green once every sprout is off. Poison Control, March 2024,
https://www.poison.org/articles/are-green-potatoes-safe-to-eat-191, says to throw either kind away, and
that cooking does not remove the poison. The line takes the stricter one. NC State Extension
(undated, https://plants.ces.ncsu.edu/plants/solanum-tuberosum/) lists the leaves and fruits as
poisonous.

- Said: "Starchy tuber - planted from seed potatoes in hilled rows"
- Now: "Starchy tuber - planted from seed potatoes in hilled rows - never eat potatoes that are
  green or sprouting because cooking does not destroy the poison and never eat the leaves or
  berries"

**15. Jerky** (`cook_jerky`). Right: 160 F had no Celsius. 160 F is 71 C, and 165 F, for poultry, is
74 C (settled in the 2026-11-21 findings). The drying heat was missing as well: NCHFP, "Jerky",
https://nchfp.uga.edu/how/dry/jerky/ (undated), preheats to 140 F.

- Said: "Slice lean meat thin and season it; heat to 160 F then dry (USDA FSIS)"
- Now: "Slice lean meat thin and season it; heat it to 160 F (71 C) and poultry to 165 F (74 C)
  then dry it at 140 F (60 C) (USDA FSIS; CDC; NCHFP)"

**16. Inches, feet and pounds of pressure.** Right. Metric now stands beside each: 1/8 inch 3 mm, 1/4
inch 6 mm, 1/2 inch 1.3 cm, 1 inch 2.5 cm; 10 lb per square inch 69 kPa, 11 lb 76, 14 lb 97, 15 lb
103. Heights are rounded down, the safe side: 1,000 ft is 305 m, written 300; 6,000 ft is 1,829 m,
written 1,800. A US pint is 473 mL and is written so because a British pint is 568 mL, and the tested
times are for the smaller jar.

**17. The jar seals and boiled water how-tos.** Right. `data/how_to/food/test_jar_seals.json` now says
"1 minute more for each 1,000 feet (300 m) higher"; `data/how_to/water/boil_water_safe.json` says "1
teaspoon (5 ml)" and "1 quart (4 cups, about 950 ml)". Both how-tos can kill if they are wrong, and
their review is tied to their exact text, so the second reader read the changed step of each against
the CDC pages it cites and passed both; the review block says so and carries the new hash. Both stay
"sourced" until a person has read them, as before.

**18. Nuts and water** (`nuts_seeds`, `water` in `data/food_system.ron`). Right on both. The app's own
figures give nuts 607 kcal per 100 g and oil 902. MedlinePlus, "Water in diet", reviewed 9 July 2025,
https://medlineplus.gov/ency/article/002471.htm: "Without consuming water, most people would die in
three to seven days."

- Said, nuts: "Peanuts, walnuts, hazelnuts, sunflower and sesame seeds. The most energy-dense
  plant food there is."
- Now, nuts: "Peanuts, walnuts, hazelnuts, sunflower and sesame seeds. Among the most energy-dense
  plant foods there are, though pure oil holds more."
- Said, water: "Clean drinking water. No calories, and the one thing nobody lives three days
  without."
- Now, water: "Clean drinking water. No calories, and with none at all most people would die in
  three to seven days."

### C. Medicine plants

**19. St John's wort** (`st_johns_wort`, and its note in `data/towers/aeroponic_configs.ron`). Right.
NCCIH, May 2025, https://www.nccih.nih.gov/health/st-johns-wort: "can weaken the effects of many
medicines". It names birth control pills, warfarin and HIV medicines, and warns of serious reactions
with some antidepressants.

- Said: "Perennial herb with yellow flowers used for mood support"
- Now: "Perennial herb with yellow flowers traditionally used for low mood - it weakens many
  medicines including birth control pills and can react dangerously with antidepressants: ask a
  doctor or pharmacist first"
- Now, the tower's note: "Traditionally for mood. Weakens many medicines, birth control pills
  included: ask a doctor first."

**20. Comfrey** (`comfrey`, and its tower note). Right. European Medicines Agency herbal monograph on
comfrey root, 31 January 2024,
https://www.ema.europa.eu/en/documents/herbal-monograph/final-european-union-herbal-monograph-symphytum-officinale-l-radix_en.pdf:
"Not to be applied to broken or irritated skin." It is for adults only, 10 days at most, and not
recommended in pregnancy or breastfeeding. The agency's summary
(https://www.ema.europa.eu/en/medicines/herbal/symphyti-radix) says the plant's alkaloids are toxic to
the liver when swallowed. Those limits are for a made medicine, not for a leaf from the garden, whose
poison nobody has measured, so the line sends a person to a shop-bought cream: a judgement.

- Said: "Deep-rooted perennial producing nutrient-rich mulch"
- Now: "Deep-rooted perennial producing nutrient-rich mulch - never eat it or drink it as tea
  because it harms the liver - on the skin use a shop-bought cream and not the leaf: adults only and
  on unbroken skin and 10 days at most and not while pregnant or breastfeeding"
- Now, the tower's note: "For bruises, as a shop-bought cream and not the leaf: adults only,
  unbroken skin, 10 days at most, not in pregnancy. Never eat or drink it: it harms the liver."

### D. First aid and chemistry

**21. Activated charcoal** (`data/chemistry/compounds.csv`). Right. Poison Control, June 2024,
https://www.poison.org/articles/activated-charcoal: "Do not try to treat a poisoning with activated
charcoal at home."

- Said: "Highly porous carbon; water filtration; poison antidote; odor removal"
- Now: "Highly porous carbon; water filtration; odor removal; hospitals give it for some
  poisonings: never treat a poisoning with it at home but call poison control or an ambulance"

**22. Potassium permanganate** (`data/chemistry/compounds.csv`). Right. NHS Specialist Pharmacy
Service, 4 April 2025,
https://sps.nhs.uk/articles/using-potassium-permanganate-for-skin-conditions-or-wound-care/, gives 1 in
10,000 as the strength for skin, warns of burns from the concentrated solution under the heading "Risk
of death or serious harm", and sends anyone who has swallowed any amount urgently to hospital. Guy's
and St Thomas' hospital, July 2026,
https://www.guysandstthomas.nhs.uk/health-information/potassium-permanganate-soaks: "Potassium
permanganate can be extremely harmful if swallowed."

- Said: "Purple oxidizer; water treatment; wound antiseptic; fire starter"
- Now: "Purple oxidizer; water treatment; fire starter; burns skin and eyes unless very dilute;
  only a doctor should prescribe it for skin as a 1 in 10000 soak; can kill if swallowed: call an
  ambulance at once"

**23. An infected wound** (`data/medical/wounds.ron`; `data/status_effects.csv`). Right: the burn and
fracture lines say what to do in life, and this one did not. NHS, "Cuts and grazes", 2 April 2026,
https://www.nhs.uk/conditions/cuts-and-grazes/, asks for an urgent appointment when "a cut is swollen,
red and getting more painful or pus is coming out of it". The ambulance signs are the NHS's for
sepsis, 14 May 2026, https://www.nhs.uk/conditions/sepsis/.

- Said: "Antibiotics end it. You do not heal while it lasts."
- Now: "Antibiotics end it. You do not heal while it lasts. In life, see a doctor urgently, and
  call an ambulance for confusion, very fast breathing, or pale, blue or blotchy skin: that can be
  sepsis (NHS)."

**24. The advanced medical kit** (`data/medical/treatments.ron`). Half right. Burns are not stitched.
Bites sometimes are: NHS, "Animal and human bites", 27 October 2025,
https://www.nhs.uk/conditions/animal-and-human-bites/: "close the wound with stitches, sticky strips or
special glue, or leave it open to heal". The line covers every injury the kit treats, so it no longer
says all of them are closed.

- Said: "You close and dress your wounds with the kit's sutures and sterile dressings."
- Now: "You clean and dress your injuries from the advanced kit, with stitches only where a cut
  needs them."

**25. Hydrogen sulfide** (`data/chemistry/gases.csv`, `data/chemistry/compounds.csv`). Right: that it
kills was missing. OSHA fact sheet, October 2005,
https://www.osha.gov/sites/default/files/publications/hydrogen_sulfide_fact.pdf: "Effects can occur
within a few breaths, and possibly a single breath." It also says not to rely on smell, and never to
attempt a rescue without breathing gear and training. OSHA's hazards page (undated),
https://www.osha.gov/hydrogen-sulfide/hazards, puts the loss of smell at about 100 parts per million.

- Said, the gas: "Deadens smell sense at high concentration; produced by decomposition"
- Now, the gas: "Can kill within a few breaths at high concentration; smells of rotten eggs but
  numbs the sense of smell so no smell does not mean safe; get out and call for help and never go in
  after someone without breathing gear and training; produced by decomposition"
- Now, the compound: "Rotten egg smell that fades as it numbs the nose; can kill within a few
  breaths; produced by decomposition; sewer gas"

## Findings: other lines with the same gap

**26. Other seeds that must be cooked**: `soybean`, `lentil`, `chickpea`, `cowpea`, `pigeon_pea` and
`bambara_groundnut`, their items, the `legumes_fresh` food class and four notes on the food tower.
EFSA's advice in finding 9 is for pulses in general. For soya, Hong Kong's Centre for Food Safety, Food
Safety Bulletin, first issue of 2015,
https://www.cfs.gov.hk/english/multimedia/multimedia_pub/multimedia_pub_fsb_201501.html: "Cook the
beans thoroughly at boiling temperature after soaking them well in water." The recipe `cook_beans` was
right already and now rules out the slow cooker too. The food class `starchy_vegetables` said "usually
cooked before eating" of a list with taro in it; it now says to cook them.

**27. Bamboo shoots** (`bamboo`). FSANZ (finding 11's page) slices them thin, boils them 8 to 10
minutes in lightly salted water, and says "Discard the cooking water after use."

**28. Shiitake** (`shiitake`, `vegetable_shiitake_0`). BfR, 23 June 2004 (in German),
https://www.bfr.bund.de/cm/343/gesundheitliches_risiko_von_shiitake_pilzen.pdf, reports a striped rash
after eating them and the advice to eat only well-cooked ones. It also says the rash has followed
cooked ones, so the line does not promise that cooking prevents it.

**29. Parts that are not food.** Tomato leaves and stems: Singapore Food Agency, 4 April 2023,
https://www.sfa.gov.sg/food-safety-tips/food-risk-concerns/risk-at-a-glance/tomatoes: "Avoid consuming
tomato leaves and stems". Aubergine (`eggplant`) leaves, flowers, stems and roots, and asparagus
berries: NC State Extension (undated), https://plants.ces.ncsu.edu/plants/solanum-melongena/ and
https://plants.ces.ncsu.edu/plants/asparagus-officinalis/. Acorns (`oak`): the same,
https://plants.ces.ncsu.edu/plants/quercus-alba/, "edible after tannins are leached or boiled out". The
stones of peach, cherry and plum: Poison Control, April 2024,
https://www.poison.org/articles/i-swallowed-a-cherry-pit-184: "Do not chew or crush stone fruit pits".
Swallowing one whole by accident is generally harmless, so the line says crush or chew. Apple seeds
were left alone: the FDA, 26 September 2024,
https://www.fda.gov/food/chemical-contaminants-metals-pesticides-food/natural-toxins-food, says it
takes a large amount.

**30. Drying and home-canned jars.** `dry_apples` left out the dip in its own source. Colorado State
University Extension, "Drying Fruits", reviewed August 2025,
https://extension.colostate.edu/resource/drying-fruits/, soaks slices 10 minutes in equal parts lemon
juice and cold water, and says such a dip "enhances the destruction of potentially harmful bacteria
during drying". `cook_dried_meat` gained its Celsius and its drying heat with finding 15. The jars
`canned_carrots_0` and `canned_potatoes_0` now carry the CDC's rule from the jar seals how-to: throw
away a jar with any bad sign untasted, and boil the rest before eating.

**31. The other medicine plants**, all from NCCIH: echinacea (November 2024,
https://www.nccih.nih.gov/health/echinacea), allergic reactions "may be severe"; aloe (February 2025,
https://www.nccih.nih.gov/health/aloe-vera), the latex causes cramps and leaf extracts have been linked
to hepatitis; Asian ginseng (February 2025, https://www.nccih.nih.gov/health/asian-ginseng), may lower
blood sugar, clash with medicines and be unsafe in pregnancy; valerian (May 2025,
https://www.nccih.nih.gov/health/valerian), not with alcohol or sedatives; feverfew (February 2025,
https://www.nccih.nih.gov/health/feverfew), not in pregnancy, and stopped 2 weeks before surgery; tea
tree oil (April 2025, https://www.nccih.nih.gov/health/tea-tree-oil), "should not be swallowed".
Calendula was said to have "skin-healing properties"; the European Medicines Agency (undated,
https://www.ema.europa.eu/en/medicines/herbal/calendulae-flos) rests that on traditional use only, and
rules it out for people allergic to the daisy family. `witch_hazel` makes no health claim and was left.

**32. The other first-aid lines in `wounds.ron` and `illnesses.ron`.** Bleeding: the NHS page in
finding 23 calls an ambulance for a cut that spurts or will not stop. Bites: MedlinePlus, 14 October
2025, https://medlineplus.gov/ency/patientinstructions/000734.htm: "See your provider within 24 hours
for any bite that breaks the skin." It says at once for a wild or stray animal. CDC, "Rabies
Prevention", 1 July 2025, https://www.cdc.gov/rabies/prevention/index.html, washes a bite with soap and
water for 15 minutes; NHS, "Rabies", 3 August 2026, https://www.nhs.uk/conditions/rabies/, says to get
help immediately after any animal bite abroad, where rabies is found. Burns: NHS, 31 March 2026,
https://www.nhs.uk/conditions/burns-and-scalds/, sends a person to hospital for a burn that is very
large or deep, on the face, genitals or bottom, or from a chemical or electricity; the deep-burn line
had implied that a small deep one could wait. Food poisoning: CDC, 24 November 2025,
https://www.cdc.gov/food-safety/signs-symptoms/index.html, lists the signs that need a doctor; the
signs of botulism are from the 2026-11-21 preserving finding.

**33. Two more chemicals, two poisons and a poultice.** `boric_acid`: MedlinePlus,
https://medlineplus.gov/ency/article/002485.htm, on its old use on wounds: "People who repeatedly
received such treatment got sick, and some died." `potassium_iodide`: CDC, 30 January 2025,
https://www.cdc.gov/radiation-emergencies/treatment/potassium-iodide.html: "KI protects only the
thyroid." Two poisons in `data/chemistry/toxins.csv` list activated charcoal as treatment; both now say
"in hospital only". `poultice_0` was laid "on a wound or swelling"; after finding 20 it is laid on a
bruise or swelling, never on broken skin.

**34. Two guides.** `docs/user/skills/water_chemistry.md` quoted the old charcoal line.
`docs/user/skills/how_your_body_works.md` said "four sachets of Oral Rehydration Salts to mix into a
litre of water", which can be read as all four in one litre; it now says one whole sachet to each.

## Added the same evening: the first quests' water steps

The Chinese translators' second reader found one more line that could hurt somebody. The "Water
Independence" quests (`data/onboarding/quests.json`) said "Make any water safe to drink" and named a
hand-built sand-and-charcoal filter beside boiling, as if either would do.

- **The EPA** ([Emergency Disinfection of Drinking Water](https://www.epa.gov/ground-water-and-drinking-water/emergency-disinfection-drinking-water),
  last updated 24 February 2026, read 2026-12-22): "boiling or disinfection will not destroy other
  contaminants, such as heavy metals, salts, and most other chemicals." It has cloudy water settled and
  strained through a cloth first, then boiled: the straining is never the treatment.
- **The CDC** refused the fetch this time. Its rule that water with fuel or toxic chemicals in it cannot be
  made safe by boiling, and that small-pored filters still let viruses through, is quoted in the Library's
  Making Water Safe to Drink.

Changed: the step's title and text (boil after any homemade filter; what ceramic and camping filters miss;
another source where there may be fuel or chemicals). Three neighbours were corrected with it: "the safest
water is water you can collect, filter, and store yourself" is now the water "you can count on most"; the
rainwater step says roof water is for plants and washing, as the Library's guide does; and the storage step
no longer says any clean container will do. No official page about a homemade sand-and-charcoal filter was
found today: "germs still get through" rests on the pore sizes in the Library's guide.

## What the second reader changed

It was given the new lines without these sources and told to refute them, then given the corrected
lines once more. It passed both how-tos and most lines, and caught real gaps in the first draft, each
then checked at a source before it was merged: a dial gauge needs more than 10 lb (findings 1 and 2);
"boil 10 minutes" could be read as a way to rescue a bad jar (30); rabies cannot wait 24 hours, and a
pet may not be vaccinated (32); an unknown cassava root (11); boiling does not make bitter lupin or
fava beans safe for everyone, though the shared line for dry beans said so (9); comfrey's age and
pregnancy limits, and that they are not for a home poultice (20); red elderberries (6); wild taro (10);
small deep burns (32); and the apple dip (30).

Not taken: that charcoal should leave the vomitoxin row of `toxins.csv` altogether. That was from its
own knowledge, and no source either way was read, so the row keeps it, in hospital only. It also
offered a second boiling for taro leaves; the hour's boiling covers them.

## Still unknown, and what would settle it

- **How long to boil green bean pods.** BfR says to cook them properly and gives no minutes. A national
  food agency's cooking instruction for fresh green beans would settle it.
- **How long to boil lima beans for the cyanide alone.** Oregon State University Extension has a page on
  exactly this; its robots.txt bars automated readers, so a person would have to read it.
- **Why raw taro stings.** Hong Kong, Hawaii and North Carolina give three accounts. The advice is the
  same in all of them, so this does not change what a person should do.
- **A 500 mL jar.** The tested times are for a US pint of 473 mL. No source read here says they hold for
  the slightly larger 500 mL jar sold in much of the world. A national canning guide in metric would
  settle it.
- **Whether charcoal is used for vomitoxin or imidacloprid poisoning.** A poison centre's clinical
  guide would settle it.

## Sources not reached

- https://extension.oregonstate.edu/ask-extension/featured/there-cyanide-lima-beans: robots.txt bars
  automated readers. Hoped for: boiling times for lima beans.
- https://www.fsis.usda.gov/food-safety/safe-food-handling-and-preparation/meat-fish/jerky: 403. Hoped
  for: the drying temperature in the FSIS's own words (NCHFP was used).
- https://medicalguidelines.msf.org/: bars this reader by name. Hoped for: which wounds not to close.
- https://www.bad.org.uk/: bars all automated readers. Hoped for: the dermatologists' leaflet on
  potassium permanganate.
- https://www.england.nhs.uk/: an empty answer. Hoped for: the April 2022 safety alert on swallowed
  permanganate (the NHS pharmacy page describes it).
- https://www.anses.fr/en/content/anses-and-dgccrf-reiterate-importance-cooking-shiitake-mushrooms-thoroughly-eating-avoid:
  a browser check. Hoped for: newer shiitake advice than BfR's of 2004.
- https://www.mpi.govt.nz/dmsdocument/54547/direct: a browser check. Hoped for: cyanide in lima beans.
- https://www.ncbi.nlm.nih.gov/books/NBK548370/: a browser check. Hoped for: LiverTox on comfrey.
- https://hero.epa.gov/, https://rehydrate.org/ and https://webarchive.library.unt.edu/: robots.txt.
  Hoped for: older papers on taro and on rehydration.

## What it means for the project

**Certain** (the sources say it): every quoted fact above, the canning times, pressures and
temperatures, and the unit conversions. No recipe input, output, amount, id or price changed; only
words did.

**Judgement calls:**

- Where two official sources differ, the line takes the stricter: potatoes (14), beans (3 and 9), and
  the leaves, stems and roots of the elder (6).
- An unknown cassava root is treated as bitter, and comfrey on the skin means a shop-bought cream.
- The game's lines now say what to do in life, often in the words "see a doctor" or "call an
  ambulance". They name no phone number, because the number differs by country.
- The two how-tos stay "sourced" and not "verified". They need a person to read them.
- The Chinese, and every later translation, has to follow the new English.

**This is not medical advice.** For a real poisoning, wound or illness, call your local emergency
number, poison centre or doctor.
