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
- `volume_l` follows **one rule for the three 2026-12-08 sets** (kitchen, weapons, armor): a rigid
  item takes its stowed outer size, and small or soft items may keep their set's existing rule. In
  this set every rigid weapon longer than about 60 cm takes its outer box (swords hilt to point and
  across the guard, long-hafted axes, clubs and flails, spears and polearms, bows unstrung, the
  crossbow, long guns muzzle to butt, arrows and the spear-thrower dart, the two rigid scabbards, the
  cannon on its carriage; the table under "Volume: stowed sizes" below). Knives and daggers, hand
  axes, short clubs, handguns, small thrown weapons, slings, short ammunition and soft carrying
  gear keep `scripts/gen-item-volumes.js` (weight over the base material's density times the 0.35
  packing of the weapon category), written with more digits for cartridges so none reads 0.00
  (which the loader treats as unknown). Until the review pass every row here used that formula,
  which gave a 160 cm two-handed sword 0.84 L and a 5 m pike 16.8 L.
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
macuahuitl's wood is not named by its source; `oak` stands in. (The review pass then gave all four
of those rows their stowed box instead, below, and raised raw `bamboo` from 400 to a measured
770 kg/m3, `materials.md`: the bamboo yumi and blowgun now take their boxes, and `blowgun_dart_0`,
still on the formula, went from 0.014 to 0.0074 L.)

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
  spear, dory, boar spear, poleaxe and bill weights are **est.**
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
  (Brown Bess above; 32 g used as the middle of .69 to .75). The Minie ball is for rifled muskets,
  which this set does not have (its musket is a .69 to .75 smoothbore), so its row says so. Patched
  round ball, paper cartridge and airgun pellet masses are **est.**; the patched ball is 8 g, a
  lead sphere for the long rifle's .40 to .48 bore (above) being about 6 g at 0.395 in and 10 g at
  0.470 in, and the rifle's damage 65 (about 1,300 J on the scale) fits an 8 g ball at about 560 m/s.
  It was 12 g, a .50 ball, until the review pass, and its id now matches its name
  (`patched_round_ball_0`, was `rifle_ball_0`).
- **Arrows and bolts:** shaft materials, an 18 g shaft example and what broadheads, field points,
  bodkins and blunts are for ([Arrow](https://en.wikipedia.org/wiki/Arrow)); Mary Rose arrows 61 to
  83 cm, average 76 cm (English longbow above). Arrow, bolt and atlatl dart masses are **est.**
- **Carrying gear** (scabbards, sheaths, baldric, holsters, quivers, gorytos, bandolier, powder
  horn): weights **est.** from leather goods of the same size.

## Volume: stowed sizes (review pass, 2026-12-08)

A review found the formula gave long weapons the litres of their metal or wood alone (a 160 cm
two-handed sword 0.84 L), so a sword, a pike, a longbow or a long gun went into a 65 L pack with
room to spare. Each row below now takes its outer box: length x width x depth in cm, from the
lengths in the sources above (a blade plus its hilt, a haft or shaft, a gun overall) and the guard,
head, limbs or stock across. The boxes are **est.**, good to about a fifth. The cannon is 4.0 m
from muzzle to trail, 1.7 m across the wheel hubs and 1.45 m tall on 57 in wheels, all **est.**

| id | box (cm) | was (L, formula) | now (L) |
|---|---|---|---|
| `bronze_sword_0` | 65 x 8 x 4 | 0.26 | 2.08 |
| `xiphos_0` | 65 x 10 x 4 | 0.25 | 2.60 |
| `gladius_0` | 75 x 9 x 6 | 0.44 | 4.05 |
| `spatha_0` | 90 x 10 x 6 | 0.44 | 5.40 |
| `sword_viking_0` | 95 x 12 x 5 | 0.44 | 5.70 |
| `arming_sword_0` | 95 x 20 x 4 | 0.40 | 7.60 |
| `longsword_0` | 120 x 25 x 4 | 0.55 | 12.0 |
| `sword_two_handed_0` | 160 x 35 x 5 | 0.84 | 28.0 |
| `claymore_0` | 140 x 35 x 5 | 0.84 | 24.5 |
| `falchion_0` | 85 x 18 x 4 | 0.44 | 6.12 |
| `katana_0` | 100 x 8 x 4 | 0.44 | 3.20 |
| `wakizashi_0` | 70 x 7 x 4 | 0.25 | 1.96 |
| `jian_0` | 90 x 9 x 4 | 0.29 | 3.24 |
| `dao_0` | 95 x 10 x 4 | 0.36 | 3.80 |
| `sabre_cavalry_0` | 100 x 12 x 6 | 0.44 | 7.20 |
| `scimitar_0` | 90 x 15 x 4 | 0.36 | 5.40 |
| `talwar_0` | 90 x 12 x 5 | 0.40 | 5.40 |
| `rapier_0` | 120 x 20 x 10 | 0.36 | 24.0 |
| `smallsword_0` | 95 x 10 x 7 | 0.16 | 6.65 |
| `broadsword_basket_0` | 100 x 15 x 13 | 0.47 | 19.5 |
| `cutlass_0` | 80 x 12 x 8 | 0.40 | 7.68 |
| `foil_0` | 110 x 10 x 10 | 0.16 | 11.0 |
| `epee_0` | 110 x 13.5 x 13.5 | 0.27 | 20.0 |
| `sabre_fencing_0` | 105 x 15 x 10 | 0.18 | 15.8 |
| `macuahuitl_0` | 105 x 13 x 4 | 9.52 | 5.46 |
| `axe_bearded_0` | 65 x 16 x 4 | 0.36 | 4.16 |
| `axe_dane_0` | 110 x 20 x 4 | 0.55 | 8.80 |
| `club_0` | 70 x 8 x 8 | 3.81 | 4.48 |
| `club_ball_headed_0` | 65 x 12 x 8 | 4.08 | 6.24 |
| `war_hammer_0` | 75 x 20 x 5 | 0.51 | 7.50 |
| `morning_star_0` | 180 x 15 x 15 | 11.4 | 40.5 |
| `flail_military_0` | 160 x 10 x 8 | 9.52 | 12.8 |
| `shillelagh_0` | 90 x 6 x 6 | 2.67 | 3.24 |
| `spear_stone_0` | 200 x 4 x 4 | 6.30 | 3.20 |
| `dory_0` | 250 x 5 x 4 | 6.30 | 5.00 |
| `spear_boar_0` | 200 x 15 x 4 | 0.80 | 12.0 |
| `pike_0` | 500 x 4 x 4 | 16.8 | 8.00 |
| `sarissa_0` | 600 x 4 x 4 | 15.1 | 9.60 |
| `halberd_0` | 225 x 30 x 4 | 1.09 | 27.0 |
| `glaive_0` | 245 x 9 x 4 | 0.91 | 8.82 |
| `naginata_0` | 230 x 8 x 4 | 0.73 | 7.36 |
| `poleaxe_0` | 180 x 25 x 5 | 0.91 | 22.5 |
| `bill_0` | 220 x 25 x 4 | 0.91 | 22.0 |
| `lance_0` | 300 x 7 x 7 | 14.7 | 14.7 |
| `javelin_0` | 260 x 3 x 3 | 3.36 | 2.34 |
| `pilum_0` | 200 x 5 x 5 | 7.56 | 5.00 |
| `harpoon_0` | 200 x 6 x 6 | 7.56 | 7.20 |
| `boomerang_hunting_0` | 65 x 15 x 2 | 0.95 | 1.95 |
| `bow_self_0` | 170 x 4 x 3 | 2.52 | 2.04 |
| `bow_long_0` | 190 x 4 x 3 | 3.39 | 2.28 |
| `bow_horse_0` | 100 x 30 x 4 | 1.10 | 12.0 |
| `bow_yumi_0` | 220 x 8 x 3 | 4.29 | 5.28 |
| `arbalest_0` | 90 x 75 x 15 | 2.37 | 101.3 |
| `staff_sling_0` | 150 x 5 x 4 | 4.20 | 3.00 |
| `blowgun_0` | 200 x 3 x 3 | 3.57 | 1.80 |
| `air_rifle_0` | 105 x 17 x 6 | 1.09 | 10.7 |
| `matchlock_0` | 140 x 18 x 7 | 2.00 | 17.6 |
| `musket_0` | 158 x 18 x 7 | 1.63 | 19.9 |
| `rifle_muzzleloader_0` | 150 x 16 x 6 | 1.38 | 14.4 |
| `blunderbuss_0` | 75 x 15 x 7 | 1.01 | 7.88 |
| `rifle_rimfire_0` | 100 x 15 x 6 | 0.84 | 9.00 |
| `rifle_lever_0` | 96 x 16 x 6 | 1.13 | 9.22 |
| `rifle_bolt_0` | 109 x 17 x 7 | 1.42 | 13.0 |
| `rifle_semi_0` | 100 x 20 x 7 | 1.38 | 14.0 |
| `shotgun_pump_0` | 115 x 17 x 6 | 1.24 | 11.7 |
| `shotgun_break_0` | 115 x 17 x 6 | 1.16 | 11.7 |
| `arrow_broadhead_0` | 76 x 2.5 x 2.5 | 0.050 | 0.47 |
| `arrow_field_point_0` | 76 x 2 x 2 | 0.045 | 0.30 |
| `arrow_bodkin_0` | 76 x 2 x 2 | 0.45 | 0.30 |
| `arrow_stone_point_0` | 76 x 2.5 x 2 | 0.21 | 0.38 |
| `arrow_blunt_0` | 76 x 2 x 2 | 0.23 | 0.30 |
| `atlatl_dart_0` | 180 x 3 x 3 | 0.63 | 1.62 |
| `scabbard_sword_0` | 95 x 7 x 3 | 1.66 | 2.00 |
| `scabbard_rifle_0` | 110 x 20 x 8 | 3.32 | 17.6 |
| `cannon_0` | 400 x 170 x 145 | 262.3 | 9860.0 |

**What litres cannot say.** items.csv has no length column, and a container's content classes
damage the container rather than refuse an item, so the data cannot say an item is too long for a
pack. By litres alone only the arbalest (101 L) and the cannon (9,860 L) exceed the 65 L default
pack; in life no row in the table above fits one (a 65 L pack is about 55 to 60 cm tall), and
neither do the six largest shields in `armor-and-shields.md`. The fix is planned in
[docs/design/loadouts.md](../../../design/loadouts.md), section 5 (an outer size on every item,
compartments with inner sizes, and a fit test that compares them; rung 3), and the boxes in the
table above become those items' sizes.

**Known inconsistency.** 631 of the 1,011 items.csv rows before the three 2026-12-08 blocks still
take the formula (19 weapons, 83 tools, 48 vehicles, 38 clothing, 37 machines, 29 decorations,
303 materials, 71 foods, 3 containers), so an older sword or spear is still a fraction of a litre,
and 4 older bamboo rows (`bow_recurve_0`, `arrow_0`, `raft_0`, `fishing_rod_0`) carry the formula at
bamboo's old 400 kg/m3. The review scoped the older rows out; they want the same rule in a pass
of their own.

## Other fixes from the review pass (2026-12-08)

- `poleaxe_0` is named "Poleaxe" (it said "Pollaxe", another spelling of the same weapon), so the
  id and the name agree.
- The patched round ball and the Minie ball: above, under "Balls and bullets for muzzle-loaders".
- Not changed: `sling_0` (leather, an older row) and `sling_braided_0` (wool) share their stats on
  purpose, since a sling's range and force come from its length and the thrower, not its cord.
  `knife_combat_0` and `bowie_knife_0`, and `bullet_pistol_0` and `cartridge_pistol_9mm_0`, are near
  twins, but the first of each pair is an older row that recipes, trade goods and NPC kits name;
  folding them together belongs to a pass over the older rows.
