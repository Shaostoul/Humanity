# Body armor, helmets and shields: the sources and the scale (read 2026-12-08)

**Research date: 2026-12-08** (Pacific). This file backs the block headed
`# --- Body armor, helmets and shields (2026-12-08) ---` at the end of `data/items.csv` (99 items) and
`data/equipment.csv` (95 rows: 92 for the new items, plus the first stat rows for three items that
already existed, `shield_round_0`, `shield_tower_0` and `hazmat_suit_0`).

How each source was used is marked on its line: **read** = the page itself was fetched and read that
day; **search** = the fact came from that day's web search results, which quote the page, without the
page being opened; **ref** = a standard reference named for the reader, not re-read that day. The Met
Museum's armor essay could not be read (it answered HTTP 429, too many requests), so nothing rests on
it. robots.txt: en.wikipedia.org, nij.ojp.gov, mdpi.com and raw.githubusercontent.com were the only
sites fetched; Wikipedia allows its `/wiki/` pages, and the others were read once each as a browser
would.

## How the game uses these numbers

- `armor_*` (0 to 1) is a share of that damage type taken away: CombatSystem multiplies a hit by
  `1.0 - resistance` (`crates/humanity-systems/src/combat/mod.rs`). Every worn item's values are summed
  per type and capped at 0.85 (`EquipmentRegistry::armor_from_worn`, rebuilt each frame in
  `src/engine/frame_settles.rs`). There are no hit locations: a helmet's value protects the whole body.
- `clo` is added to the everyday outfit's 0.61 clo by the body heat model; garment values are summed.
- One item per slot. A worn item's mass counts toward nothing (only what is in the pack is weighed).

## The kinetic scale used

Anchored on the rows that already existed (marked *existing*), ordered by real protection against
the blows, cuts, thrusts, bites, fragments and bullets the single kinetic channel stands for. Because
the cap is 0.85, any strong helmet plus any strong body armor reaches the cap; the scale matters most
for light and mixed kits.

| kinetic | what sits there |
|---|---|
| 0.02 to 0.05 | everyday jackets and coveralls (*existing* 0.02 to 0.05); plate carrier with no plates 0.03; encapsulating chemical suit 0.02; turnout coat and trousers 0.05 |
| 0.08 to 0.10 | arming doublet, leather jerkin, padded arming cap, bump cap, buckler; cut-resistant and firefighter gloves 0.10, level with work gloves (*existing* 0.10), since each resists cuts at least as well as work leather |
| 0.12 to 0.16 | mail mittens and riot gloves 0.12 (mail stops cuts that leather does not; riot gloves add knuckle guards), hardened leather cap, riot leg guards, suneate, bronze and plate greaves, plate gauntlets, plate sabatons, firefighter boots, bicycle helmet, buff coat (cuts only), Plains rawhide shield; steel-toe work boots (*existing* 0.15) |
| 0.18 to 0.22 | gambeson, padded jack, quilted cotton, hardened leather cuirass, elk hide tunic, coir cuirass, linothorax, rawhide lamellar, mail coif, boar's tusk helmet, mail chausses, targe, dhal 0.20 (steel, so above the wood-and-leather targe of about its size at 0.18), isihlangu, wooden round shield, heater shield |
| 0.25 to 0.28 | hard hat (*existing* 0.25), firefighter helmet, riot helmet, riot body armor, riot shield, steel round shield, full-face motorcycle helmet, plate leg harness, kite shield |
| 0.30 to 0.35 | stab vest, soft armor IIA (0.30) and II (0.35), scale, mail haubergeon, mail hauberk, iron lamellar, bronze muscle cuirass, open helmets (montefortino, spangenhelm, nasal, spectacle, kettle hat, morion, the 1915, 1916 and 1941 steel helmets at 0.30 to 0.33), hoplon, scutum, bomb suit trousers |
| 0.36 to 0.44 | conical steppe, turban, imperial gallic, burgonet, lobster-tailed pot, kabuto, corinthian, barbute, sallet helmets; coat of plates, brigandine, lorica segmentata, laced plate cuirass, soft armor IIIA (0.40), mail and plate shirt, pavise and steel tower shield (0.40); great helm and visored bascinet 0.43, armet 0.44 |
| 0.45 | ballistic helmet (*existing* 0.45), bomb disposal helmet, ballistic shield. The closed medieval helmets sit just under the ballistic helmet, not above it: the one kinetic channel also stands for bullets and fragments, which the aramid helmet is built to stop and a 15th-century helmet was not |
| 0.50 to 0.55 | steel cuirass 0.50, proofed (shot-tested) cuirass 0.55, bomb suit jacket 0.55 |

Other channels: **thermal** follows the existing coats (0.10 to 0.35): padded textiles 0.15 to 0.20,
leather 0.10, metal 0 to 0.05, aramid soft armor 0.05; firefighting gear is the top (turnout coat
0.50, trousers 0.35, helmet 0.25, gloves and boots 0.15), bomb suit jacket 0.25. **chemical**: leather
0.05, turnout gear 0.10, the existing hazmat suit 0.50 (splash, not gas-tight), the Level A suit 0.80.
**radiation**: only the chemical suits, 0.05 and 0.10, for keeping radioactive dust off the skin; no
garment here stops gamma rays. **energy**: aramid 0.05, turnout coat 0.10, metal 0.

## clo

Values come from the ASHRAE garment table as copied in pythermalcomfort `clo_individual_garments`
(**read**, https://github.com/CenterForTheBuiltEnvironment/pythermalcomfort, file
`pythermalcomfort/utilities.py`), by the nearest garment, and are analogies, not measurements of armor:
gambeson and padded jack 0.48 ("Double-breasted coat (thick)": 0.48), arming doublet 0.36
("Single-breasted coat (thin)": 0.36), buff coat 0.44 ("Single-breasted coat (thick)": 0.44), sleeveless
leather, linen and soft armor vests 0.17 ("Sleeveless vest (thick)": 0.17), the chemical suits 0.49
("Coveralls": 0.49). Quilted cotton, elk hide and coir at 0.30 are ESTIMATES between those. The stiff
sleeveless torso pieces (hardened leather cuirass, rawhide lamellar, coat of plates, brigandine, the
empty plate carrier) are 0.10, the table's "Sleeveless vest (thin)": 0.1, since each is one thin layer
of leather, rawhide, nylon or plate-backed cloth around the trunk. Scale armour is 0.05, an ESTIMATE at half
that: metal scales conduct heat and leave the backing open at every joint. The table has no gloves or
caps, so those follow the rows that already existed: work gloves 0.05 (riot gloves and plate gauntlets
the same), the knit beanie 0.03 (padded arming cap and bump cap the same); thin cut-resistant knit and
mail mittens 0.03 and the insulated firefighter gloves and boots 0.08 are ESTIMATES either side.

Turnout gear is measured: Kuklane, Eggeling, Kemmeren and Heus put single garments and ensembles on a
thermal manikin (**read**, Biology 11(12):1813, 13 December 2022, https://doi.org/10.3390/biology11121813,
full text at https://pmc.ncbi.nlm.nih.gov/articles/PMC9775573/; its Table 1 is text, read on the review
pass). Table 1 gives the "Firefighter jacket (corresponds to EN 469)" 0.097 m2K/W and the "Firefighter
trousers, standard model" 0.093 m2K/W, which at 0.155 m2K/W to the clo are 0.63 and 0.60 clo, and a
coverall 0.236 (1.52 clo). Each garment was measured on its own, and "Air layer insulation (I_a) was
measured with a nude manikin in the same conditions", so the figures belong to the garments and can be
added to what is worn under them. The turnout coat is now 0.63 (it was 0.90, a split of the coverall's
1.52), the trousers stay 0.60. The game adds the everyday outfit's 0.61: 0.61 + 0.63 + 0.60 is 1.84 clo,
and 2.00 with the firefighter gloves and boots, inside the 1.97 to 2.69 clo the same paper measured for
whole firefighter ensembles (its Table 2), so the layers are not counted twice. The bomb suit jacket and
trousers stay at 0.90 and 0.60, ESTIMATES: no measured figure was found, and a bomb suit is far thicker
than the measured turnout jacket. Mail, plate and helmets are 0, as the file's header already says for
helmets.

## Weight and volume

Weights are a typical example (a pair for paired pieces); ESTIMATE marks those no source gave a figure
for. **Volume rule, one rule for the three 2026-12-08 sets:** a rigid item takes its stowed outer size,
and small or soft items may keep their own set's rule. Here every piece takes the space it fills
stowed (rigid pieces by their outer box), not the material-and-packing formula of
`scripts/gen-item-volumes.js` that older rows use. The review pass applied the same rule to the two
older shields given stat rows in this set: `shield_round_0` 1.09 to 36.0 L (60 x 60 x 10 cm) and
`shield_tower_0` 2.91 to 117.0 L (130 x 60 x 15 cm), both outer sizes ESTIMATED from shields of their
kind. Six shields are larger than the 65 L default pack (see "What the game cannot do with this set
yet", below).

Materials (the same day's data pass, sources in `materials.md` beside this file): the rawhide lamellar,
the Plains rawhide shield and the isihlangu moved from `leather` to a new `rawhide` row, the
cut-resistant gloves from `hdpe` to `uhmwpe`, the Level A suit from `rubber` to `butyl_rubber`, the
hoplon from `oak` to `willow` (Theophrastus names willow as the shield wood of choice) and the bicycle
helmet from the 30 kg/m3 `foam` to `helmet_foam` (expanded polystyrene at 58 to 100 kg/m3). The turnout
coat and trousers are on the aramid row, which the review pass renamed from `kevlar` to `aramid` with
every row that named it (Kevlar is one maker's brand of para-aramid). Volumes are stowed sizes, so none
changed.

## What the game cannot do with this set yet

Found while filling the rows; recorded here so it is not lost (checked against the code
2026-12-08). These are game work, not data, and none was built:

> **The plan that answers most of this list: [docs/design/loadouts.md](../../../design/loadouts.md)**
> (written the same day). Arm, shoulder, neck and waist places and layering: its section 4
> (the body's regions and layers, already data in `data/characters/body_regions.csv` and
> `body_layers.csv`) and rung 1; a strapped shield that frees the hand, and shields worn on the
> back: section 4.5; too long for a pack: section 5.4, rung 3; worn weight: rungs 1 and 9; armor
> by region and hit locations: section 7.6, rung 7.
> Blocking and parrying are combat work outside that plan.

- **A shield cannot block.** Combat has no block or parry; a shield in `grip_l` only adds its
  resistance to the worn sum like any other piece.
- **A strapped shield is a held one.** A forearm-strapped shield (enarmes, a targe) and a
  hand-held one (a buckler, a riot shield) both take the left grip; the strap that frees the hand
  is not modelled.
- **Six shields do not fit the 65 L default pack** by their outer size: the scutum (130 L), the
  hoplon (120 L), the steel tower shield (117 L), the round wooden shield (90 L), the pavise (76 L)
  and the kite (72 L); nothing carries a shield on the back. Litres cannot say a thing is too long
  or too wide for a pack (items.csv has no length column), so a shield under 65 L but wider than the
  pack still fits by the numbers.
- **No arm, shoulder, neck or waist slots.** The slots in use are `head`, `chest`, `legs`,
  `hands`, `feet`, `back`, `grip_r` and `grip_l`, so vambraces, pauldrons, gorgets and a belt
  with holsters or scabbards have nowhere to go.
- **One piece per slot.** A gambeson under mail under a coat of plates (how armour was really
  worn) cannot be layered.
- **Worn weight counts nothing.** Only what is in the pack is weighed, so 30 kg of plate costs
  the wearer no effort.
- **No hit locations.** A helmet's value protects the whole body.

## Sources, one line per group

- **Padded and quilted**: Wikipedia "Gambeson" (**read**: linen or wool, padded jacks of "some say
  around 18, some even 30" layers, in use to the English Civil War) https://en.wikipedia.org/wiki/Gambeson ;
  "Ichcahuipilli" (**read**: "densely packed, unspun cotton stitched between two layers of fabric", taken
  up by Spanish soldiers) https://en.wikipedia.org/wiki/Ichcahuipilli . Weights 1.5 to 4 kg ESTIMATE.
- **Leather and hide**: Wikipedia "Buff coat" (**read**: Littlecote coats 1.5 to 5.6 mm leather and 1.9 to
  3.4 kg, "ineffective" against thrusts and firearms) https://en.wikipedia.org/wiki/Buff_coat ; "Tlingit"
  (**ref**) https://en.wikipedia.org/wiki/Tlingit ; Kiribati coir armour: British Museum Oc.1973,1 (**search**:
  "coconut fibre (coir), wood and human hair", the back piece rising higher than the head)
  https://www.britishmuseum.org/collection/object/E_Oc-1973_1 and the Museum of Archaeology and
  Anthropology, Cambridge (**search**) https://maa.cam.ac.uk/island-warrior-coconut-fibre-armour-kiribati .
  Jerkin, cuir bouilli, elk hide, rawhide lamellar and coir weights ESTIMATE.
- **Mail**: London Museum hauberk (**search**: late 14th to early 15th century, "about 14 kg", about 28,000
  rings) https://www.londonmuseum.org.uk/collections/v/object-36460/hauberk-mail-shirt ; Wikipedia "Mail
  (armour)" (**read**: riveted mail yields mainly to strong thrusts, blows harm through it, a gambeson
  beneath) https://en.wikipedia.org/wiki/Mail_(armour) ; "Mail and plate armour" (**ref**)
  https://en.wikipedia.org/wiki/Mail_and_plate_armour . Haubergeon, coif, chausses, mittens ESTIMATE.
- **Scale and lamellar**: Wikipedia "Scale armour" https://en.wikipedia.org/wiki/Scale_armour , "Lamellar
  armour" https://en.wikipedia.org/wiki/Lamellar_armour , "Japanese armour"
  https://en.wikipedia.org/wiki/Japanese_armour (all **ref**). Weights ESTIMATE.
- **Brigandine and coat of plates**: Wikipedia "Brigandine" (**read**: worn by soldiers "ranging in rank
  from archers to knights", late 14th to late 16th century) https://en.wikipedia.org/wiki/Brigandine ;
  "Coat of plates" (**read**: 1180s or 1220s, "well established by the 1250s", replaced after about 1340;
  worn with the hauberk) https://en.wikipedia.org/wiki/Coat_of_plates . Weights ESTIMATE.
- **Plate harness**: Royal Collection, Hatton garniture (**search**: breastplate with skirt and tassets
  about 8.7 kg)
  https://www.rct.uk/collection/themes/publications/arms-and-armour/armour-garniture-of-sir-christopher-hatton-for-the ;
  Henry VIII field armour (**search**: helmet about 3.2 kg without visor) https://www.rct.uk/collection/72834 ;
  University of Leeds with the Royal Armouries (**search**: 15th-century plate "typically weighing
  30-50kg") https://www.leeds.ac.uk/news/article/2259/heavy-metal-hardens-battle ; Wikipedia "Components of
  medieval armour" (**ref**) https://en.wikipedia.org/wiki/Components_of_medieval_armour . Piece weights
  ESTIMATE within those totals.
- **Ancient**: Wikipedia "Linothorax" (**read**: depicted from about 575 BC; how it was made is unknown and
  the glued method comes from a 1970s reconstruction; Aldrete and Bartell's tests)
  https://en.wikipedia.org/wiki/Linothorax ; a Cambridge article (**search**: it protected "at a third the
  weight of the bronze thorax") https://www.cambridge.org/core/product/D9FF97DD10E5D55E7B6DFB9E648AE774/core-reader ;
  "Lorica segmentata" (**read**: early 1st to at least the mid-3rd century AD, iron plates on leather
  straps, no weight given, so 7.5 kg is an ESTIMATE) https://en.wikipedia.org/wiki/Lorica_segmentata ;
  "Muscle cuirass" https://en.wikipedia.org/wiki/Muscle_cuirass , "Greave" https://en.wikipedia.org/wiki/Greave ,
  "Manica (armour)" https://en.wikipedia.org/wiki/Manica_(armour) (**ref**). Linothorax 3.6 kg is a
  reconstruction's weight (Connolly, quoted on a forum: weak). That is 0.6 of the 6 kg bronze muscle
  cuirass beside it, not the third the Cambridge article gives, so since the review pass the row says
  only that tested copies weighed less than a bronze cuirass.
- **Helmets, ancient and medieval**: Cleveland Museum of Art Corinthian helmet (**search**: 2.56 kg against
  "average ancient helmets of 1.2–1.6 kilograms") https://clevelandart.org/art/1926.54 ; Royal Ontario Museum
  Marathon Corinthian (**search**: 1193.1 g) https://www.rom.on.ca/blogs/weapon-wednesday-nugent-marathon-corinthian-helmet ;
  Wikipedia "Boar's tusk helmet" (**read**: tusks of 40 to 50 boars on average, "attached to a leather base,
  padded with felt") https://en.wikipedia.org/wiki/Boar%27s_tusk_helmet ; "Montefortino helmet" (**read**:
  "from around 300 BC through the 1st century AD") https://en.wikipedia.org/wiki/Montefortino_helmet ;
  "Gjermundbu helmet", "Spangenhelm", "Nasal helmet", "Great helm", "Bascinet", "Kettle hat", "Sallet",
  "Armet", "Barbute", "Morion (helmet)", "Burgonet", "Lobster-tailed pot helmet", "Kabuto", "Turban helmet",
  "Imperial helmet" (all **ref**, https://en.wikipedia.org/wiki/ plus the title). Weights other than the
  Corinthian ESTIMATE within the 2 to 4 kg the Royal Collection's helmets fall in.
- **Steel helmets 1915 to 1941**: Wikipedia "Brodie helmet" (**search**: lined Mark I "approximately 2.4
  pounds (1.1 kg)") https://en.wikipedia.org/wiki/Brodie_helmet ; "Stahlhelm" (**search**: shell 0.98 to
  1.4 kg by size) https://en.wikipedia.org/wiki/Stahlhelm ; "M1 helmet" (**search**: "approximately 3 pounds
  (1.4 kg)" with liner) https://en.wikipedia.org/wiki/M1_helmet .
- **Soft body armor and stab vests**: NIJ, "Understanding NIJ 0101.06 Armor Protection Levels" (**search**:
  IIA stops 9mm and .40 S&W from short barrels; II 9mm FMJ and .357 Magnum; IIIA 9mm FMJ and .44 Magnum
  from longer barrels) https://nij.ojp.gov/library/publications/understanding-nij-010106-armor-protection-levels ;
  NIJ Standard 0123.00 (**read**, published 8 July 2025 on the page: HG1 "9mm Luger FMJ RN 124 grain"
  and ".357 Mag JSP 158 grain", HG2 adds ".44 Mag JHP 240 grain")
  https://nij.ojp.gov/topics/equipment-and-technology/specification-nij-ballistic-protection-levels-and-associated-test-threats-nij-standard-012300 ;
  NIJ body armor standards page (**read**: the stab standard 0115.00 "includes three performance levels"
  and two protection classes, edged blades and spikes) https://nij.ojp.gov/topics/articles/body-armor-performance-standards .
  Vest weights are areal density times about 0.5 m2 of front and back panel plus a carrier: IIIA panels
  were listed at 0.79 to 1.32 lb per square foot (3.9 to 6.4 kg/m2) in that day's search results
  (manufacturer sheets, **search**), so IIA 2.0, II 2.4 and IIIA 3.0 kg are ESTIMATES on that basis.
- **Bomb suit**: Wikipedia "Bomb suit" (**search**: 80 lb, 36 kg, "or more") https://en.wikipedia.org/wiki/Bomb_suit ;
  GICHD equipment catalogue (**search**: one suit 25 kg)
  https://gichd.org/publications-resources/equipment-catalogue/safe-pro-eod-suit-model-sp-eod-10a-sm-370 ;
  a maker's data sheet (**search**: helmet and visor 4.6 kg). The jacket and trousers split (14 and 9 kg)
  is an ESTIMATE inside the 25 to 36 kg suits.
- **Firefighting gear**: US Fire Administration on NFPA 1970, which in 2024 consolidated NFPA 1971 and the
  other firefighter equipment standards (**search**)
  https://www.usfa.fema.gov/blog/new-standard-for-firefighter-personal-protective-equipment ; Lund
  University study (**search**: the ensemble with breathing apparatus can weigh more than 20 kg, the
  apparatus alone over 10 kg) https://core.ac.uk/download/83797758.pdf . Coat, trousers, helmet, boots and
  gloves weights ESTIMATE.
- **Chemical protective suits**: OSHA 29 CFR 1910.120 Appendix B, levels of protection A to D (**ref**)
  https://www.osha.gov/laws-regs/regulations/standardnumber/1910/1910.120AppB ; one encapsulating suit
  listed at 9.1 lb, about 4.1 kg (**search**, a retailer's sheet). 5 kg for a reusable Level A suit is an
  ESTIMATE.
- **Riot gear and modern helmets**: Wikipedia "Riot gear" https://en.wikipedia.org/wiki/Riot_gear , "Bump
  cap" https://en.wikipedia.org/wiki/Bump_cap , "Bicycle helmet" https://en.wikipedia.org/wiki/Bicycle_helmet
  with the US rule 16 CFR 1203 https://www.ecfr.gov/current/title-16/chapter-II/subchapter-B/part-1203 ,
  "Motorcycle helmet" https://en.wikipedia.org/wiki/Motorcycle_helmet (all **ref**). Weights ESTIMATE.
- **Shields**: Wikipedia "Aspis" (**read**: "often exceeded 0.9 metres (3 ft) in diameter", "typically
  weighed about 7 kilograms (16 lb)", some faced with thin bronze, introduced in the late 8th or early 7th
  century BC) https://en.wikipedia.org/wiki/Aspis ; "Scutum from Dura-Europos" (**search**: 105.5 cm high,
  41 cm across, 30 cm deep) https://en.wikipedia.org/wiki/Scutum_from_Dura-Europos with reconstructions of
  about 6 to 7 kg (**search**) https://www.bookandsword.com/2023/08/12/how-heavy-was-the-shield-from-the-fayum/ ;
  Viking round shields, 70 to 95 cm and 2.5 to 4 kg, a Gokstad-type estimate of 3.4 kg (**search**)
  https://science-and-fiction.org/swordfighting/viking_shield.html ; "Buckler" (**read**: "up to 45 cm (18
  in) in diameter", "gripped in the fist with a central handle behind the boss", "circa 1100 to 1600")
  https://en.wikipedia.org/wiki/Buckler ; "Kite shield" (**read**: "at least three to five feet high",
  popular "during the 1000s") https://en.wikipedia.org/wiki/Kite_shield ; "Heater shield" (**read**: from
  the late 12th century, "hardly seen outside of tournaments" by the mid 14th)
  https://en.wikipedia.org/wiki/Heater_shield ; "Pavise" (**read**: "mid-14th to early 16th centuries",
  "large enough to cover the entire body") https://en.wikipedia.org/wiki/Pavise ; "Targe" (**read**: 45 to
  55 cm, two layers of crossed boards, cowhide and brass nails, the Highlanders' main defence until 1746)
  https://en.wikipedia.org/wiki/Targe ; "Dhal (shield)" (**read**: 20 to 61 cm, metal or hide of buffalo,
  sambar, elephant or rhinoceros) https://en.wikipedia.org/wiki/Dhal_(shield) ; "Nguni shield" (**read**:
  isihlangu "about 5 feet (1.5 m) in length", "most of an ox-hide", colours by regiment)
  https://en.wikipedia.org/wiki/Nguni_shield ; "Plains Indians" (**ref**) https://en.wikipedia.org/wiki/Plains_Indians ;
  NIJ 0108.01 ballistic resistant protective materials (**ref**) https://www.ojp.gov/pdffiles1/nij/099859.pdf ,
  with IIIA handheld shields of 8.5 lb (20 by 30 in) to 16 lb (24 by 36 in) on makers' sheets (**search**);
  "Riot shield" (**ref**) https://en.wikipedia.org/wiki/Riot_shield . Kite, heater, pavise, targe, dhal,
  isihlangu, Plains and riot shield weights ESTIMATE.
