# Weapon, armor and shield attachments: the shape, the sources and the gaps (read 2026-12-08)

**Research date: 2026-12-08** (Pacific). This file backs:

- the block headed `# --- Weapon, armor and shield attachments (2026-12-08) ---` at the end of
  `data/items.csv` (156 new items);
- `data/attachments.csv` (310 rows: one for each new item, and 154 for items that already existed:
  the weapons, armor, helmets and shields that take attachments, and the ammunition and blades that
  fit them);
- `data/mount_kinds.csv` (107 kinds of mount);
- three rows added to `data/equipment.csv`: the new Outer Tactical Vest, and the M7 and AKM knife
  bayonets held in the hand as knives.

The shape is written down in `schemas/attachment.toml` and `schemas/mount_kind.toml`.

How each source was used is marked on its line:

- **read**: the page itself was fetched and read that day.
- **search**: the fact came from that day's search results without the page being opened.
- **ref**: a standard reference named for the reader, not re-read that day.

robots.txt was checked first. Only en.wikipedia.org `/wiki/` pages (which it allows) and
nij.ojp.gov were fetched. Manufacturer sites were tried and refused or missing: magpul.com and
surefire.com returned 404 on the pages tried, and harrisbipods.com returned 403. Nothing rests on
those sites.

## NOT WIRED YET

No code reads `data/attachments.csv` or `data/mount_kinds.csv`. Mounting a scope, putting a plate
in a carrier or fixing a bayonet does nothing in the running game today. The new items do exist as
inventory items, and three rows have real effects through `data/equipment.csv`:

- the vest can be worn on the chest;
- the two knife bayonets can be held as knives.

`schemas/attachment.toml` names what would read each column.

## Why this shape

**Enhance what exists.** `docs/FEATURES.md` lists no attachment or mount system. The code has one
mount concept, and nothing consumes it yet: `HardpointSlot` and `Hardpoints` in
`crates/humanity-core/src/ecs/components.rs`, a named point holding one item id. The schema makes
that the runtime home and asks for three loader changes, so no second system gets built:

- a mount kind;
- a capacity;
- a list of mounted items with amounts.

`data/models/inspect_conventions.json` already treats model empties named `mount...` and `socket...`
as attachment points. A point name in `offers` maps to an empty `mount_<point>`.

**Mount kinds are data.** A Picatinny rail, PALS webbing, a plate pocket, a bayonet lug, a scabbard
mouth, vervelles and a shield's boss opening are all rows in `mount_kinds.csv`. A new standard is a
new row, never a code change.

Each kind carries a unit, so amounts mean something real:

| Unit | What one unit is | Example |
|---|---|---|
| `slot` | one rail slot | a red dot spans 4 Picatinny slots |
| `column` | one 1.5 in PALS column | a utility pouch takes 3 |
| `cm` | length along a belt or dovetail | a frog takes 7 cm of belt |
| `item` | one item | a plate pocket holds 1 plate |
| `round` | one cartridge, arrow or bolt | a STANAG magazine holds 30 |
| `end` | one sling end | a two-point sling takes 2 |

**Three row shapes, one file.**

- An **attachment** fits something and may change its host (a plate, a scope, a bayonet).
- A **host** offers points (a rifle, a carrier, a helmet, a shield, a belt).
- A **carried thing** only fits (a cartridge fits its calibre kind; a sword fits a scabbard kind).

The carried rows are how this scales. A new arrow says it fits `ammo_arrow`, and no quiver needs
editing. Chains are ordinary rows: belt to frog to scabbard to sword, or helmet to shroud to mount
arm to night-vision monocular.

**Ammunition kinds give the weapon-to-ammunition map.** Neither the code nor the data had any
weapon-to-ammunition relation before this. A launcher offers its chamber or fixed magazine as an
ammunition kind (`chamber:ammo_556x45:1`, `tube:ammo_3030:6`), and magazines offer the same kind.

The older generic rows had no pattern, so each was given one common real pattern. That is a
modelling choice, not a fact about those rows, and editing the row changes it:

| Row | Pattern given | Ammunition kind | Fits that kind |
|---|---|---|---|
| `rifle_semi_0` | M16-family | `ammo_556x45` | `cartridge_rifle_556_0` |
| `rifle_0` | AK-pattern | `ammo_762x39` | `cartridge_rifle_762_short_0`, `bullet_rifle_0` |
| `sniper_0` | 7.62x51 mm detachable-box bolt action | `ammo_762x51` | `cartridge_rifle_full_0` |
| `pistol_0` | 9 mm self-loader | `ammo_9x19` | `cartridge_pistol_9mm_0`, `bullet_pistol_0` |

**The fitted rule.** A host row describes the item as found. Parts named as fitted in its `offers`
are already counted in its `equipment.csv` values, and a loader gets the bare host by subtracting
them. Examples:

- The visored bascinet's 0.45 kinetic includes its aventail's 0.08.
- The conical steppe helmet and the turban helmet carry their mail curtains the same way, because
  their equipment descriptions say so.
- The round wooden shield's iron boss, the scutum's boss, the targe's enarmes and brass boss, and
  the riot shield's handle and strap are fitted.
- The ballistic shield's viewport and the Nguni shield's staff (mgobo) are fitted.
- The riot and motorcycle visors and the firefighter face shield are fitted.

No bare value goes below zero; the check below tests this.

**Columns left out on purpose.** `clo`, `stat_modifiers` and `grip` are left out: no attachment in
this set needs them, and adding a column later costs one header edit. Changing or removing a column
would touch every row, so the set has only columns it uses now. Weight is not repeated here: an
attachment's mass is its `items.csv` `weight_kg`.

## Numbers and conventions

- **Armor**: the 0-to-1 scale of the armor pass (`armor-and-shields.md` in this folder), so values
  add up with the worn pieces they sit on. Plates:

  | Plate | Kinetic |
  |---|---|
  | One rifle plate (SAPI, steel RF1 or polyethylene RF1) | 0.25 |
  | Ceramic RF2 | 0.26 |
  | ESAPI | 0.28 |

  A front and back pair in the empty carrier (0.03) reaches 0.53, beside the steel cuirass (0.50)
  and the proofed cuirass (0.55). Other pieces:

  | Piece | Kinetic |
  |---|---|
  | Side plate | 0.04 each |
  | Trauma pad (behind a plate; not armor alone) | 0.02 |
  | Groin and neck protectors | 0.03 |
  | Deltoid pair | 0.04 |
  | Aventail | 0.08 |
  | Bevor | 0.06 |
  | Plackart | 0.05 |
  | Tassets | 0.06 |
  | Besagews | 0.02 |
  | Mail voiders | 0.03 |
  | Menpo | 0.05 |
  | Sode | 0.05 |
  | Haidate | 0.06 |
  | Stirnpanzer | 0.08 |
  | Mandible guard | 0.05 |
  | Ballistic visor | 0.08 |
  | Riot visor | 0.03 |
  | Motorcycle visor | 0.02 |
  | Shield bosses | 0.02 to 0.03 |
  | Shield rims | 0.01 |

  Two faces add to other channels: the firefighter face shield adds thermal 0.05, and the
  industrial face shield adds chemical 0.05.

  The existing pauldrons (0.08), arm harness (0.12) and vambraces (0.05) had no equipment rows
  because there is no arm slot. They now have attachment rows on the arming doublet's points (and
  the pauldrons on breastplate fittings). In life:

  - pauldrons and arm harness were pointed or strapped this way;
  - vambraces were strapped round the forearm, and are given the doublet's points only for want of
    an arm slot.

  All the armor values are game values on that scale, not measurements.
- **Bayonet strikes**: 12 to 15 damage at 2.2 to 2.6 m reach, trained by `polearms`. This is a
  rifle fought as a short spear. The values sit beside the existing knife (12) and spear (15 at
  3.0 m). They are game values.
- **Durability** (uses before it wears out; game values, as in the kitchen and armor passes):

  | Durability | Material |
  |---|---|
  | 300 | steel, iron, brass and bronze parts |
  | 250 | plates and bayonets |
  | 200 | hard polymer parts |
  | 150 | leather, optics and electronics |
  | 120 | nylon and canvas |
  | 80 | cloth covers and stick-on parts |
  | 50 | stripper clips, nocking points and D-loops |

- **Volume** is the stowed outer size, as in the armor pass. Every volume is an ESTIMATE from
  typical outer dimensions, except the SAPI plates, whose 241 by 318 mm face is sourced.
- **Stack size** is 1, except stripper clips and nocking points (20).
- **Names**: real names only. Military designations name a real item (AN/PVS-14, AN/PEQ-15,
  PSO-1, M7, 6H4, Pattern 1907, SAPI, ESAPI, ALICE); everything else uses a generic kind name.

## Sources, one line per group

- **Rails and rings**: Wikipedia
  - "Picatinny rail" (**read**: MIL-STD-1913; slots 0.206 in wide at 0.394 in centres and 0.118 in
    deep; updated as NATO STANAG 4694) https://en.wikipedia.org/wiki/Picatinny_rail ;
  - "Weaver rail mount" (**read**: 0.180 in slots; spacing not consistent)
    https://en.wikipedia.org/wiki/Weaver_rail_mount ;
  - "Dovetail rail" (**read**: 11 mm and 3/8 in the most common) https://en.wikipedia.org/wiki/Dovetail_rail ;
  - "M-LOK" (**read**: released by Magpul in 2014, replacing the MOE slot; NSWC Crane's 2017 tests
    favoured it over KeyMod) https://en.wikipedia.org/wiki/M-LOK ;
  - "KeyMod" (**read**) https://en.wikipedia.org/wiki/KeyMod ;
  - "Telescopic sight" and "Rifle scope" (**read**: 25.4, 30 and 34 mm main tubes by far the most
    common) https://en.wikipedia.org/wiki/Telescopic_sight ;
  - "Scope mount" (**read**) https://en.wikipedia.org/wiki/Scope_mount .
  - Ring and mount masses and slot counts are ESTIMATE.
- **Optics**: Wikipedia
  - "Aimpoint CompM4" (**read**: 265 g, 335 g with mount, one AA battery, eight years continuous at
    setting 10 by the maker's claim; 565,783 bought by the US Army in 2009)
    https://en.wikipedia.org/wiki/Aimpoint_CompM4 ;
  - "M68 Close Combat Optic" (**read**) https://en.wikipedia.org/wiki/M68_Close_Combat_Optic ;
  - "EOTech" and "Holographic weapon sight" (**read**: first sold January 1996; Picatinny or Weaver;
    up to 1,100 hours on AA, N or CR123 cells; paired with magnifiers)
    https://en.wikipedia.org/wiki/Holographic_weapon_sight ;
  - "Advanced Combat Optical Gunsight" (**read**: 4x32 selected by USSOCOM in 1995; tritium 10 to 15
    years) https://en.wikipedia.org/wiki/Advanced_Combat_Optical_Gunsight ;
  - "PSO-1" (**read**: 4x, 0.6 kg, introduced 3 July 1963 with the Dragunov) https://en.wikipedia.org/wiki/PSO-1 ;
  - "Red dot sight" and "Iron sights" (**read**) https://en.wikipedia.org/wiki/Red_dot_sight .
  - The masses of the holographic, prism, variable scopes, pistol dot and magnifier are ESTIMATE.
- **Night vision**: Wikipedia
  - "AN/PVS-14" (**read**: 351 g, one AA battery, worn on the PASGT, ACH and other helmets)
    https://en.wikipedia.org/wiki/AN/PVS-14 ;
  - "AN/PVS-7" (**read**: 520 g, 680 g with head mount) https://en.wikipedia.org/wiki/AN/PVS-7 ;
  - "Night-vision device" (**read**) https://en.wikipedia.org/wiki/Night-vision_device .
  - Shroud, mount arm and counterweight masses are ESTIMATE.
- **Lights and lasers**: Wikipedia
  - "AN/PEQ-15" (**read**: 7.5 oz; about half the size and weight of its predecessor)
    https://en.wikipedia.org/wiki/AN/PEQ-15 ;
  - "AN/PEQ-2" (**read**: 210 g) https://en.wikipedia.org/wiki/AN/PEQ-2 ;
  - "Tactical light" (**read**: mounted parallel to the bore; police training since at least the
    1930s; primary lithium cells) https://en.wikipedia.org/wiki/Tactical_light ;
  - "SureFire" (**read**: CR123A cells; a 250 or 500 lumen handheld) https://en.wikipedia.org/wiki/SureFire .
  - Weapon, pistol, shield and helmet light masses and lumens are ESTIMATE.
- **Grips, bipods, slings**: Wikipedia
  - "Bipod" (**read**: Picatinny and M-LOK attachment; aluminium, carbon and titanium)
    https://en.wikipedia.org/wiki/Bipod ;
  - "Foregrip" (**read**) https://en.wikipedia.org/wiki/Foregrip ;
  - "Sling (firearms)" (**read**) https://en.wikipedia.org/wiki/Sling_(firearms) .
  - All masses, and the bipod leg height, are ESTIMATE.
- **Muzzle devices**: Wikipedia
  - "Silencer (firearms)" (**read**: normally 300 to 500 g; studies show peak reductions of 17 to
    24 dB; suppressed shots still often exceed 130 dB) https://en.wikipedia.org/wiki/Silencer_(firearms) ;
  - "Muzzle brake" (**read**: 5 to 10 dB louder for the shooter) https://en.wikipedia.org/wiki/Muzzle_brake ;
  - "Flash suppressor" (**read**) https://en.wikipedia.org/wiki/Flash_suppressor ;
  - "Choke (firearms)" (**read**: Improved Cylinder 0.25 mm and 50 percent, Modified 0.51 mm and
    60 percent, Full 0.76 mm and 70 percent of pellets in a 75 cm circle at 35 m)
    https://en.wikipedia.org/wiki/Choke_(firearms) .
  - The usual 1/2-28 and 5/8-24 muzzle threads in `mount_kinds.csv` are **ref**.
- **Bayonets**: Wikipedia
  - "Bayonet" (**read**: plug bayonet standardised by Martinet in 1671; socket bayonet after
    Killiecrankie, 1689) https://en.wikipedia.org/wiki/Bayonet ;
  - "M7 bayonet" (**read**: 9.6 oz; introduced 1964 with the M16) https://en.wikipedia.org/wiki/M7_bayonet ;
  - "M4 bayonet", "M6 bayonet" and "M1905 bayonet" (**read**) https://en.wikipedia.org/wiki/M4_bayonet ;
  - "Pattern 1907 bayonet" (**read**: 16.5 oz, 21.75 in, carried in a frog)
    https://en.wikipedia.org/wiki/Pattern_1907_bayonet ;
  - "AKM" (**read**: 6H4 bayonet and scabbard form a wire cutter; 0.32 kg)
    https://en.wikipedia.org/wiki/AKM ;
  - "Lee-Enfield" (**read**: a spike bayonet designed for the No. 4)
    https://en.wikipedia.org/wiki/Lee%E2%80%93Enfield .
  - Socket, plug and spike bayonet masses are ESTIMATE.
- **Magazines and loaders**: Wikipedia
  - "AKM" (**read**: 30-round steel magazine 0.33 kg; polymer 0.25 kg) https://en.wikipedia.org/wiki/AKM ;
  - "STANAG magazine" (**read**: 20 and 30 rounds; Draft STANAG 4179 never ratified)
    https://en.wikipedia.org/wiki/STANAG_magazine ;
  - "Stripper clip" (**read**: usually 5 to 10 rounds; first on a military rifle with the Mauser
    Model 1889) https://en.wikipedia.org/wiki/Stripper_clip ;
  - "Speedloader" and "Moon clip" (**read**) https://en.wikipedia.org/wiki/Speedloader ;
  - "Glock" (**read**: 17-round magazine of the Glock 17) https://en.wikipedia.org/wiki/Glock ;
  - "Magazine (firearms)" and "En-bloc clip" (**read**) https://en.wikipedia.org/wiki/Magazine_(firearms) .
  - Empty STANAG, box, pistol and rotary magazine masses, and the clip, speedloader, side saddle and
    shell holder masses and capacities, are ESTIMATE.
- **Cleaning and stock fittings**: Wikipedia
  - "Gun cleaning" (**read**) https://en.wikipedia.org/wiki/Gun_cleaning ;
  - "Lee-Enfield" (**read**: pull-through and oil bottle in the butt trap)
    https://en.wikipedia.org/wiki/Lee%E2%80%93Enfield ;
  - "SKS" and "M16 rifle" (**read**: kits in the stock and the A2 butt trap)
    https://en.wikipedia.org/wiki/M16_rifle .
  - Masses are ESTIMATE.
- **Archery**: Wikipedia
  - "Recurve bow" (**read**: clicker, kisser, plunger, sight and stabilisers)
    https://en.wikipedia.org/wiki/Recurve_bow ;
  - "Compound bow" (**read**: peep sight, release aid) https://en.wikipedia.org/wiki/Compound_bow ;
  - "Bowstring" and "Release aid" (**read**) https://en.wikipedia.org/wiki/Bowstring .
  - The 5/16-24 UNF stabiliser and plunger thread is **ref**. All masses and the bow quiver's five
    arrows are ESTIMATE.
- **Crossbows**: Wikipedia
  - "Crossbow" (**read**: winches from the 13th century; goat's foot, cranequin, belt hook and
    stirrup in the 14th and 15th) https://en.wikipedia.org/wiki/Crossbow ;
  - "Cranequin" (**read**) https://en.wikipedia.org/wiki/Cranequin .
  - Masses are ESTIMATE.
- **Carrying gear**: Wikipedia
  - "Scabbard" (**read**) https://en.wikipedia.org/wiki/Scabbard ;
  - "Frog (fastening)" (**read**) https://en.wikipedia.org/wiki/Frog_(fastening) ;
  - "Baldric" and "Belt (clothing)" (**read**) https://en.wikipedia.org/wiki/Baldric ;
  - "Holster" (**read**) https://en.wikipedia.org/wiki/Holster ;
  - "Japanese sword mountings" (**read**: saya, kurigata, sageo)
    https://en.wikipedia.org/wiki/Japanese_sword_mountings ;
  - "Kukri" (**read**: the scabbard holds a karda for cutting and skinning and a chakmak, "an
    unsharpened steel tool used to sharpen and burnish the main blade"; a 2 to 4 mm leather frog)
    https://en.wikipedia.org/wiki/Kukri ;
  - "Kris" (**read**: the warangka sheath) https://en.wikipedia.org/wiki/Kris ;
  - "Sword knot" (**read**) https://en.wikipedia.org/wiki/Sword_knot ;
  - "Bandolier" (**read**: a pocketed belt slung over the shoulder and chest)
    https://en.wikipedia.org/wiki/Bandolier ;
  - "Cartridge box" (**read**: worn on the right hip, at the front of the belt, or on a shoulder
    belt) https://en.wikipedia.org/wiki/Cartridge_box ;
  - "Quiver" (**read**: the ebira held up to three dozen arrows) https://en.wikipedia.org/wiki/Quiver .
  - All masses, the shell belt's 25 loops, the clip bandolier's 12 pockets, the cartridge box's 40
    holes and the bandolier's 50 loops are ESTIMATE.
- **Webbing and pouches**: Wikipedia
  - "MOLLE" (**read**: PALS rows of 1 in webbing spaced 1 in apart with 1.5 in openings)
    https://en.wikipedia.org/wiki/MOLLE ;
  - "All-purpose Lightweight Individual Carrying Equipment" (**read**: adopted 17 January 1973;
    slide keepers; M-1910 hooks in belt eyelets; the ammunition case holds three 30-round
    magazines) https://en.wikipedia.org/wiki/All-purpose_Lightweight_Individual_Carrying_Equipment ;
  - "Webbing equipment" and "1908 Pattern Webbing" (**read**) https://en.wikipedia.org/wiki/Webbing_equipment ;
  - "Hydration pack" (**read**: reservoirs typically 1 to 3 L) https://en.wikipedia.org/wiki/Hydration_pack .
  - Pouch masses, columns and stowage litres, and belt lengths, are ESTIMATE.
- **Plates and vests**: NIJ
  - "Specification for NIJ Ballistic Protection Levels and Associated Test Threats, NIJ Standard
    0123.00" (**read**: RF1 stops 7.62x51 M80, 7.62x39 MSC and 5.56 M193; RF2 adds M855; RF3 is the
    .30-06 M2 AP)
    https://nij.ojp.gov/topics/equipment-and-technology/specification-nij-ballistic-protection-levels-and-associated-test-threats-nij-standard-012300 .
- **Plates and vests**, continued: Wikipedia
  - "Small Arms Protective Insert" (**read**: SAPI medium 1.82 kg and ESAPI 2.50 kg at
    241 x 318 mm; boron or silicon carbide over Spectra; side plates about 1 kg)
    https://en.wikipedia.org/wiki/Small_Arms_Protective_Insert ;
  - "Interceptor body armor" (**read**: OTV 8.4 lb; DAPS 5.03 lb; ESBI and E-SAPI weights; in
    service 2000 to 2020; designed April 1998) https://en.wikipedia.org/wiki/Interceptor_body_armor ;
  - "Improved Outer Tactical Vest" (**read**: 30 lb fully equipped)
    https://en.wikipedia.org/wiki/Improved_Outer_Tactical_Vest ;
  - "Trauma plate" (**read**: trauma pads lessen backface deformation and are not ballistic)
    https://en.wikipedia.org/wiki/Trauma_plate ;
  - "Ballistic vest" (**read**) https://en.wikipedia.org/wiki/Ballistic_vest .
  - Steel, polyethylene and RF2 plate masses, protector and cummerbund masses, and the vest's
    stowed volume are ESTIMATE.
- **Harness fittings (historical)**: Wikipedia
  - "Lance rest" (**read**: bolted or stapled to the right side of the breastplate under the
    armpit; mostly hinged; late 14th to late 16th and early 17th century)
    https://en.wikipedia.org/wiki/Lance_rest ;
  - "Plackart" (**read**: lower front plate riveted to the breastplate; mostly 15th century)
    https://en.wikipedia.org/wiki/Plackart ;
  - "Tasset" (**read**: plates hanging from the breastplate or faulds; almain rivets in the 16th
    century) https://en.wikipedia.org/wiki/Tasset ;
  - "Besagew" (**read**: rondels guarding the armpits and the axillary arteries)
    https://en.wikipedia.org/wiki/Besagew ;
  - "Gousset" (**read**: mail at the hip, neck, armpits and elbows by the early 15th century)
    https://en.wikipedia.org/wiki/Gousset ;
  - "Bevor" (**read**: chin and throat plate between helmet and breastplate, first worn with the
    sallet) https://en.wikipedia.org/wiki/Bevor ;
  - "Arming doublet" (**read**: points for tying plates on) https://en.wikipedia.org/wiki/Arming_doublet ;
  - "Japanese armour" and "O-yoroi" (**read**: sode) https://en.wikipedia.org/wiki/Japanese_armour ;
  - "Haidate" (**read**) https://en.wikipedia.org/wiki/Haidate .
  - That haidate tie at the waist is **ref**. All masses are ESTIMATE.
- **Helmets**: Wikipedia
  - "Aventail" (**read**: from the 6th century at Valsgarde; detachable from the 1320s, its leather
    band passed over the vervelles and a waxed cord through them) https://en.wikipedia.org/wiki/Aventail ;
  - "Mengu" (**read**: the kabuto chin cord, shinobi-no-o, secured by hooks, ori-kugi, and posts)
    https://en.wikipedia.org/wiki/Mengu ;
  - "Kabuto" (**read**: maedate crests) https://en.wikipedia.org/wiki/Kabuto ;
  - "Galea (helmet)" (**read**: crest holders; crests "usually made of plumes or horse hair")
    https://en.wikipedia.org/wiki/Galea_(helmet) ;
  - "Stahlhelm" (**read**: M1916 lugs carried a Stirnpanzer "which saw limited use only by snipers
    and trench raiding parties, as it was too heavy for general use"; official white and grey cloth
    covers in late 1916 and early 1917) https://en.wikipedia.org/wiki/Stahlhelm ;
  - "M1 helmet" (**read**: nets and covers) https://en.wikipedia.org/wiki/M1_helmet ;
  - "Helmet cover" (**read**) https://en.wikipedia.org/wiki/Helmet_cover ;
  - "Advanced Combat Helmet" (**read**: 3 lb medium) https://en.wikipedia.org/wiki/Advanced_Combat_Helmet ;
  - "Hard hat" (**read**: face shields, earmuffs and lamp mounts as accessories)
    https://en.wikipedia.org/wiki/Hard_hat ;
  - "Face shield" and "Firefighter's helmet" (**read**) https://en.wikipedia.org/wiki/Face_shield .
  - The Montefortino and Corinthian crest holders are **ref**. The Stirnpanzer's 1.9 kg is an
    ESTIMATE (a curved plate about 30 by 12 cm of 6 to 7 mm steel); all other helmet-part masses are
    ESTIMATE.
- **Shields**: Wikipedia
  - "Shield" (**read**: the boss deflects blows and anchors the grip; enarmes riveted with square
    washers as in the Bayeux Tapestry; the guige) https://en.wikipedia.org/wiki/Shield ;
  - "Targe" (**read**: cowhide face; "Targes generally had center bosses of brass")
    https://en.wikipedia.org/wiki/Targe ;
  - "Aspis" (**read**: porpax and antilabe) https://en.wikipedia.org/wiki/Aspis ;
  - "Viking Age arms and armour" (**read**: rims of leather or iron)
    https://en.wikipedia.org/wiki/Viking_Age_arms_and_armour ;
  - "Riot shield" (**read**: handle and a hook-and-loop forearm strap)
    https://en.wikipedia.org/wiki/Riot_shield ;
  - "Ballistic shield" (**read**: windows, handles, spotlights) https://en.wikipedia.org/wiki/Ballistic_shield ;
  - "Nguni shield" (**read**: "Thong loops tie the strips and the shield's handle to a stout
    removable staff, known as the mgobo"; its top wound with strips of furry skin)
    https://en.wikipedia.org/wiki/Nguni_shield ;
  - "Buckler" (**read**) https://en.wikipedia.org/wiki/Buckler .
  - All masses are ESTIMATE.

## What is ESTIMATE

147 of the 156 new items carry at least one estimated number. Each has its basis in the generator
data. For most it is the mass alone, from the typical size of the type. The figures that are
sourced whole are these:

- red dot sight;
- PSO-1;
- AN/PVS-14;
- AN/PEQ-15;
- AKM steel and polymer magazines;
- SAPI and ESAPI plates;
- side armor plate;
- deltoid protectors;
- the Outer Tactical Vest's mass.

The estimates beyond mass are:

- the rail slots, PALS columns and belt centimetres each item takes;
- the capacities of the quivers, shell holders, bandoliers and cartridge box;
- lumens, the bipod leg height, the coin-cell battery of the pistol dot, and the pouches' stowage
  litres;
- every volume except the SAPI plates;
- all armor values, strikes and durabilities, which are game values on the scales above.

## Materials missing from data/materials.csv

The nearest existing material was used. This pass did not edit `data/materials.csv`.

| Missing | Used instead | Where |
|---|---|---|
| UHMWPE (Spectra, Dyneema) | `hdpe` | plate backings, named in specs (the polyethylene plate moved to `uhmwpe` once the materials pass added it, 2026-12-08) |
| boron carbide, silicon carbide, alumina | `ceramic` | SAPI, ESAPI, RF2 and side plates |
| glass-clad or laminated polycarbonate | `polycarbonate` | ballistic shield viewport |
| rawhide | (none now) | the shield rim moved to `rawhide` once the materials pass added it (2026-12-08); the Plains shield cover is buckskin, a leather, and stays on `leather` |
| horsehair, feathers | `wool` | crest, plume |
| glass-filled polymer | `plastic` | polymer AK and pistol magazines, foregrips |
| Kydex (acrylic-PVC sheet) | `pvc` | drop-leg holster |
| magnolia (honoki), lacquer | `birch` | saya |
| unspecified hardwood | `ash_wood`, `teak`, `pine` | mgobo, warangka, ebira |
| optical glass, tritium | none | inside the sights; their base material is the aluminium body |

## What the game cannot do with this set yet

Found while filling the rows and checked against the code on 2026-12-08. These are game work, not
data, and none was built:

> **The plan that answers this list: [docs/design/loadouts.md](../../../design/loadouts.md)**
> (written the same day). Slots, layers and hit locations: its section 4 and rungs 1 and 7; worn
> weight: rung 1; rounds and per-item state: sections 5.1 and 5.7, rung 5; the mounts themselves:
> rung 4; litres versus length: section 5.4, rung 3. The body's regions and layers are already
> data (`data/characters/body_regions.csv`, `body_layers.csv`).

- **Nothing reads attachments.** No mount state, no armor added by a plate, no strike from a
  bayonet. The loader request is in `schemas/attachment.toml`.
- **No waist, shoulder or across-the-chest slot.** Belts, battle belts, sword belts, bandoliers,
  baldrics, shoulder holsters, shell belts and the ebira are hosts with nowhere to be worn. The
  slots are `head`, `chest`, `legs`, `hands`, `feet`, `back`, `grip_r` and `grip_l`.
- **One piece per slot.** The arming doublet and a cuirass are both chest pieces, so the doublet's
  points and the breastplate's fittings cannot both be worn. A plate carrier over a soft vest
  cannot be layered either.
- **No hit locations.** A groin protector or a mandible guard protects the whole body.
- **Worn weight counts nothing.** A carrier with two ESAPI plates (6.2 kg) costs no effort.
- **Rounds are not tracked inside anything.** Magazines, quivers and chambers have capacities, but
  no item instance holds a count of rounds. Loading (a loader empties into the host; a magazine
  stays and feeds) needs per-item state, which is a save-format change.
- **One kind stands for families that do not interchange.** Examples: every bayonet pattern, every
  plate size, every holster. Split kinds only when the game needs the difference.
- **Launchers with no ammunition kind.** No host takes these yet:
  - the .45 ACP cartridge;
  - the .58 Minie ball;
  - the 9 mm suppressor (no threaded pistol barrel in the data);
  - the saddle scabbard (no saddle item).

  These have no cartridge kind at all: the blunderbuss, the percussion revolver, and the flintlock
  pistol's ball.

## Checks

A scratch checker (not committed; the permanent version is asked of toolsmith) was made to fail
first. It caught twelve planted faults, one of each kind:

- an unknown kind;
- a fitted item that does not fit its point;
- a bare host going negative;
- a comma in a description;
- a fractional item capacity;
- an em dash;
- a duplicate row;
- a row for a missing item;
- an LF-only line;
- a dead kind;
- an equipment id missing from items.csv;
- a duplicate item id.

On the real files it reports 0 errors. Four kinds are one-sided on purpose (listed above).
