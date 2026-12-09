# Weapons and ammunition: where the item numbers come from (researched 2026-12-08)

**Researched 2026-12-08** (Pacific time). Why: the operator, "Let's fill out a database of things
like kitchen utensils, weapons, their attachments, shields, body armor, body armor and shield
attachments, etc." This note covers the weapons and ammunition rows appended to `data/items.csv`
and `data/equipment.csv` under `# --- Weapons and ammunition (2026-12-08) ---` (142 item rows,
113 equipment rows). Kitchen knives, shields, armour, attachments and enchantments are other
notes in this folder.

**How the numbers were chosen.**

- `weight_kg` is a typical example taken from the source named on the group's line. Where the
  source gives a length and a material but no mass, the weight is our estimate from that length,
  that material and comparable pieces that do have a recorded weight, and the line says **est.**
- `volume_l` is not a measured envelope: it follows the convention every items.csv row uses,
  `scripts/gen-item-volumes.js` (weight over the base material's density times the 0.35 packing of
  the weapon category), written with more digits for cartridges so none reads 0.00 (which the
  loader treats as unknown).
- `damage` and `range_m` are the game's scale, written out in the comment above the block in
  `data/equipment.csv`: melee damage by mass and edge against the shipped knives, axe and spear;
  ranged damage about 1.8 times the square root of a typical projectile's energy in joules.
- Names are generic kinds. A source page may be about one service or sporting model; only its
  measured numbers were used, never its name.
- Descriptions say what each weapon is, where and when it was used and what for. Nothing in the
  data says how to make, convert or modify a weapon or its ammunition.

**Materials that were missing from `data/materials.csv` (added the same day):** the set first used
stand-ins for yew (the longbow's classic wood; `ash_wood`), poplar (most Mary Rose arrow shafts;
`ash_wood`), cornel (the sarissa's wood in Theophrastus; `ash_wood`), hickory, and mulga (the hunting
boomerang; `oak`). The same day's data pass added all five (sources in `materials.md` beside this
file) and moved the rows, recomputing their volumes by the formula above: `bow_long_0` (`yew`) 3.36 to
3.39 L, `arrow_bodkin_0` (`poplar`) 0.25 to 0.45, `sarissa_0` (`cornel`) 21.0 to 15.1,
`boomerang_hunting_0` (`mulga`) 1.52 to 0.95. Hickory was added with no row moved onto it. The
macuahuitl's wood is not named by its source; `oak` stands in.

## Sources, one line per group

- **Knives and daggers:** kukri 450 to 900 g, blade 26 to 38 cm, 7th century to now
  ([Wikipedia: Kukri](https://en.wikipedia.org/wiki/Kukri)); kris blade 38 to 127 cm, oldest dated
  example 1342 ([Kris](https://en.wikipedia.org/wiki/Kris)); katar from the 14th century
  Vijayanagara Empire to the 19th century ([Katar](https://en.wikipedia.org/wiki/Katar_(dagger)));
  seax about 450 to 800 AD on the Continent, long seax from the late 7th century
  ([Seax](https://en.wikipedia.org/wiki/Seax)). Dagger 0.35, rondel 0.4, stiletto 0.2, dirk 0.45,
  tanto 0.3, karambit 0.15, jambiya 0.4, Bowie 0.45, machete 0.6, bolo 0.7, stone knife 0.1 and
  hunting knife 0.2 kg are **est.** from typical blade lengths.
- **Swords:** gladius 1.2 to 1.6 kg, blade 37.5 to 65 cm, 3rd century BC to 3rd century AD
  ([Gladius](https://en.wikipedia.org/wiki/Gladius)); spatha blade 60 to 75 cm, 1st to 6th century
  ([Spatha](https://en.wikipedia.org/wiki/Spatha), weight **est.**); Viking-Age sword 1.0 to
  1.5 kg, 84 to 105 cm, 8th to 11th century ([Viking sword](https://en.wikipedia.org/wiki/Viking_sword));
  longsword 100 to 140 cm, about 1350 to 1550 ([Longsword](https://en.wikipedia.org/wiki/Longsword));
  its 1.5 kg follows a hand-and-a-half sword of 119 cm and 1.47 kg in the Fitzwilliam Museum's
  collection data (data.fitzmuseum.cam.ac.uk, seen in a search result; the site refused a direct
  read on a certificate error); two-handed sword about 2 kg (infobox 2 to 4 kg),
  140 cm or more, 16th century ([Zweihander](https://en.wikipedia.org/wiki/Zweih%C3%A4nder));
  rapier about 1 kg, blade 104 cm or more, about 1540 to 1715
  ([Rapier](https://en.wikipedia.org/wiki/Rapier)); jian 700 to 900 g, 7th century BC on
  ([Jian](https://en.wikipedia.org/wiki/Jian)); katana blade 60 to 80 cm from the 14th century
  ([Katana](https://en.wikipedia.org/wiki/Katana), weight **est.** with its mounts); khopesh 50 to
  60 cm, out of use by about 1300 BC ([Khopesh](https://en.wikipedia.org/wiki/Khopesh), weight
  **est.**); cavalry sabre 17th century to the First World War
  ([Sabre](https://en.wikipedia.org/wiki/Sabre), weight **est.**); macuahuitl 2 to 3 kg, 90 to
  120 cm ([Macuahuitl](https://en.wikipedia.org/wiki/Macuahuitl)); fencing maximums foil 500 g,
  epee 775 g, sabre 500 g, and their targets ([Fencing](https://en.wikipedia.org/wiki/Fencing)).
  Bronze sword, xiphos, arming sword, claymore, falchion, wakizashi, dao, scimitar, talwar,
  smallsword, basket-hilted broadsword and cutlass weights are **est.**
- **Axes:** francisca about 600 g, 500 to 800 AD ([Francisca](https://en.wikipedia.org/wiki/Francisca));
  Dane axe 1 to 2 kg on a 0.9 to 1.2 m haft, 10th to 14th century
  ([Dane axe](https://en.wikipedia.org/wiki/Dane_axe)); tomahawk head 260 to 570 g on a haft under
  61 cm, Algonquian in origin ([Tomahawk](https://en.wikipedia.org/wiki/Tomahawk)). Stone hand axe
  and bearded axe weights are **est.**
- **Clubs, maces and hammers:** mere 25 to 50 cm of pounamu, other stone or whalebone
  ([Mere](https://en.wikipedia.org/wiki/Mere_(weapon)), weight **est.**); war hammer from the
  mid 14th century, in Poland and Hungary into the 18th ([War hammer](https://en.wikipedia.org/wiki/War_hammer),
  weight **est.**); morning star typically about 1.8 m, 14th to 16th century
  ([Morning star](https://en.wikipedia.org/wiki/Morning_star_(weapon)), weight **est.**). Club,
  ball-headed club, stone mace, military flail, shillelagh, tonfa and nunchaku weights are **est.**
- **Spears and polearms:** pike 2 to 6 kg, 3 to 7 m, late Middle Ages to about 1700
  ([Pike](https://en.wikipedia.org/wiki/Pike_(weapon))); sarissa 5 to 7 m, 4.05 kg (a cherry-wood
  reconstruction) to 5.5 to 6.5 kg ([Sarissa](https://en.wikipedia.org/wiki/Sarissa)); halberd 2.0
  to 2.5 m, 13th to 16th century ([Halberd](https://en.wikipedia.org/wiki/Halberd), weight
  **est.**); glaive blade about 45 cm on a 2 m pole ([Glaive](https://en.wikipedia.org/wiki/Glaive),
  weight **est.**); naginata 205 to 260 cm, "650 grams and more" in the infobox
  ([Naginata](https://en.wikipedia.org/wiki/Naginata), 2.0 kg **est.** for a steel-bladed one);
  lance about 3 m ([Lance](https://en.wikipedia.org/wiki/Lance), weight **est.**). Stone-tipped
  spear, dory, boar spear, pollaxe and bill weights are **est.**
- **Thrown weapons:** javelin 800 g for men and 600 g for women under World Athletics rules
  ([Javelin throw](https://en.wikipedia.org/wiki/Javelin_throw)); pilum 1 to 2.5 kg, about 2 m
  ([Pilum](https://en.wikipedia.org/wiki/Pilum)); spear-thrower 17,500 years old at the earliest
  find, darts 1.2 to 2.7 m ([Spear-thrower](https://en.wikipedia.org/wiki/Spear-thrower));
  sport boomerangs 70 to 110 g, often Finnish birch plywood, and non-returning hunting sticks
  ([Boomerang](https://en.wikipedia.org/wiki/Boomerang)); bolas of the Tehuelche, gauchos and Inuit
  ([Bolas](https://en.wikipedia.org/wiki/Bolas), weight **est.**); chakram 12 to 30 cm and 200 to
  400 g ([Chakram](https://en.wikipedia.org/wiki/Chakram)); kpinga about 56 cm, a status object
  and part of bride wealth ([Kpinga](https://en.wikipedia.org/wiki/Kpinga), weight **est.**).
  Throwing knife, shuriken, harpoon and plumbata weights are **est.**
- **Bows and crossbows:** English longbow 1.5 to 2 m, yew preferred and elm and ash also used,
  about 1250 to 1450 ([English longbow](https://en.wikipedia.org/wiki/English_longbow)); the
  Holmegaard elm bows of about 7000 BC behind "at least 9 thousand years"
  ([Holmegaard bow](https://en.wikipedia.org/wiki/Holmegaard_bow)); composite bows of horn,
  sinew and wood and the peoples who used them ([Composite bow](https://en.wikipedia.org/wiki/Composite_bow));
  yumi 212 to 245 cm of laminated bamboo and wood ([Yumi](https://en.wikipedia.org/wiki/Yumi));
  crossbow history ([Crossbow](https://en.wikipedia.org/wiki/Crossbow)); steel crossbow bows only
  from the late 15th century (the Metropolitan Museum's collection notes, seen in a search result;
  the museum refused direct reads with HTTP 429), arbalest 6.5 kg **est.** (a modern
  reconstruction is sold at about 7.1 kg). Bow weights are **est.**
- **Slings and blowgun:** sling materials, stones of 50 to 500 g, lead glandes of about 28 g, clay
  bullets, the staff sling, and Peruvian slings from about 2500 BC
  ([Sling](https://en.wikipedia.org/wiki/Sling_(weapon))); blowgun materials and the peoples who
  used them ([Blowgun](https://en.wikipedia.org/wiki/Blowgun), weights **est.**).
- **Muzzle-loading firearms and the cannon:** matchlock from about 1475
  ([Arquebus](https://en.wikipedia.org/wiki/Arquebus)) and a matchlock arquebus of about 1600 at
  5.95 kg in the Fitzwilliam Museum's collection data (object 19500, seen in a search result);
  flintlock muskets about 4.53 kg, 1660 to 1840 ([Flintlock](https://en.wikipedia.org/wiki/Flintlock));
  British Land Pattern muskets 3.95 to 4.59 kg, .75 calibre, ball 37 g
  ([Brown Bess](https://en.wikipedia.org/wiki/Brown_Bess)); long rifle 3.2 to 4.5 kg, .40 to .48
  calibre most common, from the early 1700s ([Long rifle](https://en.wikipedia.org/wiki/Long_rifle));
  blunderbuss 17th to mid 19th century ([Blunderbuss](https://en.wikipedia.org/wiki/Blunderbuss),
  weight **est.**); 6-pound bronze field gun tube 401 kg, carriage 408 kg, round shot 2.8 kg
  ([M1841 6-pounder field gun](https://en.wikipedia.org/wiki/M1841_6-pounder_field_gun)).
  Flintlock pistol weight is **est.**
- **Cartridge firearms:** revolver history, cap-and-ball from 1836 and metallic cartridges from
  1854 ([Revolver](https://en.wikipedia.org/wiki/Revolver)); a cap-and-ball revolver of 1.22 kg
  ([Colt Army Model 1860](https://en.wikipedia.org/wiki/Colt_Army_Model_1860)); a .38 revolver of
  0.96 kg ([Smith and Wesson Model 10](https://en.wikipedia.org/wiki/Smith_%26_Wesson_Model_10));
  lever-action history from 1860 ([Lever action](https://en.wikipedia.org/wiki/Lever_action)) and a
  lever-action rifle of about 3.1 kg ([Winchester Model 1894](https://en.wikipedia.org/wiki/Winchester_Model_1894));
  bolt-action history ([Bolt action](https://en.wikipedia.org/wiki/Bolt_action)) and a bolt-action
  service rifle of 3.9 kg ([M1903 Springfield](https://en.wikipedia.org/wiki/M1903_Springfield));
  a semi-automatic service rifle of 4.31 to 5.3 kg from 1936 ([M1 Garand](https://en.wikipedia.org/wiki/M1_Garand),
  3.8 kg used as a middle for modern sporting rifles, **est.**); pump-action history from 1882
  ([Pump action](https://en.wikipedia.org/wiki/Pump_action)) and a pump shotgun of 3.6 kg
  ([Winchester Model 1897](https://en.wikipedia.org/wiki/Winchester_Model_1897)); double shotgun
  history ([Double-barreled shotgun](https://en.wikipedia.org/wiki/Double-barreled_shotgun), weight
  **est.**). Small-bore rimfire rifle and air rifle weights are **est.**
- **Cartridges and shells:** 5.56 mm cartridge 12.31 g with a 4 g bullet
  ([5.56x45mm NATO](https://en.wikipedia.org/wiki/5.56%C3%9745mm_NATO)); 7.62 mm full-power
  cartridge 25.4 g ([7.62x51mm NATO](https://en.wikipedia.org/wiki/7.62%C3%9751mm_NATO)); 7.62 mm
  short cartridge 16.3 g, adopted 1943 ([7.62x39mm](https://en.wikipedia.org/wiki/7.62%C3%9739mm));
  9 mm bullets of 7.45 to 8.04 g ([9x19mm](https://en.wikipedia.org/wiki/9%C3%9719mm_Parabellum),
  cartridge 12 g **est.**); .22 rimfire bullet 2.6 g, introduced 1887
  ([.22 Long Rifle](https://en.wikipedia.org/wiki/.22_Long_Rifle), cartridge 3.4 g **est.**);
  shotgun shell hulls and 8 to 18 pellets of 00 buckshot in a 12-gauge shell
  ([Shotgun shell](https://en.wikipedia.org/wiki/Shotgun_shell); shell masses **est.** from the
  usual 1 1/8 oz shot load). The .45 pistol, .38 revolver and rimmed .30 cartridge masses are
  **est.**
- **Balls and bullets for muzzle-loaders:** Minie ball 500 grains (32.4 g), .58 calibre, 1849
  ([Minie ball](https://en.wikipedia.org/wiki/Minie_ball)); musket ball 37 g for the .75 bore
  (Brown Bess above; 32 g used as the middle of .69 to .75). Patched round ball, paper cartridge
  and airgun pellet masses are **est.**
- **Arrows and bolts:** shaft materials, an 18 g shaft example and what broadheads, field points,
  bodkins and blunts are for ([Arrow](https://en.wikipedia.org/wiki/Arrow)); Mary Rose arrows 61 to
  83 cm, average 76 cm (English longbow above). Arrow, bolt and atlatl dart masses are **est.**
- **Carrying gear** (scabbards, sheaths, baldric, holsters, quivers, gorytos, bandolier, powder
  horn): weights **est.** from leather goods of the same size.
