# Loadouts: the body as a host, containment that means something, and the loadout designer

<!-- planned files: data/loadouts/ data/loadouts/new_character.ron data/inventory/compartments.csv
data/combat/strikes.csv data/combat/strike_calibration.ron data/inventory/reach.ron
data/characters/body_maps/ -->

> Plan written 2026-12-08 against the code and data as they stood that day. It is the plan the
> game's equipment work is built from, rung by rung (section 12). **Rung 0 has landed: data
> only.** The body's regions and layers are rows in `data/characters/body_regions.csv` and
> `data/characters/body_layers.csv` (schemas `schemas/body_region.toml` and
> `schemas/body_layer.toml`), and `schemas/equipment_slot.toml` now describes the real slot file.
> Nothing reads the new files yet. Since 2026-12-24 worn things are DRAWN as a list of layers with these layers'
> names, `data/characters/layers.ron` ([bodies-from-bones.md](bodies-from-bones.md), "Layers"): the suit and six
> armor plates on its mounts, looks only. The rungs below give them their protection and read the same rows. Companions: [progression-skills-gear.md](progression-skills-gear.md)
> (gear in the design bible), [two-realities.md](two-realities.md), [character-animation.md](character-animation.md)
> (the bodies, grips and sockets), and the item research of the same day,
> [attachments.md](../reference/research/2026-12-08-items/attachments.md) and
> [armor-and-shields.md](../reference/research/2026-12-08-items/armor-and-shields.md).

## 1. What was asked

The operator, 2026-12-08, verbatim:

> "I guess we're at the point of needing to design a comprehensive user friendly interface for
> designing character loadouts. I want to say like Helldivers 2 but, it's not particularly fine
> detail. We're wanting to be more exact. Like we want pockets to actually mean things are
> containable within. If someone wants a high powered shoulder mount flashlight they should be
> able to have that. They'll need the supporting gear for it but, the option needs to be there. We
> have back, hip, ankle, calf, and everything else where something could be equipped. Even as
> simple a shin spike makes sense to cause deadly injury view a kick. A leg without a spike is less
> lethal. Though a high powered kick, like one aided by an exosuit would be significantly stronger
> and thus more deadly."

Read as requirements, each answered by a section below:

| Asked | Where it is answered |
|---|---|
| A comprehensive, user friendly designer, quick like Helldivers 2's armory but exact | 9 (the screen; 9.9 its simple and exact views), 10 (the two modes) |
| Pockets mean things are containable within | 5 (containment) |
| A high powered shoulder flashlight is allowed, with the supporting gear it needs | 6 (supporting gear) |
| Back, hip, ankle, calf and every other place something could be equipped | 4 (the body as a host) |
| A shin spike makes a kick deadly; a bare leg is less lethal; an exosuit kick is stronger | 7 (strikes from the body) |

## 2. What exists today (checked against the code, 2026-12-08)

Build on these; never a second system.

| Piece | Where | State |
|---|---|---|
| Eight equipment slots: head, chest, legs, feet, hands (gloves), grip_r and grip_l (what each hand holds), back | `data/inventory/equipment_slots.json`, read by `load_equipment_slots` (`src/gui/loaders.rs`) | Live. One item per slot. No waist, shoulder, arm, neck or face place |
| Worn state: slot id to item id | `Outfit` in `crates/humanity-core/src/ecs/components.rs`, saved in the WorldSave | Live. Holds an item id only, so a worn item's wear and quality are dropped (below) |
| The equip bridge | `src/engine/frame_settles.rs` ("Equip/unequip bridge") | Live. Moves one item from the pack to its slot and back; a grip that takes a second hand (`data/characters/grips.ron`) clears grip_l |
| Wearable stats | `data/equipment.csv` and `EquipmentRegistry` (`crates/humanity-systems/src/equipment.rs`): armor per channel, clo, damage, range, grip, skill, stat modifiers | Live. `armor_from_worn` sums every worn item per channel and caps at 0.85, for the whole body |
| Mounts between items | `data/attachments.csv` (310 rows) over `data/mount_kinds.csv` (107 kinds); the fitted rule | Data only, merged today; no code reads it |
| The one mount concept in code | `HardpointSlot` and `Hardpoints` (components.rs) | No consumer |
| The pack | `Inventory` (`crates/humanity-systems/src/inventory/mod.rs`): flat slots of `ItemStack` (item id, quantity, wear, quality, food age), 65 L and 50 kg by default | Live. Volume is a hard gate since v0.727; items have no dimensions |
| Carrying weight | `crates/humanity-systems/src/encumbrance.rs`, `src/engine/carry_load.rs`; Settings > Gameplay > Carrying weight (Off, Forgiving, Realistic) | Live. The limit follows gravity; a large backpack's `carry_capacity` adds kg. **Worn items weigh nothing** |
| Combat | `crates/humanity-systems/src/combat/mod.rs`: channels kinetic, thermal, energy, chemical, radiation; `player_swing` | Live at the wolf tier. Bare hands are 3 damage at 1.5 m, written in code (`src/engine/frame_settles.rs`) |
| Wounds | `crates/humanity-systems/src/wounds.rs`, `data/medical/wounds.ron`, `falls.ron` | Live. Whole-body status effects: a bite, a burn, a sprained or broken ankle, a broken leg. No region on a wound |
| Bodies | MakeHuman bodies on the humanoid skeleton (`data/characters/skeletons/humanoid.ron`, VRM 1.0 role names, sockets grip_l, grip_r, back, hip_l, hip_r, head_top); garments hide skin by cover region (`scripts/gen-makehuman-body.js` COVER_REGIONS) | Live |
| What other players see | `PlayerLook` (`crates/humanity-core/src/player_look.rs`): body, shape, colours, and `LookWear` (hair, brows, lashes, the outfit's cosmetics by slot), sent in `game_join`, kept by the relay, every id cleaned | Live |
| Body heat | `crates/humanity-systems/src/body_heat.rs`: clo from worn items, activity in met from moving or sprinting | Live |
| Item data | `data/items.csv` (mass, volume, no dimensions); the weapons note has outer dimensions for many rows (`docs/reference/research/2026-12-08-items/weapons.md`, "Volume: stowed sizes") | Live |
| Real-life nested places | `data/places/seed.json` (person, shirt, pocket, wallet; a Mt. Rainier kit) drawn on the Avatar page | Labels only, the real-life side |
| Gameplay levels | `data/gameplay/levels.json` (Off, Forgiving, Realistic per system; a server's levels rule its world) | Live |
| Gamepad input | none in the engine yet (`docs/design/in-world-screens.md` notes it) | Not built |

**A bug found while reading:** equipping keeps only the item id (`outfit.equipped.insert(slot, item_id)`),
and taking it off adds a fresh stack, so a worn axe comes back with no wear and no quality grade.
Rung 1 fixes it by keeping the whole stack (section 5.1).

## 3. The decisions in one place

1. **The body is data.** Every place something can be worn or held is a row of
   `data/characters/body_regions.csv` (45 for the humanoid), and the order things go on is
   `data/characters/body_layers.csv` (skin, under, mid, armor, outer, load-bearing, cover, held).
   The eight slots retire into them at rung 1. Why a body file and not more mount kinds: a worn
   thing covers several regions at once and stacks over other worn things; an item-to-one-point
   mount (`attachments.csv`) cannot say either, and the body is not an item.
2. **A worn item says where it goes**: the regions it covers and its layer (`data/equipment.csv`
   gains `regions` and `layer` where it has `slot`). Held things use the same shape (the hands'
   held layer).
3. **One store.** Everything on a person, worn, held, mounted or packed, is a stack in that
   person's `Inventory`, tagged with its place. The `Outfit` map retires into it. The code that
   already counts, weighs, saves and moves stacks sees everything, so worn weight counts and nothing
   hides in a nested list.
4. **Containment is physical**: items get outer sizes, containers get compartments with inner sizes,
   mass limits and closures, and the fit test is real (a long item does not fit a short pocket; an
   open top lets it stick out). Pouches inside pouches nest.
5. **Supporting gear is said, never forbidden.** A powered item needs a power source, a connection
   and a mount; the loadout says in words what is missing and why. Power cells and connectors are
   mount kinds (a cell fits a battery compartment exactly as a cartridge fits a magazine).
6. **Strikes are physics.** A strike's energy comes from the move's speed and effective mass; what
   is at the striking point changes its mass, contact area and wound (a shin spike makes part of a
   kick a stab); an exosuit's power raises the speed. Damage points come from energy through a
   calibration file anchored to today's numbers.
7. **Armor protects where it covers** (realistic mode): a hit lands on a region; each worn piece
   over that region applies its resistance; wounds carry their region. Forgiving mode keeps today's
   whole-body sum.
8. **One judge.** A pure function in `humanity-systems` evaluates a loadout (fit, totals, warnings
   with reasons). The designer, the world and a server all call it, so they never disagree.
9. **Loadouts are files** a person can open in Notepad, share and mod: RON in the user's data
   folder, presets in `data/loadouts/`, reloaded while the app runs.
10. **Native first, phone-sized, every input.** The designer is an egui page that works with mouse,
    keyboard, touch and (when the engine has one) a gamepad; a flat body map works everywhere and
    the 3D figure is added on top in the world.
11. **Two modes**: Forgiving (the default) and Realistic, one Settings > Gameplay level, with
    Carrying weight staying its own setting.
12. **Only what others can see is sent**, on change, never per frame: concealed gear, pocket
    contents, charge and rounds stay on the machine that owns them.

## 4. The body as a host

### 4.1 Regions

Rung 0's rows, grouped by the zone the simple view shows (section 9.9). Left and right regions
are separate rows that mirror each other.

| Zone | Regions |
|---|---|
| head | head (the crown, where hats and helmets sit), face, eyes, ear_l and ear_r, neck |
| torso | shoulder_l and _r (where straps bear), armpit_l and _r (the gap under the arm), chest, abdomen, side_l and _r (the flanks, where side plates go) |
| back | upper_back, lower_back |
| waist | waist (the belt line: a band with no skin of its own), hip_l and _r, groin, buttocks |
| arms | upper_arm, elbow, forearm, wrist, each side |
| hands | hand (with its grip socket: the held layer), fingers (rings), each side |
| legs | thigh, knee, shin, calf, each side |
| feet | ankle, foot, each side |

Each row carries (schema `schemas/body_region.toml`):

- the **bone** it rides on (a humanoid role) and its **socket** if it has one, so a worn model
  follows the right bone and a hit on a bone lands on its region;
- its **look cover** (the mesh region whose skin a garment hides), so a garment's hidden skin is
  derived from the regions it covers and nobody writes the mesh's region list by hand;
- its **surface share** (the Wallace rule of nines per group, summing to 100; the split inside a
  group an estimate guided by the Lund and Browder chart), for hits nobody aimed;
- its **reach class** (hand, easy, awkward, crouch), the base of reach times;
- what lies **beneath** (brain, airway and carotid arteries, heart and lungs, kidneys, the femoral
  and axillary arteries, the long bones and joints), for how bad a wound there is;
- the **layers** it offers and how many items at each (`skin:1|under:1|mid:2|armor:2|...`).

Striking surfaces are named in the regions' descriptions (the knuckles of a hand, the point of
an elbow, a knee, a shin, the ball and heel of a foot) and in the strikes file of rung 8, which
names regions.

### 4.2 Layers

| Order | Layer | What sits there | Hides what is under it |
|---|---|---|---|
| 0 | skin | rings, earrings and earplugs, contact lenses, a watch, a bandage | no |
| 1 | under | underwear and base layers, socks, glove liners, a skullcap, an ankle holster under the trousers | yes |
| 2 | mid | shirts and trousers, sweaters and fleeces, a gambeson or arming doublet as padding | yes |
| 3 | armor | mail, plate, soft armor, helmets, greaves, a plate carrier | yes |
| 4 | outer | coats and jackets, overtrousers, a tabard, boots and gloves | yes |
| 5 | load-bearing | belts, harnesses, chest rigs, packs, holsters, bandoliers, an exosuit frame | no |
| 6 | cover | a poncho, a cloak, a ghillie suit, a rain cover: over everything, the pack too | yes |
| 7 | held | what a hand grips (not worn) | no |

The order is a default. A worn item's row may allow more than one layer, and the wearer picks:
a plate carrier sits at armor under a winter coat or at load-bearing over it; a sabaton goes over
a shoe; an ankle holster goes under the trousers (concealed, slower to reach) or over them.

### 4.3 What may stack

Two rules, both data, added in two rungs:

1. **Counts (rung 1, both modes).** A region takes at most its count at each layer: a torso takes
   two mid items (a shirt and a fleece) and two armor items (mail under a coat of plates, soft
   armor under a carrier), a wrist takes two skin items (a watch and a bracelet), fingers take
   eight rings, a hand holds one thing. An item covering several regions needs a free place at its
   layer on every one of them.
2. **Bulk and room (rung 12, Realistic).** Each worn item has a bulk (how thick it stands off the
   body, mm) and a room (how much its cut leaves for what goes under it, mm). On every region it
   covers, the bulk of everything under it must fit its room: a fitted cuirass goes over an arming
   doublet but not over a down parka; a poncho cut for a pack has the room for one. The layers
   give defaults so a row only states its own numbers when they are known.

Worked stacks the rules must allow: a gambeson (mid) under a mail hauberk (armor) under a coat of
plates (armor, the region's second armor place); a concealable soft armor vest under a shirt (its
row allows the under layer as well as armor, so the shirt at mid goes over it); a plate carrier
over a coat (load-bearing); a poncho over a pack (cover).

### 4.4 What a worn item says (data/equipment.csv from rung 1)

| Column | Meaning |
|---|---|
| `regions` | The body regions it covers, joined by `|` (replaces `slot`). A pair (gloves, boots) names both sides; a one-sided item names one side and the designer offers the mirror |
| `layer` | Its default layer |
| `layers` | Other layers it may take, joined by `|` (blank: only `layer`) |
| `coverage` (rung 7) | Share of each region it really covers, `region:share` (a breastplate leaves the armpits open; a visor has a slit), default 1 |
| `bulk_mm`, `room_mm` (rung 12) | The fit rule above; blank takes the layer's default |
| `conceals` (rung 6) | Overrides the layer's default (a mesh vest hides nothing; a long coat hides a hip holster) |

Today's slots map to default regions, applied by a one-off script at rung 1 and then reviewed row by
row (a helmet's ears, a long coat's thighs):

| Slot today | Default regions | Default layer |
|---|---|---|
| head | head (helmets add ear_l, ear_r; closed helmets add face, eyes, neck) | mid for hats, armor for helmets |
| chest | chest, abdomen, side_l, side_r, upper_back, lower_back (sleeved: upper arms, elbows, forearms) | by the row: mid, armor or outer |
| legs | hip_l, hip_r, groin, buttocks, thigh_l, thigh_r (long: knees, shins, calves) | mid or armor |
| feet | foot_l, foot_r (boots add ankle_l, ankle_r) | outer |
| hands | hand_l, hand_r, fingers_l, fingers_r | outer (gauntlets: armor) |
| back | upper_back, lower_back, shoulder_l, shoulder_r | load-bearing |
| grip_r, grip_l | hand_r (held), hand_l (held); a second-hand grip takes both | held |

The belts, harnesses and holsters that `attachments.csv` describes as "Worn at the waist (no
waist slot yet)" get their regions here: a belt at waist (load-bearing), a shoulder holster at
armpit and the opposite shoulder, a bandolier from one shoulder across the chest.

### 4.5 Held things and slung things

A hand's held layer holds one thing in its grip socket. A two-handed grip (grips.ron's second hand)
holds both hands' places. A slung rifle is not held: its sling fits the body like a worn strap (a
sling at load-bearing over a shoulder and the upper back, or across the chest), and the rifle hangs
from the sling's point (`attachments.csv` sling kinds), so "sling it" frees both hands and keeps it
reachable.

Shields follow the same split. A shield strapped to the forearm (enarmes, a targe) is worn at the
forearm's load-bearing layer and its hand stays free to grip a spear or the reins; a hand-held
shield (a buckler, a riot shield) takes the hand's held place. On the march either hangs on the
back by its guige or straps, at the upper back's load-bearing layer.

### 4.6 Other bodies

Every row names its plan. A dog's harness and pack, a horse's saddle (`saddle_rigging` is already a
mount kind) and a mech's hardpoints are rows of their own plans with their own skeletons, added when
those bodies wear things; never a code branch.

## 5. Containment that means something

### 5.1 One store: every item on a person is a stack with a place

The person's `Inventory` keeps its flat list of `ItemStack`s, and each stack gains a **place**:

| Place | Means |
|---|---|
| `Worn { regions, layer, order }` | On the body (order breaks ties inside a layer) |
| `Held { hand }` | In a grip (a second-hand grip records both hands) |
| `In { parent, compartment }` | Inside a compartment of another stack (a pocket, a pouch, the pack) |
| `On { parent, point, at }` | Mounted on a point of another stack (a pouch on PALS, `at` = how far along the webbing or belt; a round on a magazine's feed) |

`parent` is the other stack's **instance id**, a number unique within the store. A stack with an
instance id is one item (quantity 1) unless it is a run of identical rounds or cells on one point.

Why this shape and not a tree of nested inventories or a list inside each mount point:

- **Everything is already counted.** `count_item`, `remove_item`, the weight and volume pass, the
  save, trades and the crafting that takes from the pack all walk `Inventory.slots`. With places,
  a bandage in a vest pocket, a plate in a carrier and a magazine in a pouch are still stacks in
  that list, so worn weight counts the day this lands and no rule has to learn recursion.
- **Moving a parent moves its contents** without touching them: their places name the parent, not
  a body region. Moving a filled pouch to home storage moves the pouch and every stack whose parent
  chain leads to it, together.
- **The mount system stays one system.** `HardpointSlot` becomes the parsed form of one `offers`
  entry (name, kind, capacity, offset), as the attachments schema asked, and what is mounted is the
  mounted stack's `On` place. A mech or a placed weapon rack (a world entity) keeps `Hardpoints`
  for its points and its mounted things are stacks with `On` places in that entity's store. One
  rule (does this fit that point?), one record (the stack's place).
- **The `Outfit` map retires** into `Worn` and `Held` places. A cosmetic becomes an ordinary owned
  item with no stats (cosmetics already are items), and a new character starts wearing a starting
  loadout file's clothes (`data/loadouts/new_character.ron`). The worn stack keeps its wear and
  quality, which fixes the bug in section 2.

A place's parent chain is at most eight deep (a wallet in a pocket of a jacket under a pack is
four); deeper is refused with words, so a broken file cannot loop.

### 5.2 Item sizes

`data/items.csv` gains `size_cm`: the stowed outer size as length x width x height, e.g. `31x4x2`
for a fixed-blade knife, and `soft` (yes or no) for items that conform (clothing, rope, a sleeping
bag rolls). Volume stays as it is (the three 2026-12-08 sets already take the stowed outer size,
and the weapons note lists the sizes it used; the older rows that still take the material formula
get sizes in the same pass that fixes their volumes). `size_cm` for a rigid item and `volume_l`
must agree within packing (the box's volume is at least the item's volume); a check refuses a
row where they do not.

### 5.3 Compartments

A new data file, `data/inventory/compartments.csv`, one row per compartment of an item:

| Column | Meaning |
|---|---|
| `item` | The items.csv id (a pair of trousers, a pouch, a pack) |
| `compartment` | Its name within the item (`front_l`, `cargo_r`, `main`, `lid`, `hip_belt_r`) |
| `inner_cm` | Inner size, length x width x depth |
| `max_kg` | What it holds before it tears or sags out of shape |
| `closure` | open, snap, hook_and_loop, zip, buckle, drawstring, lid (a row of the closures tuning table, rung 6) |
| `overhang_cm` | How far a long item may stick out of an open top (an umbrella in a side pocket, a baguette in a tote); 0 when it closes |
| `worn_access` | yes = reachable while the item is worn (a hip belt pocket); no = the item must come off first (a pack's main bag) |
| `region` | For a garment's pocket, the body region it sits on (trousers' `front_l` on `thigh_l`), so reach and concealment follow the body |
| `takes` | Optional: content classes it refuses or keeps (a dry bag keeps water out; a canteen pouch holds a canteen); blank for any solid item |

Liquids stay with the typed containers (`crates/humanity-systems/src/inventory/containers.rs`):
a canteen or a hydration bladder is a vessel whose contents are the vessel's state (rung 5), and
its pouch is a compartment that takes it. The attachments column `stowage_l` (general litres a
pouch adds to the pack) is removed in the same change: a pouch's inside is a compartment.

### 5.4 The fit test

An item fits a compartment when all of these hold (the one judge, section 9.12):

1. **Size**: sort both sizes largest first; each of the item's three sides is no longer than the
   compartment's (the standard box-in-box test; it never claims a fit that does not exist, and
   ignores the rare diagonal fit). A long item may exceed the depth by up to `overhang_cm`.
   A soft item fits by volume with its smallest side squeezed to a third (a rolled shirt).
2. **Volume**: the contents' volumes add up to no more than the inner volume times a packing share
   (rigid items leave gaps; the share is tuning, 0.75 as a start, ESTIMATE).
3. **Mass**: the contents weigh no more than `max_kg`.
4. **Kind**: `takes`, when set, allows it.

Forgiving mode checks volume and mass only, so day-to-day play stays simple; Realistic adds size.
Worked examples: a knife longer than a trouser pocket is deep does not go in it, but rides in a
sheath on the belt; a longsword (120 x 25 x 4 cm, 12 L, by the weapons note's stowed sizes) passes
the litres test for a 65 L pack and fails its length (the same note puts such a pack at about 55
to 60 cm tall), so it hangs in a scabbard at the hip or on the back; a long gun straps to a pack's
side through its compression straps (a mount point, rung 4); the six shields larger than the pack
(`armor-and-shields.md`) go on the back by their guige or straps, never inside.

### 5.5 Nesting, mass and what moves together

Mass flows up: everything a stack holds or carries is part of its mass, and everything on the
person is part of the person's load (section 7.7). Taking off a vest takes off what is mounted
on it and what is in its pouches, and the designer shows that before it happens ("Taking off the
vest takes off 9 things, 6.1 kg"). An item cannot be put inside something it contains.

### 5.6 Quick versus packed

Every stack on a person has a reach time (section 8): what is in a hand is instant, a pistol in a
hip holster is about a second, a bandage in a buttoned thigh pocket under a coat is several, and
the stove in the pack's main bag needs the pack off. The quick bar (the hotbar today) offers what
can be reached under a threshold, so "packed" and "ready" are real states, not two lists.

### 5.7 Per-instance state

What one item carries that its type does not:

| State | How it is held |
|---|---|
| What is in it, what is on it | Other stacks' places (5.1); nothing on the stack itself |
| Rounds in a magazine, a chamber, a tube | Stacks of cartridges `On` the feed point, ordered by `at` (top first): a run of 25 ball over 5 tracer is two stacks. A loader (a stripper clip, a speedloader) empties into its host and comes away; a magazine stays and feeds (the attachments schema's one behaviour rule) |
| Charge | `charge_wh` on a cell, a battery pack or a device with a built-in battery (rung 5) |
| Liquid | The typed container's contents (a canteen half full of water) |
| Wear and quality | Already on `ItemStack`; now kept when worn |
| Enchantments | `progression-skills-gear.md` deferred them to per-stack metadata; they land as one more optional field here, after base gear works |

To keep plain stacks small, everything new except `id` and `place` sits in one optional boxed
field, so a stack of 50 iron ore saves as it does today plus a place.

### 5.8 Save-format changes (for migration-guard)

Each rung that changes what a save holds names it here, and the change goes past migration-guard
before it ships. No migration code before v1.0 (CLAUDE.md), so the guard's job is to confirm what
an older save does on load and that nothing else is lost by accident:

| Rung | What changes | An older save on load |
|---|---|---|
| 1 | `ItemStack` gains `id` and `place`; `Outfit` is removed from the WorldSave and from the player entity; `PlayerLook.wear.outfit` (slot to cosmetic) becomes the visible list (section 11) in both the app and the relay | Loads with nothing worn: the worn items lived only in `Outfit` and are gone. The pack's stacks load with no place and are placed into the pack's main bag on the first tick |
| 3 | Compartment contents (`In` places); the starting pack becomes an item; `Inventory.volume_capacity_l` stops being a setting and is the sum of free compartment space; `stowage_l` removed from attachments.csv | Pack stacks are placed into the worn pack's compartments; what does not fit is dropped at the player's feet in the world, never deleted |
| 4 | `On` places for mounts | No mounts to lose |
| 5 | `charge_wh`, rounds as stacks on feed points, vessel contents | Loads full and empty as the item type says |

The ship's stores and the fleet's storage refuse a container that is not empty ("Empty it first"),
so a pouch can never carry its contents through a gift twice or not at all.

## 6. Supporting gear: power, connections, mounts

### 6.1 The rule

Any choice the data allows is allowed. What a choice needs and lacks is said in words where it is
made, and the world plays it truthfully: a lamp with no power does not light. The designer never
greys out a choice for missing support; it marks it and lists what would complete it.

### 6.2 Power as data

- **Cells and connectors are mount kinds** (family `power` in `data/mount_kinds.csv`, added at
  rung 5): `cell_aa`, `cell_cr123a`, `cell_18650`, `cell_cr2032`, `usb_c`, a barrel plug, and an
  exosuit's bus. A battery compartment is an `offers` entry (`cells:cell_cr123a:2`), a cell fits it
  (`fits = cell_cr123a:1`), exactly as a cartridge fits a magazine. The attachments `specs` already
  name batteries for display (`battery=CR123A`); rung 5 turns them into these points.
- **Capacity and limits are numbers on the cell or pack**: `capacity_wh` and `max_w` (the most it
  can give at once). From the List of battery sizes (read 2026-12-08): a CR123A lithium cell is
  1,500 mAh at 3 V, so 4.5 Wh; an AA alkaline 2,700 mAh at 1.5 V, about 4 Wh; an 18650 lithium-ion
  cell 500 to 4,050 mAh at 3.6 to 3.7 V, so up to about 15 Wh.
- **Devices draw watts**: `draw_w` per mode (a lamp's low and high, a night-vision tube's one).
- **Cables are items** whose two ends fit two connector kinds and whose length must span the
  distance between the regions they join, measured between the regions' bones on the person's own
  skeleton (shoulder to hip is about half a metre on an adult).

### 6.3 Worked example: the high-powered shoulder lamp

A person wants a 3,000 lumen lamp on the right shoulder.

1. **Mount.** The lamp has no strap of its own. It fits one column of PALS webbing
   (`pals_webbing:1`), which many vests and packs carry on their shoulder straps: rung 4 gives
   those rows a webbing point per shoulder strap where the real item has one (the Outer Tactical
   Vest's `shoulders` point today is the deltoid protectors' `vest_shoulder_mount`, a different
   thing). If nothing on that shoulder offers webbing, the designer says: "The lamp needs
   something to hold it on the shoulder: a vest or pack strap with webbing."
2. **Power.** At roughly 100 lumens a watt from the battery (LED lamps run 75 to 217 lumens a watt
   by the Luminous efficacy table, read 2026-12-08; a small light driven hard sits low in that
   range, so 100 is an ESTIMATE), the lamp draws about 30 W. One CR123A holds 4.5 Wh: 9 minutes,
   if a cell that size could give 30 W at all (its `max_w` says it cannot). A pack of four 18650
   cells (about 50 Wh) runs it about an hour and forty minutes. So the words are: "The lamp draws
   30 W. It needs a battery that can give 30 W: a pack on the belt with a USB-C cable. One lamp
   cell would last 9 minutes, and cannot give that much at once."
3. **Connection.** A cable from the belt pack to the lamp, long enough from hip to shoulder, run
   under or over the coat (over is faster to fix, under is protected).
4. **Totals.** Mass of lamp, pack and cable added at their regions; power shown as draw against
   supply with the run time; the lamp's light is gameplay state (on or off) and its cone is drawn
   locally by each client.

`battery_pack_0` (0.3 kg, "Rechargeable lithium power cell") and `flashlight_0` already exist in
items.csv; rung 5 gives them sourced capacities and adds the lamp and the cable.

### 6.4 Night vision on a helmet

The chain is already data: helmet, shroud (`nvg_shroud_holes` or a socket), mount arm, monocular
(`night_vision_monocular_0`, one AA by its specs, the AN/PVS-14 at 351 g). The loadout adds what
the chain implies: the cell (the monocular's battery compartment), the counterweight on the
helmet's rear panel (`helmet_rear_panel`), and the neck load (a front-heavy helmet; Realistic mode
counts the moment at the head in the load section). Missing any link is a line in words.

### 6.5 The exosuit

An exosuit is a worn host and supporting gear at once: worn at load-bearing over the legs, hips and
back (its frame's mass placed region by region), it offers points (a pack frame, a tool arm, its
power bus) and needs power. Real present-day suits, as rows with their sources (section 14):

| Suit | What it does | Numbers |
|---|---|---|
| HULC (Ekso Bionics and Lockheed Martin, announced 26 February 2009) | Carries a load to the ground through its legs | "up to 200 lb" (91 kg), "a top speed of 10 miles per hour", a 2012 claim of eight hours on marches (Wikipedia, read); 53 lb (24 kg) itself (Military & Aerospace, search) |
| Guardian XO (Sarcos) | Full-body lift assist | 200 lb (90 kg) lifted feeling like about 10 lb, strength amplified "up to 20x", 500 Wh packs of 12 lb each, under 400 to 500 W, 2 to 8 h by version (IEEE Spectrum and others, search) |

Unpowered, the frame is dead weight on the wearer and stiffens the joints. Its strike effect is in
section 7.5; whether the game also has speculative future suits is a question for the operator
(section 13, Q2).

### 6.6 The words

Every missing-support line is a key in `data/i18n/en.json` with placeholders (`loadouts.needs.power`:
"{{item}} draws {{watts}} W. It needs a battery that can give {{watts}} W.", and so on), with a
Find it action that filters the item list to what would complete it.

## 7. Strikes from the body

### 7.1 Today

F swings what the right hand holds (its `data/equipment.csv` damage and range) or bare hands at 3
damage and 1.5 m, both written in `src/engine/frame_settles.rs`. A landed strike trains the
weapon's skill (`unarmed` for bare hands). Every number here moves to data (CLAUDE.md, moddable
with a text editor).

### 7.2 Moves as data

`data/combat/strikes.csv` (rung 8), one row per move: the striking region and surface, contact
area, effective mass, speed (untrained to trained), mechanism, reach, skill and the animation clip.
The sourced speeds and forces:

| Move | Striking surface | Speed at impact | Force measured | Source |
|---|---|---|---|---|
| Straight punch | knuckles (hand) | 9.14 m/s mean, effective mass 2.9 kg | 3,427 N mean | Walilko, Viano and Bir 2005, Olympic boxers (search) |
| Front kick | ball of the foot | 5.2 to 16.7 m/s | 466.6 to 7,790 N | Corcoran et al. 2024 review (read) |
| Roundhouse kick | shin or instep | 6.9 to 18.3 m/s | 172.0 to 6,400 N | same |
| Side kick | heel | 5.6 to 12.7 m/s | 461.8 to 9,015 N | same |
| Back kick | heel | 6.0 to 12.2 m/s | 562.4 to 8,569 N | same |
| Elbow, knee, stamp, head butt | elbow point, knee, heel, forehead | ESTIMATE until read | ESTIMATE | to be sourced at rung 8 |

The review warns that the studies measured force in different ways, so the ranges are wide; the
game uses speeds (which agree better) and works out energy, rather than borrowing forces.

### 7.3 Energy, then damage

A strike carries kinetic energy E = ½ m v², m the effective mass and v the speed at impact. A
trained punch at the boxers' mean is ½ x 2.9 x 9.14² = about 121 J. Damage points come from energy
through a calibration file (`data/combat/strike_calibration.ron`, Notepad-editable), one factor per
mechanism, anchored so today's numbers hold where they are already used: if an untrained punch
lands at about two thirds of the trained speed (ESTIMATE), its 54 J is today's 3 points, so blunt
is about 0.056 points per joule. A full roundhouse at 12 m/s with an effective mass near 5 kg
(ESTIMATE) is about 360 J: some 20 points of blunt harm, a broken rib's worth, not a stab.

**Mechanism** (blunt, cut, pierce, ballistic) is the new part. Kinetic stays one channel for
Forgiving mode and for armor values already authored; Realistic mode reads each strike's
mechanism and each armor row's factor per mechanism (mail stops cuts well and blows poorly; a
gambeson the reverse), default 1.

### 7.4 What sits at the striking point

The loadout supplies the striking surface: whatever is worn at the striking region, outermost, is
what lands.

- **Mass**: a steel sabaton or a heavy boot adds its mass to the kick's effective mass, and slows the
  leg (the speed a body reaches falls as the swung mass rises; the clip's speed is scaled by the
  energy the leg can give).
- **Contact area and mechanism**: a shin spike puts the whole kick behind a point. Part of the
  kick becomes a stab, as deep as the spike is long, at the region it lands on (a pierce wound
  that bleeds, as a knife's does); the rest still lands blunt. **A bare shin only ever bruises and
  breaks; a spiked shin can open an artery.** Knuckle dusters, a gauntlet, a spiked boot and an
  elbow spike work the same way: each is an item worn at its region with a strike row of its own
  in `data/attachments.csv` columns (damage, mechanism) or the strikes file.
- **The striker's own body**: kicking a greave with a bare shin hurts the kicker (Realistic); a
  shin guard protects the kicker and blunts the kick.

### 7.5 What an exosuit's power multiplies

An exosuit adds power at the hip and knee. Its row gives an `assist` (how much faster its joints
can drive the limb than the wearer alone), a speed cap, the mass it adds on each limb, and whether
it braces (carries the strike's reaction to the ground). Energy goes with the square of speed, so
a 1.5 times faster kick carries 2.25 times the energy, and the frame's own mass on the shin adds
more (5 kg to 7 kg of effective mass is 1.4 times again, ESTIMATE): about three times a bare kick.
A frame that does not brace passes the reaction into the wearer's own knee and hip, which
Realistic mode turns into the kicker's injury. Today's real suits carry and lift; none is built to
kick (section 6.5), which is why Q2 asks how far the game extrapolates.

### 7.6 Hit locations and coverage

Realistic mode, rung 7:

1. **Where a hit lands.** An aimed strike or shot targets the region under the crosshair on the
   target's body (the bone the ray meets, then the region on that bone facing the attacker); skill
   narrows the scatter to neighbouring regions (neighbours come from the skeleton: same bone,
   parent or child). An unaimed hit (a falling rock, fragments, a bite from below) picks a region in
   proportion to its surface share on the side facing the source: a wolf bites legs and forearms, a
   fall lands on the feet and ankles (falls.ron's wounds already say ankle and leg).
2. **What protects it.** The pieces worn over that region, outermost first. Each passes
   (1 - resistance x its coverage roll) of the hit, so layers multiply: a carrier at 0.03 over a
   plate at 0.25 passes 0.97 x 0.75 = 0.73 of a kinetic hit to the chest and nothing to the
   unarmored arm. A region's protection is capped (0.95, tuning) so nothing is immune.
3. **What it leaves.** The wound carries its region (`Injury` and the wound's status effect gain a
   `region`): a bleeding thigh, a broken left forearm. Region matters to the body: a broken arm cannot
   hold a two-handed grip; a leg wound slows walking (falls already do); a tourniquet treats only a
   limb. `beneath` decides how bad (a hit over the heart or a femoral artery is worse than one over
   the shin).

Forgiving mode keeps today's rule: every worn piece adds to one whole-body resistance per channel,
capped at 0.85, and wounds are whole-body as now.

### 7.7 Worn weight and the body's load, in real numbers

Rung 9 (rung 1 already makes worn mass count toward today's limit):

- **Everything counts**: worn, held, mounted and packed mass is the load.
- **Where it sits matters**: a kilogram on the feet costs far more than one at the waist. Browning
  and others (2007) measured 42.6 ml of oxygen a minute per added kilogram on the feet against 9.6
  at the waist, about 4.4 times (search, secondary quotation); a review's figures (each kilogram on
  the foot 7 to 10 percent more energy, on the thigh 4 percent; search) imply larger factors.
  Rung 9 reads both papers and sets a per-region factor in data; until then no factor is in the
  rung 0 files.
- **Energy**: the Pandolf equation (Pandolf, Givoni and Goldman 1977; Wikipedia, read)
  M = 1.5W + 2.0(W + L)(L/W)² + η(W + L)(1.5V² + 0.35VG), watts, for body mass W, load L, speed V,
  grade G and terrain η. For a 70 kg person at the Realistic walking pace (1.4 m/s, flat, firm
  ground): 311 W unloaded, 394 W with 22 kg, 454 W with 33 kg. The ratio to the unloaded rate scales
  the activity's met in the body heat model (walking's 2.0 met becomes 2.9 at 33 kg), so a heavy
  kit makes the wearer hot and thirsty by the existing model, and drains energy faster. The
  equation is known to underpredict heavy loads and speeds (same source), which the factor in data
  can correct.
- **Limits**: US Army FM 21-18 (1990) set a fighting load of 48 lb and an approach march load of
  72 lb, which are 30 and 45 percent of an assumed 160 lb soldier (search, several sources). In
  Realistic mode the comfortable limit is a share of the character's own body mass (30 percent for
  moving freely, 45 percent for marching; tuning), still scaled by gravity as now
  (`encumbrance::limit_here_kg`). Over the march share, walking slows by today's rule. Forgiving
  mode keeps today's 50 kg plus gear bonus and its warning.
- **Packs and exosuits**: in Realistic mode a pack's effect is its compartments and where it puts
  the load (a hip belt moves load from the shoulders to the hips), so the `carry_capacity` bonus
  retires there; an exosuit subtracts the mass its frame carries to the ground (`load_support_kg`)
  while powered, and adds its own when not.

## 8. Reach, quick access and concealment (rung 6)

**Reach time** for a stack on a person is a sum of tuning numbers in a data file
(`data/inventory/reach.ron`): the region's reach class (hand, easy, awkward, crouch), each
covering layer over it (opening a coat), each closure on the way (a snap, a zip, a buckle), taking
off the container if `worn_access` is no (a pack's main bag), and a search share for each other
thing in the same compartment; the skill that fits the item (pistol draw is a practice of its
weapon skill) shortens it. Forgiving mode uses one short time for anything not packed away. The
hand reaches the region's bone (an animation target), so the reach is seen.

**Quick slots** list what can be reached under a threshold; a slot that names a packed item says
so and how long it would take.

**Concealment**: a worn or mounted item is visible unless something that conceals covers its
region above it, and too big a thing under a cover shows (a rifle under a coat). Other players
receive only the visible list (section 11). Whether a server may force weapons to show is Q4.

## 9. The loadout designer screen

### 9.1 Where it opens

| From | How |
|---|---|
| The game | A key (rebindable in Settings > Controls, `crates/humanity-core/src/input/bindings.rs`, and listed in `data/keymaps.ron`); the Avatar page's Equipment section ("Open the loadout designer"); a home's wardrobe or armory (walk up and use, as the wardrobe opens the showroom today); the respawn screen (choose the kit you come back with, `respawn-and-revival.md`) |
| The app | The **Gear** part of the Workshop, one of Play's pages ([top-menu-and-game-pages.md](top-menu-and-game-pages.md) section 11; a page of its own until 2026-12-24). It designs from every item the game knows without entering the world; applying a loadout happens in the world. On a phone it works fully as a designer (no 3D needed) and says that applying needs the world |
| Real life (later) | The same screen over your real possessions and your real body (Life, beside the possessions list that `two-realities.md` plans): a hiking kit's real weight as a share of your real body mass. Same components, different data, separate place |

### 9.2 Layout

Wide (desktop, 900 points and up), three columns sized as shares of the window (no fixed widths):

```
+------------------+----------------------------------+------------------+
| THINGS           |  BODY                            | TOTALS           |
| search  [....]   |  front        back               | Mass  14.2 kg    |
| Owned | Storage  |   (o)          (o)               |  20% of you      |
| | Everything     |  /|\  hips   /|\                 | Space  pockets   |
| Clothing         |   |   shin    |                  |  6.1 of 9.0 L    |
| Armor            |  / \  calf   / \                 | Power  30 W of   |
| Carry            |                                  |  60 W, 1 h 40    |
| Weapons, Tools   |  [ selected region's stack ]     | Protection map   |
| Power, Medical   |  skin  watch                     | Warmth 1.4 clo   |
|  [item cards:    |  mid   long sleeve shirt         | Ready under 2 s  |
|   name, kg, size,|  armor  -                        | Missing (2)      |
|   fits dot]      |  outer jacket   ...              |  lamp: power     |
+------------------+----------------------------------+------------------+
| Night patrol v  Save  Save as  Share  Apply  Undo Redo  Simple | Exact |
+------------------------------------------------------------------------+
```

Narrow (a phone, under 600 points): one column with three tabs, **Body**, **Things**, **Totals**,
and the bottom bar; a tapped region opens its stack as a sheet over the body.

### 9.3 The body view

The flat body map is drawn from the person's **own shaped mesh**, projected front and back, with
each vertex assigned to a region by its bone, its side and the way it faces (front or back), so the
map matches the body they chose and a new body plan draws its own map with no hand-drawn shapes. On
a phone, or before the look is built, the base body's map (generated by a script from the same mesh
into `data/characters/body_maps/`) stands in. Each region shows a small badge of what is worn
there and a colour for the chosen overlay (protection, warnings, reach). In the world, the 3D figure
on the showroom stage (`src/gui/pages/showroom.rs`) wears the real models beside the map (rung 11).

### 9.4 Building quickly

- **Start from something**: your current kit, a preset (`data/loadouts/`: hiker, firefighter,
  patrol, knight, survivor), or a saved file.
- **Drag** an item card onto the body or onto a point of something worn; or select it and press
  **Put on**, which places it at the best place its row prefers (a right-handed person's holster
  goes to the right hip) and says where.
- **Mirror** a one-sided choice to the other side; **Swap** sides; **Take off** with its contents
  shown; **Undo** and **Redo** for every change.
- **Search** across everything; filters for what you own, what is in home storage, and everything
  the game knows (design now, gather later).

### 9.5 Building exactly

- A region's **stack**: every layer with its places and what fills them, in order from the skin.
- A worn host's **points**: a PALS panel as a grid of columns with each pouch's columns, a belt as a
  strip from front to back with each item's position (appendix, hip, small of the back), a helmet's
  rails and shroud, a carrier's plate pockets.
- A container's **compartments**: inner size, fill by volume and mass, closure, and the items inside
  with their sizes; a long item shows how far it sticks out.
- **Per-region numbers**: protection by channel and mechanism, coverage gaps, reach time.

### 9.6 Compatibility as it is chosen

The moment an item is picked up, every place on the body and on every worn host is classed:
**fits**, **fits with a note** (it covers a holster, which becomes slower; it crosses the 30 percent
line; it needs power), or **no place**, each with its reason in words: "Too long for this pocket:
31 cm, the pocket is 18 cm deep", "The vest's webbing is full: 6 of 6 columns used", "Both hands
hold the rifle". Class is shown by colour, icon and words together, never colour alone (theme
tokens for each class, added to `data/gui/theme.ron` when built).

### 9.7 Totals

- **Mass**: worn, held and packed; in Realistic, as a share of the character's body mass with the
  30 and 45 percent lines; where it sits on the body.
- **Space**: each container's fill, and the pockets together.
- **Power**: draw against supply, run time at the chosen modes.
- **Protection**: a body map shaded per channel (kinetic, thermal, energy, chemical, radiation), and
  the whole-body figure Forgiving uses.
- **Warmth**: clo, with what that means outdoors today (the body heat model's own words).
- **Ready**: what can be reached under the quick threshold.
- **Missing**: every unmet need in words, each with Find it and a jump to the item.

### 9.8 Input

| | Mouse | Keyboard | Touch | Gamepad (when the engine has one) |
|---|---|---|---|---|
| Choose a region | click | arrow keys move between regions on the map (by position) | tap | stick or pad moves between regions |
| Open its stack | click | Enter | tap | A |
| Pick up an item | drag, or click then Put on | Tab to the list, type to search, Enter | tap then tap a place, or long-press to drag | A on the item, A on the place |
| Take off | right-click menu, or drag out | Delete | the sheet's Take off | X |
| Details | hover | Space | press and hold | Y |
| Switch Body, Things, Totals | (all shown) | Ctrl+1, 2, 3 | tabs | shoulder buttons |
| Front and back, turn the figure | click the view, drag the figure | F, and Q and E | tap, two-finger turn | triggers |
| Undo, redo | Ctrl+Z, Ctrl+Y | same | buttons | in the menu |

Every key is a rebindable binding (Settings > Controls) with its default listed in a Loadouts
block of `data/keymaps.ron`, never fixed in code. Every control has a hint by key and is a
touch-sized widget (`src/gui/widgets/touch.rs`). Every region carries its words as its label, so
a screen reader can name it once the app has one (egui's AccessKit is not wired today: the root
`Cargo.toml` notes the version clash).

### 9.9 Simple and exact

The **Simple** view shows eight zones (head, torso, back, arms, hands, waist, legs, feet) and the two
hands, one card each with what is there; dropping an item on a zone places it by its row. Totals show
mass, warmth, one protection figure and what is missing. The **Exact** view shows everything in
9.5. They are views of the same loadout: nothing set in Exact is lost by looking in Simple.

### 9.10 Saved loadouts as files

(Since 2026-12-31 Avatar's Equipment keeps saved sets, one thing a slot, in config.json: [top-menu-and-game-pages.md](top-menu-and-game-pages.md)
section 13. The designer's files take their place.)

A loadout is a plan; the worn state is the thing itself. Files are RON (the house format for nested
data, comments allowed), in `<data folder>/loadouts/` (`humanity_core::storage::data_dir()`), with
presets in `data/loadouts/` (shipped, moddable, opened read-only with Save a copy). The app reloads
a file changed while it runs. A file names item ids and places, and states only what differs from
an item's own row:

```ron
// Night patrol: a lamp on the right shoulder strap, its battery in a pouch on the vest.
// Open in any text editor; the game reloads it. Unknown ids are kept and shown as missing.
(
    name: "Night patrol",
    plan: "humanoid",
    items: [
        (item: "long_sleeve_0", worn: ()),
        (item: "pants_0", worn: ()),
        (item: "boots_hiking_0", worn: ()),
        (item: "outer_tactical_vest_0", id: 1, worn: (layer: "load_bearing")),
        (item: "plate_esapi_m_0", on: (parent: 1, point: "front")),
        (item: "pouch_utility_0", id: 2, on: (parent: 1, point: "pals", at: 0)),
        (item: "battery_pack_0", id: 3, in: (parent: 2, compartment: "main")),
        (item: "shoulder_lamp_0", id: 4, on: (parent: 1, point: "strap_r_pals", at: 0)),
        (item: "cable_usb_c_0", on: (parent: 4, point: "power"), to: (parent: 3, point: "out")),
        (item: "flashlight_0", held: "hand_l"),
    ],
)
```

(`shoulder_lamp_0`, `cable_usb_c_0`, the vest's `strap_r_pals` point and the pouch's `main`
compartment are rung 3 to 5 additions; the other ids exist today. `worn: ()` takes the item's own
regions and default layer.)

**Share**: copy the file's text, send the file in chat, or a share code (the file compressed, as
the music favourites do). A file from someone else may name items this game lacks (a mod): they
show as missing, never dropped, and the rest still loads.

**Apply** (in the world): the loadout pulls what it names from the pack and, at home, from home
storage, places each piece, and lists what is missing, with "Add to the shopping list" (the
Market) and "Queue to craft" (Crafting). **Store** takes it off into home storage and remembers the
arrangement.

### 9.11 Words, theme, phone

Every word is a key under `loadouts.*` in `data/i18n/en.json` (regions `loadouts.region.<id>`,
layers `loadouts.layer.<id>`, reasons `loadouts.why.<reason>` with placeholders), every control has
a hint, and jargon is marked for the glossary (`[[PALS]]`, `[[clo]]`, `[[layer]]`). Colours are
theme tokens. No window or panel has a fixed width: the narrow layout is the phone layout, held by
the phone path check (`docs/design/phone-tester-path.md`) and a snapshot at phone width.

### 9.12 One judge

`humanity_systems::loadout::evaluate(loadout, registries, body, mode) -> LoadoutReport` is pure (no
GPU, no window), compiles in the relay too, and returns the totals, the per-region protection, the
fit of each piece and every warning as a key with its values. The designer draws its report; the
equip bridge and every in-world change (picking up, mounting, dropping) ask the same function
whether a move is allowed (the way `home_actions` judges home changes); a server that holds a
player's things asks it too. Words are made only in the GUI.

## 10. Dual modes

One new level under Settings > Gameplay, **Gear and loadouts** (Forgiving by default, Realistic),
a row of `data/gameplay/levels.json`; a server's level rules its world as every gameplay level does.
Worn weight stays under the existing **Carrying weight** setting.

| Rule | Forgiving | Realistic |
|---|---|---|
| What fits a compartment | volume and mass | volume, mass and size, with overhang |
| Layers | counts | counts, then bulk and room (rung 12) |
| Reach | one short time for anything not packed away | computed reach time |
| Power | a device runs while a source of its kind is connected; no drain | drains watt-hours; a source's most-at-once applies |
| Armor | whole-body sum per channel, capped at 0.85 (today) | per region, coverage, mechanisms |
| Strikes | each move's fixed damage from the strikes file | energy, the striking surface, the exosuit |
| Wounds | whole-body (today) | by region, with what the region does |
| Load (Carrying weight setting) | today's limit, a warning | Pandolf energy, body-mass shares, placement |

The designer's Simple and Exact views are a separate choice (a view, kept in config.json), so a
person can play Realistic and still design in the Simple view.

## 11. Performance and networking budgets

**Compute** (measured at each rung against these targets, as frame costs `cpu.loadout.*`):

| Work | When | Budget |
|---|---|---|
| `evaluate` on a full kit (300 stacks) | on a change only | 1 ms desktop, 5 ms phone |
| The report kept between changes | tagged with a version every change bumps; rebuilt every frame when the reuse switch is off (`HUMANITY_NO_REUSE`) | still inside 1 ms a frame with reuse off |
| Hit resolution | per hit | a region's stack is a handful of pieces: microseconds |
| Power drain, charge | the game clock, once a second | 0.05 ms |
| Reach times | when the quick bar or the designer asks | inside `evaluate` |
| The body map | when the look changes | the look build already runs then; projecting about 15,000 vertices is well under a millisecond |
| Worn models | when the look changes (`look_key` grows to include the worn list) | rigid pieces on bones are instanced; far bodies draw only the outer silhouette pieces |

**Memory**: a stack with a place is a few dozen bytes more than today; a heavy kit of 300 stacks is
tens of kilobytes.

**Network**, the hard budget:

- **Sent**: the visible list, the outermost visible piece on each region plus visible mounted
  things (a lamp on a shoulder, a rifle on the back) and a lit lamp's on flag, as cleaned ids
  capped at 48 entries, in `game_join` and when it changes (debounced to once every 2 seconds),
  about 1 to 2 KB a change and nothing per frame. It replaces `LookWear.outfit`.
- **Never sent**: pocket and pack contents, concealed pieces, charge, rounds, reach.
- **Authority**: whoever holds a person's things judges their loadout with `evaluate`. In a
  person's own world that is their game; in a server's world the server keeps their things (server
  worlds start every player fresh) and resolves hits against the pieces it knows they wear. Arena
  loadouts are Q3.
- **Cosmetic effects** (a lamp's cone, a cloak's movement) are drawn locally from the visible list
  and never sent.

## 12. Rungs

Each rung is a real piece of the final design, shippable and tested on its own.

| Rung | What it delivers | Proof | Save change |
|---|---|---|---|
| **0** (done) | The body's regions and layers as data; `equipment_slot.toml` true to the real file; this plan | A checker made to fail on 16 planted faults first, then 0 errors on the real files | none |
| 1 | `BodyPlan` loader; `ItemStack` gains `id` and `place`; `Outfit` and `equipment_slots.json` retire; equipment.csv `slot` becomes `regions` and `layer` (script plus review); the equip bridge places by regions, layer and counts; worn stacks keep wear and quality; worn mass counts toward the carry limit; the Avatar page's Equipment section shows zones and regions | Equip a jacket over a shirt, restart, both still worn in order; a potato refuses the head; an axe keeps its wear through equip and unequip; a worn 3 kg soft armor vest shows in the carried mass | yes (5.8) |
| 2 | The Workshop's Gear part, first cut: the body map, zones and regions, drag and Put on, compatibility with reasons, mass, warmth and whole-body protection totals, Simple and Exact, saved files and presets, Apply with the missing list | Snapshots at desktop and phone widths; an interaction test drags a helmet onto the head; a file edited in Notepad reloads | no (files) |
| 3 | Item sizes; compartments; the fit test; the starting pack as an item; nested places; the Avatar page's tree from the body down | A knife refuses an 18 cm pocket; a pouch in a pouch on a vest moves as one; an old save's pack contents land in the worn pack | yes |
| 4 | Mounts wired: attachments.csv read, `HardpointSlot` as parsed points, the fitted rule, positions along belts and webbing, armor of mounted pieces | Plates in a carrier raise its armor; removing an aventail lowers the bascinet to 0.37 | yes |
| 5 | Power and feed: cell and connector kinds, capacities, draws, cables, run times, rounds as ordered stacks, loaders, vessel contents; the shoulder lamp and night vision end to end | The lamp lights only when powered and dies on time; a magazine loaded 25 ball over 5 tracer fires in that order | yes |
| 6 | Reach times, the quick bar from what is reachable, concealment and the visible list on the network | A pistol under a coat draws slower than on the belt; a visitor sees the coat, not the holster | network shape |
| 7 | Hit locations, per-region armor, coverage, mechanisms; wounds by region | A plate stops a chest hit and not an arm hit; a broken forearm drops a two-handed grip | wounds gain a region |
| 8 | Strikes from the body: the strikes file, energy and calibration, striking surfaces, the shin spike, the striker's own injuries; bare hands' numbers out of code | A spiked kick leaves a bleeding wound and a bare one does not; the calibration file changes a punch without a rebuild | no |
| 9 | The body's load: Pandolf energy into energy and body heat, placement factors read from the papers, body-mass limits, packs and hip belts | 33 kg on a 70 kg body raises walking heat by the equation; boots weigh more than their mass in a pack | no |
| 10 | Exosuits: frame mass, power, load support, assist, bracing, the strike multiplier | A powered HULC-class frame carries 90 kg without slowing; unpowered it slows; its kick carries more energy | no |
| 11 | The 3D figure in the designer and the world wearing every worn and mounted piece (`mount_<point>` empties, skin hidden by derived covers) | Vantage screenshots of three presets | no |
| 12 | Bulk and room; sizing to the body (items made in sizes, the body's measurements from its shape sliders) | A cuirass refuses to go over a parka; a small breastplate refuses a large body | no |
| 13 | The website's designer (loadout files and share codes in a browser) and the real-life kit planner (Life, real possessions, real body) | Parity check; a real hiking kit's weight as a share of the person's weight | no |
| 14 | Other body plans: a dog's harness, a horse's saddle, a mech's hardpoints | A pack saddle carries what its compartments hold | no |

Order rationale: rung 1 gives every later rung its foundation (regions, places, one store) and
already fixes two felt problems (worn weight, lost wear); rung 2 puts the screen in the operator's
hands early, and every later rung adds its panel to it rather than waiting for all of them.

## 13. Questions for the operator

Only choices of taste or direction; each has a recommendation, and the plan proceeds on it unless
he says otherwise.

**Q1. Should the abstract 65 L pack go?** Today everyone carries a 65 L inventory that is not an
object. With compartments, a person carries what their clothes and packs hold, and nothing more.
*Recommendation: yes, in both modes.* A new character starts in clothes with pockets and a 65 L
pack, so the first day feels the same; Forgiving mode checks only litres and kilograms; Creative
ignores fit as it ignores cost.

**Q2. How far do exosuits go beyond today's machines?** Real suits carry loads and assist lifting;
none is built to run fast or kick. *Recommendation: both, labelled.* Present-day suits as rows with
their sources, and future suits clearly marked as speculative in their rows and on screen, every one
bound by the same physics (joint power, the wearer's bracing, battery energy), so a stronger kick is
always paid for in watts and frame.

**Q3. In PvP arenas, issued kits or what you own?** The operator wants PvP to balance and test gear.
*Recommendation: issued kits by default*: the arena's own loadout files, chosen in the designer, so
every fighter draws from the same list and a result says something about the gear; a server may
allow owned gear in an arena.

**Q4. May weapons be concealed in shared worlds?** A holster under a coat is hidden in life.
*Recommendation: yes, concealment works as in life* (and it keeps what a person carries private),
with a server rule, "Weapons always show", for servers that want every weapon visible.

**Q5. Flat map or 3D figure as the designer's main view?** Helldivers 2's armory puts the character
in the middle. *Recommendation: the flat front-and-back map first* (rung 2: it works on a phone and
in the app without the world, and it shows every region at once), with the 3D figure added at rung
11 as the default view in the world on a desktop; both always available.

### 13.1 His answers (2026-12-09)

All five recommendations accepted. His words, quoted exactly, and what they add:

- **Q1, the pack:** "Works for me. Eventually we'll have dimensions, weights, materials, and
  everything." Rung 3's item sizes are the start of that; materials per item are the items
  database's `materials` column.
- **Q2, exosuits:** "Essentially we're wanting to make the most efficient motors and other systems
  to make the suit work. Within the realm of reason as to be somewhat believable. We want to allow a
  variety like agility, strength, etc. focused exosuits. Size of the motors themselves. It's kind of
  like the human scale version of what we want to do for battlemech like robots for war. We want to
  explain through hardware why the thing is the way it is. Like a 20ton mech vs a 100ton mech.
  Desired engine size determines limb minimums." So rung 10 designs a suit from its hardware up: the
  motors (their size, mass, torque, speed and efficiency) set the limbs' minimum size and the suit's
  power draw, and a suit's focus (agility, strength, endurance and so on) is a choice of motors, not
  a stat. The same hardware-first rule is meant to scale up to war machines, where a heavier engine
  forces heavier limbs; one set of motor, battery and frame data should serve both.
- **Q3, arenas:** "Agreed. We'll want to create all the standard kits, like sniper, assault,
  defender, demolition, etc. Whatever makes sense." So the arena's issued kits are a set of loadout
  files covering the standard roles (sniper, assault, defender, demolition and whatever else makes
  sense), shipped in `data/loadouts/`. Since 2026-12-22 the Arena is a simulation (his words:
  [ship-life-support.md](ship-life-support.md) 13.7), so a kit or a copy of your own gear is never used up.
- **Q4, concealment:** "Agreed."
- **Q5, the view:** "Agreed. The designer view will end up being a touch screen display in-game
  eventually. But we also want it to work on phones." So the designer is drawn so the same screen
  can sit on an in-world touch display (the in-world monitors) as well as a phone.

## 14. Sources

Marked as in the items notes: **read** = the page was fetched and read on 2026-12-08; **search** =
from that day's search results, which quote the page, without opening it; **ref** = a standard
reference named for the reader, not re-read that day.

- Wikipedia, "Wallace rule of nines" (**read**; last edited 16 June 2025): adult head and neck 9
  percent, each arm 9, chest 9, abdomen 9 plus 1 for the genitals, back 18, each leg 18.
  https://en.wikipedia.org/wiki/Wallace_rule_of_nines
- Wikipedia, "Total body surface area" (**read**; last edited 31 October 2025): the palm is
  "roughly equivalent to 1% of the body surface area". https://en.wikipedia.org/wiki/Total_body_surface_area
- Lund and Browder chart, first published 1944 (**ref**: Wikipedia "Lund and Browder chart",
  read, last edited 31 August 2026, gives the date but no values in its text; the commonly cited
  adult values guided the split inside each group and were not re-read).
  https://en.wikipedia.org/wiki/Lund_and_Browder_chart
- Wikipedia, "List of battery sizes" (**read**): CR123A "1,500 (lithium)" mAh at "3 (lithium)" V;
  AA "2,700 (alkaline)" at 1.5 V; 18650 "500–4,050" mAh, "Nominal voltage is 3.6–3.7 V"; CR2032
  "225 (CR)". https://en.wikipedia.org/wiki/List_of_battery_sizes
- Wikipedia, "Luminous efficacy" (**read**; last edited 2 November 2026): LED screw-base lamps
  75 to 217 lm/W; a white LED's theoretical limit 260 to 300 lm/W. https://en.wikipedia.org/wiki/Luminous_efficacy
- Walilko, Viano and Bir, "Biomechanics of the head for Olympic boxer punches to the face", British
  Journal of Sports Medicine 2005 (**search**): punch force 3,427 (SD 811) N, hand speed 9.14
  (SD 2.06) m/s, effective mass 2.9 (SD 2.0) kg. https://pubmed.ncbi.nlm.nih.gov/16183766/
- Corcoran, Climstein, Whitting and Del Vecchio, "Impact Force and Velocities for Kicking Strikes
  in Combat Sports: A Literature Review", Sports 12(3):74, 6 March 2024 (**read**): the speeds and
  forces in 7.2, and the authors' note that the studies measured impact force in widely differing
  ways.
  https://pmc.ncbi.nlm.nih.gov/articles/PMC10974023/
- Wikipedia, "Pandolf equation" (**read**; last edited 2 November 2026): the equation, its symbols,
  and "The equation is known to underpredict the metabolic rate for higher loads and speeds".
  Original: Pandolf, Givoni and Goldman, Journal of Applied Physiology 43(4):577-581, 1977 (**ref**).
  https://en.wikipedia.org/wiki/Pandolf_equation
- Browning, Modica, Kram and Goswami, "The Effects of Adding Mass to the Legs on the Energetics and
  Biomechanics of Walking", Medicine and Science in Sports and Exercise 39(3):515-525, 2007
  (**search**, secondary quotation): 42.6 against 9.6 ml O2 per minute per kg for the feet and the
  waist; the cost of walking rises with the load's mass and the further down the leg it sits.
  https://doi.org/10.1249/mss.0b013e31802b3562
- A soldier load-carriage review (**search**; the result named it only that way, and the review it
  linked is Knapik, Reynolds and Harman, "Soldier load carriage: historical, physiological,
  biomechanical, and medical aspects", Military Medicine 2004, whose PubMed page refused the
  fetch): each kilogram on the foot 7 to 10 percent more energy, on the thigh 4 percent. Rung 9
  confirms the attribution before using it. https://pubmed.ncbi.nlm.nih.gov/14964502/
- US Army FM 21-18, Foot Marches, 1990 (**search**, several sources; the manual itself not opened):
  fighting load 48 lb, approach march load 72 lb, 30 and 45 percent of an average soldier of 160 lb
  (22 kg and 33 kg); one source notes it has not been updated since 1990 and ignores individual
  body weight.
- Wikipedia, "Human Universal Load Carrier" (**read**): "carry a load of up to 200 pounds", "a top
  speed of 10 miles per hour", developed by H. Kazerooni's team at Ekso Bionics, announced 26 February
  2009, a 2012 claim of power "to last eight hours on marches". https://en.wikipedia.org/wiki/Human_Universal_Load_Carrier
- Military & Aerospace Electronics on the HULC (**search**): the 200 lb is carried "in addition to
  HULC's own weight of 53 pounds". https://www.militaryaerospace.com/computers/article/16721775/exoskeleton-technology-reduces-soldier-fatigue-and-injury
- Sarcos Guardian XO (**search**: IEEE Spectrum, Breaking Defense, The Robot Report): 200 lb lifted
  feeling like about 10 lb, "up to 20x", a pair of 12 lb 500 Wh battery packs, 2 h at first and up
  to 8 h later, under 400 to 500 W. https://spectrum.ieee.org/sarcos-guardian-xo-powered-exoskeleton-2650279406
- The night-vision, vest and plate figures are the attachments note's, with its own sources:
  [attachments.md](../reference/research/2026-12-08-items/attachments.md).

What is ESTIMATE in this plan, so nobody mistakes it for a measurement: the split of surface share
inside each rule-of-nines group, the per-layer counts, the 0.75 packing share, the 100 lumens a watt
at the battery, the untrained punch at two thirds of trained speed, the kicks' effective masses and
the exosuit's added shin mass, the 0.95 region cap, and every reach second. Each lives in a data or
tuning file, so correcting it is an edit, not a rebuild.
