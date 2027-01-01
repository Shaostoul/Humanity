# The weapon workshop: guns, ammunition and mech parts made from numbers

<!-- planned files: data/combat/sizes.ron data/combat/bullets.ron data/combat/firing_orders.ron data/combat/gun_parts.ron data/combat/gun_sums.ron data/combat/bearers.ron data/combat/mech_sums.ron data/combat/designs/ data/combat/designs/first_rifle.ron crates/humanity-systems/src/combat/sizes.rs crates/humanity-systems/src/combat/bullets.rs crates/humanity-systems/src/combat/firing_orders.rs crates/humanity-systems/src/combat/gun_sums.rs crates/humanity-systems/src/combat/bearers.rs crates/humanity-systems/src/combat/mech_sums.rs -->

**A plan, written 2027-01-01. Nothing of it is built.** The operator, the same day:

> "The hardest part about designing mechs right now is we don't have any way of generating weapons procedurally and then
> parts for the mechs and what not. We don't have ammo types/sizes and what not figured out yet. Like, say I want to make a
> assault right that fires 45 caliber bullets, a 30 round mag that fires 2 fmj, 2 hollow point, 1 tracer bullets based on my
> preferred ammo loadouts for weapons/vehicles." And: "But, maybe I decide I need to go up to 20mm bullets instead of 10mm"

## 1. On one page

**You choose a few things; everything else follows.** You choose the size of the bullet, how the gun fires, the barrel, how
many rounds, and the order of the bullets. Weight, length, kick, speed, spread, heat and shape are worked out from that, at
once, and the gun on the bench changes as you move the slider.

**The operator's own rifle, and the same rifle at 20 mm,** by the sums of section 6:

| | .45, 30 rounds | 20 mm, 30 rounds |
|---|---|---|
| One round weighs | 21 g | 272 g, thirteen times as much |
| The gun, loaded | 5.2 kg | 58 kg |
| Length | 87 cm | 1.81 m |
| The magazine | 24 cm long, 0.9 kg | 54 cm long, 11 kg: too much. Three rounds fit a magazine a person can handle |
| Leaves the barrel at | 303 m/s, slower than sound | 986 m/s |
| Falls in 50 m | 13 cm | 1.3 cm |
| Fires | 750 a minute | 390 a minute |
| One shot kicks with | 3 J: a nudge | 199 J: 2.5 times what a standing person can take |
| Who can fire it | anybody, standing, on full automatic | nobody standing |

**Every size finds its scale by itself,** because everybody who holds a gun has a limit: a person standing takes a rifle up to about
10 mm, a person lying down 16 mm, power armour 24 mm, a 2 t mech 36 mm, an 8 t mech 52 mm and a 100 t mech 122 mm (section 7). At 20 mm
the bench says so plainly and offers what works, worked out the same way:

- **lying down on a bipod, with a muzzle brake:** one shot at a time;
- **power armour, with a muzzle brake:** full automatic, fed by a belt from its back;
- **a mech's arm,** from the 2 t scout up: full automatic, no brake needed.

**The order of the bullets** is a pattern with a name: "2 full metal jacket, 2 hollow point, 1 tracer". It goes round and
round, so 30 rounds hold it six times: 12, 12 and 6. The game fires them in that order, and the same pattern works in any
magazine, belt or vehicle of any size.

**Mechs are made the same way.** You choose the weight, from 2 t to 100 t. What it can carry, which gun it can bear, how big
its feet must be and how much power it needs to walk all follow. A 120 mm gun asks for a machine of 66 t or more; the
tanks that carry such a gun weigh about that.

**First one, working from bench to range:** the .45 rifle above. Then the slider to 20 mm. Then the rest.

## 2. What there is today (checked against the code, 2027-01-01)

- `data/items.csv` has eight real cartridges, two plain kinds of ammunition, the paper cartridge, and nine magazines and loaders.
  They are things to own. No gun uses them.
- `data/combat/shots.ron` has 18 guns with sourced numbers, read by `combat/shots.rs`. They stay: they are the rack at the
  range. A gun from the bench stands beside them.
- `combat/shot.rs` says what a shot meets first. `combat/range.rs` runs a round at the range without a screen.
- `data/mount_kinds.csv` and `data/attachments.csv` say what fits on what. The game itself doesn't use them yet: only a test of
  `worn_layers.rs` reads them, to hold the plates of a vest to their mounts. The bench is their first use in play.
- Five mechs of 2 to 8 t are rows in `data/items.csv`, with a weight and no parts.
- **Nobody can fire a gun from the hand yet, and the range is not drawn in Town 5.** So "from bench to range" includes both
  (section 12, W3 and W4).

## 3. The files

Everything is a text file a person can edit in Notepad, read by the server and the game alike and read again when it is
saved. A design holds **only the choices, never the results**: the server works the results out for itself, so a changed
file can't make a gun lighter or stronger than the rules allow, and a better rule improves every gun already made.

```ron
// data/combat/sizes.ron: one row for each size. Real ones carry a source for each number, as shots.ron does.
(id: "45_pistol", name: ".45", strength: "pistol", bullet_mm: 11.5, bullet_g: 15.0, round_g: 21.0,
 round_long_mm: 32.4, round_across_mm: 12.2, speed_ms: 255.0, from_barrel_mm: 127.0)

// data/combat/bullets.ron: one row for each kind of bullet, for any size.
(id: "tracer", name: "combat.bullet_tracer", weight: 1.0, speed: 1.0, soft_share: 1.0, lights_from_m: 15.0, lights_to_m: 900.0)

// data/combat/firing_orders.ron: patterns. People's own are saved the same way in their own folder.
(id: "two_two_one", name: "2, 2 and a light", goes: [("fmj", 2), ("hollow_point", 2), ("tracer", 1)])

// data/combat/designs/first_rifle.ron: a gun. Choices only.
(name: "First rifle", size: "45_pistol", fires: [Single, Burst(3), Full], barrel_mm: 400, feed: Magazine(30),
 order: "two_two_one", stock: "folding", sights: "red_dot_sight_0", brake: false, heavy_barrel: false, look: (seed: 7))
```

`gun_parts.ron` lists what may be chosen and what each part does to the sums. `gun_sums.ron` holds the constants of section
6, `bearers.ron` who can bear a gun (section 7), `mech_sums.ron` the constants of section 9. A person's own designs live in
`designs/` in their own data folder, and a design is text, so it can be sent in chat as a saved loadout can
([loadouts.md](loadouts.md) 9.10).

## 4. Sizes, and sizes nobody has made

**A size has a strength,** which decides how fast and how heavy its bullet is for its width. There are five: pistol (to
13 mm), short rifle (to 10 mm), rifle (to 15 mm), cannon (12 to 60 mm) and great gun (60 to 155 mm). Strength is a word, not
a pressure: no figure for pressure appears anywhere in the game (section 10).

**Real sizes** (metric, sources in section 14; "rule" means not found yet, so the rule below fills it until piece A1 finds it):

| Size | Strength | Bullet, mm | Bullet, g | Whole round, g | Long, mm | Speed, m/s | From a barrel of, mm |
|---|---|---|---|---|---|---|---|
| .22 | pistol | 5.7 | 2.6 | 3.4 | 25.4 | 370 | 470 |
| 9 mm | pistol | 9.01 | 7.45 | 12 | 29.7 | 360 | 118 |
| 10 mm | pistol | 10.17 | 12 | rule | 32.0 | 400 | 117 |
| .45 | pistol | 11.5 | 15 | 21 | 32.4 | 255 | 127 (judgement) |
| 7.62 mm short | short rifle | 7.9 | 7.9 | 16.3 | 56.0 | 730 | 520 |
| 5.56 mm | rifle | 5.7 | 4 | 12.3 | 57.4 | 948 | 508 |
| 7.62 mm | rifle | 7.82 | 10 | 25 | 71.1 | 853 | 559 |
| .50 | rifle | 12.98 | 42 | rule | 138.4 | 928 | 1,143 |
| 14.5 mm | rifle | 14.88 | 59.7 | rule | 155.8 | 1,000 | 1,350 |
| 20 mm | cannon | 20 | 102 | 272 at most | 168 at most | 1,050 | 1,520 |
| 30 mm | cannon | 30 | 378 | 690 | 290 | 1,013 | rule |
| 40 mm | cannon | 40 | 900 | rule | rule | 850 to 880 | 2,250 |
| 120 mm | great gun | 120 | 9,000 | 20,900 | 984 | 1,575 | 5,280 |

**A size of your own.** Type any width, 37 mm say, and its strength fills in the rest. A bullet of the same shape and twice
the width weighs eight times as much, so its weight goes with the cube of its width:

| Strength | Bullet's weight, g | Whole round weighs | Round is long | Round is across | Speed, m/s |
|---|---|---|---|---|---|
| pistol | 0.0105 x mm³ | 1.5 bullets | 3.0 widths | 1.06 widths | 345 at 9 mm, slower when wider: x (9 / mm)^0.6 |
| short rifle | 0.0175 x mm³ | 2.1 | 7.2 | 1.45 | 720 |
| rifle | 0.0195 x mm³ | 2.6 | 9.5 | 1.55 | 880 |
| cannon | 0.0130 x mm³ | 2.4 | 8.8 | 1.5 | 1,040 |
| great gun | 0.0070 x mm³ | 2.0 | 8.2 | 1.3 | 1,500 |

Held against the real rows, these give a bullet's weight within 10% (the 120 mm within 34%), the round's length within 11%,
the round's weight within 24% and the speed within 20%. The .22 stands apart, a small old round of its own shape: up to a third off.

**From one strength to the next.** The slider runs from 5 to 155 mm in one sweep. Where a strength ends it goes over to the
next one and says so: "Above 13 mm a pistol round becomes a rifle round."

## 5. Bullets, and the order they fly in

**Kinds,** for any size. Each row says what it changes; nothing else in the game needs to know its name.

| Kind | To something soft | To something hard | On the way | Goes on behind? |
|---|---|---|---|---|
| Full metal jacket | gives a third of its energy (pistol), two fifths (rifle) | as its size | plain | yes, with the rest |
| Hollow point | opens to almost twice its width and gives about two thirds (pistol) | spreads and stops | plain | seldom |
| Tracer | as full metal jacket | as full metal jacket | burns, seen from about 15 to 900 m; grows lighter, so it falls a little differently | yes |
| Armour-piercing | gives a quarter | goes through most | plain | yes |
| Soft training round | a tap, never a wound | bounces off | light and slow | no |
| Shells that burst (20 mm up) | later, with the blasts | later | light trail | no |

Where a third and two thirds come from: a plain .45 bullet goes about 76 cm into test gelatin and a hollow point about 37 cm,
and a body is taken as 25 cm deep (judgement), so they leave 25 / 76 and 25 / 37 of their energy in it. A rifle bullet's two fifths is chosen to fit the table
below. Armour-piercing is judgement. How many millimetres of steel each goes through was not found in a source worth quoting: piece A2 finds it, and
until then the bench says "not known yet".

**Energy becomes harm** by one rule: points = 3 x √(joules given). It lands near the numbers the game already uses:

| | The rule | `data/equipment.csv` today |
|---|---|---|
| Small-bore rifle, .22 | 23 | 22 |
| Pistol, 9 mm | 38 | 38 |
| The four full-power rifles, taken as 7.62 mm | 112 | 80, 85, 100 and 110 |

Today's four rifles fire rounds of about the same strength and still differ by more than a third. The rule gives them one value, and A2 sets the rows by it. The .45 rifle does 45 a hit with a full metal jacket and 65 with a hollow point.

**The order.** A pattern is a list of kinds and counts. Shot number n from a fresh magazine is entry n of the pattern, which
starts again at its end. So the game and the server need only the pattern and the number of the shot, and agree without
sending a word about each bullet. Three rules:

- A magazine that doesn't hold a whole number of patterns stops in the middle: 20 rounds of the five above are four times
  round, 17 are three times and the first two again.
- A half-used magazine keeps its place when it is taken out and put back.
- A belt goes round the same way. A gun on a vehicle takes the same patterns.

The patterns shipped: all one kind (one for each kind), 2-2-1, four and a tracer (the usual belt: every fifth round is a
tracer), and "tracers at the end", where the last three light up so you know the magazine is nearly empty. That last one
counts from the bottom: `last: [("tracer", 3)]`.

## 6. The sums of a gun

**These sums are fitted to what whole real guns weigh, measure and do. They are not worked out from how strong a part must
be, so they can't be used to build one.** Energy E is ½ x bullet's weight x speed², in kJ.

| What | The sum |
|---|---|
| Speed | the size's speed x (barrel / the size's own barrel)^0.15 |
| Kind of body | for one hand, for the shoulder, or for a mount. A gun for one hand weighs 0.35 of the sum below and is as long as its barrel and 3 rounds (judgement: a .45 pistol comes to 0.9 kg and 22 cm) |
| Gun's weight, kg | the smaller of 2.2 + 0.62 x E^1.12 and 2 + 3.45 x E^0.752; of that 70% stays and 30% goes with the barrel's length. Long-fire barrel and body x 2.3; no stock x 0.9 |
| Length, mm | barrel + 2.5 x round's length + 390 with a stock, 110 without. A great gun is its barrel |
| Magazine, kg | 1.4 x its rounds |
| Magazine, mm long | 40 + rounds x 0.56 x round across |
| Rounds that fit | until the magazine is 26 cm long or weighs 1.5 kg, whichever comes first. Above that: a belt |
| Rounds a minute | 750, and above a 71 mm round 750 x (71 / round's length)^0.75. A great gun 10, because each round of 20 kg is loaded by itself (judgement) |
| Push of one shot, N s | bullet's weight x speed x 1.2 (pistol), 1.3 (short rifle) or 1.5; with a muzzle brake x 0.65 |
| Kick, J | push² / (2 x gun's weight) |
| Push of long fire, N | push x rounds a second |
| Spread, half angle, degrees | 0.05 (pistol), 0.035 (short rifle), 0.025 (rifle), 0.02 (cannon) x √(the size's own barrel / barrel); held in the hands without a stock x 3; dot sight x 0.9, scope x 0.5; heavy barrel x 0.7 |
| Heat | 40% of E goes into the barrel, 30% of the gun's weight; after a rise of 300 degrees it must rest (estimate) |
| Drop | what gravity does in the time of flight. In a turning ring the path curves too: [combat-on-two-rings.md](combat-on-two-rings.md) |

**Held against real guns** (the sum, the real one, how far off):

| Real gun | Weight, kg | Length, mm | Rounds a minute | Speed, m/s |
|---|---|---|---|---|
| .45 submachine gun, 1928 | 3.4 / 4.9, -31% | 738 / 860, -14% | 750 / 660, +14% | 285 / 285 |
| .45 submachine gun, 2000s | 3.0 / 2.5, +18% | 671 / 690, -3% | 750 / 650, +15% | 273 / 260, +5% |
| 5.56 mm service rifle | 3.4 / 3.4 | 1,042 / 1,003, +4% | 750 / 800, -6% | 948 / 948 |
| 7.62 mm short rifle, 1959 | 3.3 / 3.3 | 945 / 880, +7% | 750 / 600, +25% | 706 / 715, -1% |
| 7.62 mm battle rifle | 4.8 / 4.2, +15% | 1,127 / 1,126 | 749 / 725, +3% | 853 / 853 |
| .50 rifle | 14.2 / 14, +2% | 1,476 / 1,400, +5% | not printed | 869 / 853, +2% |
| 14.5 mm rifle | 28.2 / 34, -17% | 2,000 / 2,015, -1% | not printed | 985 / 1,000, -2% |
| 7.62 mm belt gun | 11.8 / 12.5, -6% | 1,198 / 1,260, -5% | 749 / 650, +15% | 868 / 853, +2% |
| .50 belt gun | 37.4 / 38, -2% | 1,599 / 1,654, -3% | 455 / 525, -13% | 928 / 930 |
| 30 mm cannon | 169 / 160, +6% | 3,245 / 3,405, -5% | 261 / 200, +31% | 1,020 / 1,080, -6% |
| 120 mm tank gun and its mount | 3,437 / 3,780, -9% | 5,280 / 5,300 | not printed | 1,575 / 1,600, -2% |

The constants were fitted to these same guns, so the table shows a good fit, not a forecast. Kick comes within 30% of the six
printed examples tried (9 mm pistol 8.1 against 7.7 J, .45 pistol 9.6 against 9.8, battle rifle 19.5 against 20, service rifle
4.8 against 6.4). Spread lands on `shots.ron`: 0.15 for the pistol in the hand, 0.009 against 0.0083 for the long-range rifle.

Guns with several turning barrels, shotguns and beams are not in these sums. Each is a row and a sum of its own later; the
turning barrels come with the armory's star, the minigun.

## 7. Who can bear it

The operator, 2027-01-01: "And we could easily gate sizes to certain scales. Like a human can only handle so much recoil."

**No size is forbidden. Each bearer has limits,** one row each in `bearers.ron`, and the sizes sort themselves:

| Who | One shot kicks with, at most | Long fire presses with, at most | Holds up | Turns in a door, up to | So the largest size is about (one shot / full automatic) |
|---|---|---|---|---|---|
| One hand | 13 J | 25 N | 2 kg | 1.1 m | 11 mm pistol, one shot at a time |
| A person standing | 81 J | 100 N | 9 kg | 1.1 m | 10 mm rifle / 6.7 mm |
| A person lying, on a bipod | 130 J | 300 N | 60 kg | 1.1 m | 16 mm / 10.6 mm |
| Power armour, 450 kg with its wearer | 450 J | 675 N | 120 kg | 1.5 m | 24 mm / 17 mm; with a brake 28 / 20 |
| Small mech, the 2 t scout | 2,000 J | 3,000 N | 400 kg | 4 m | 36 mm / 33 mm |
| A mount on a vehicle, a 5 t truck | 5,000 J | 7,500 N | 1 t | 5 m | 46 mm |
| Big mech, 8 t | 8,000 J | 12,000 N | 1.6 t | 6 m | 52 mm |
| The biggest mech, 100 t | 100,000 J | 150,000 N | 20 t | 9 m | 122 mm; with a brake 154 |
| A mount on a wall | 200,000 J | 300,000 N | 20 t | | 147 mm |

(The last column is worked out from section 6 with typed sizes, no brake unless it says so, and the usual barrel.)

**One rule for everything that stands on more than its wearer's legs:** 1 J, 1.5 N and a fifth of a kilogram for each kilogram it
weighs (the suit holds up 120 kg, the wall 20 t). So a mech of any weight, or a vehicle a person builds, gets its limits without a row. The same rule would give a person of
85 kg 85 J, where the Army's own table stops at 81.

**What the limits for a person stand on:**

| Kick | What it is |
|---|---|
| 8 to 10 J | 9 mm and .45 pistols |
| 6 to 20 J | service rifles; a 7.62 mm battle rifle is the 20 |
| below about 20 J | the US Army sets no limit on rounds a day |
| 30 J | a 12 gauge shotgun |
| 41 to 61 J, then 61 to 81 J | the Army allows 100 rounds a day, then 25 |
| above 81 J | the Army allows none from the shoulder |
| 127 J | a .50 rifle, fired lying down from its bipod |
| 156 to 220 J | the heaviest hunting rifles there are (.460 to .700). People do fire them standing, a shot or two |
| more than 270 J | a .950 rifle of 50 kg: only from a bench or a heavy bipod |

The limits for long fire, for weight and for doors are judgements, checked where life has an answer. The 7.62 mm battle rifle comes out as single
shots only when standing: its long fire presses with 160 N. The 5.56 mm rifle (71 N) and the short rifle (91 N) can be held. The 7.62 mm belt gun is fired lying down. So is the .50
rifle. The .50 belt gun on a bipod fires one shot at a time and wants a mount. A 20 mm rifle with a brake, like the real ones, is fired lying down by one
person, and carried in two loads by two.

**Skill and strength move a person's limits a little:** up to a fifth, together, for marksmanship and for the strength of the body. 81 J
becomes 97 at most, and power armour starts at 450. A test holds that gap.

**What the bench shows** is a row of figures, from one hand to the wall. Those who can use the gun light up, with "full automatic" or "one at a
time" under them; under the others stands why not: "1.5x too hard", "6.4x too heavy". Never by colour alone. Press a figure and a sentence says
it in full: "Kicks 2.5 times as hard as a standing person can take, and weighs 6.4 times what they can hold up." Under it stand the ways
that help, each a button that makes the change: a muzzle brake, a heavier gun, a bipod to lie behind, power armour, a mech.

**What the game does:**

- **Simple:** a gun is only offered to those who can bear it.
- **Full realism:** anybody may try. Above the limit you are thrown back, at the speed the push gives your weight (1.1 m/s for the 20 mm), two metres at most. Walls stop you, it
  never carries you over an edge, and it takes no health. You drop nothing. The shot goes wide.
- **Near the limit,** in full realism, the shoulder tires: after the Army's number of rounds the spread grows until you have rested.
- **Too long for a door** is no ban either. You carry the gun upright and can't aim it in the doorway; the bench says so.
- The server works out who bears what, as it does everything else about a shot.

## 8. Its shape

The shape grows from the same numbers, by our own rules. **No maker's name, mark or look,** and no copy of a real gun's outline.

- **Far (beyond 40 m):** one outline of four or five solids: barrel, body, feed, stock. At most 300 triangles.
- **In the hand of somebody near:** steps in the barrel, the body's two halves, grip, rail, trigger guard, the brake's openings. About 4,000.
- **On the bench and in your own hands:** edges, screws, vents, seams, wear where hands go, the name you gave it. At most 20,000.

Each part takes its size from the sums: a barrel with more energy behind it is thicker in the picture, by a rule of looks that
says nothing about strength. The magazine's window shows the real rounds in the real order, with the tracers' tips in
colour. A seed and two or three choices (edges soft or sharp, colour, material) make two people's .45 rifles look different. Parts
that move (bolt, trigger, magazine, selector) are separate solids from the first day, so they can be animated.

Only the choices travel. Every computer builds the shape once from them, off the main thread, and keeps it while the gun is in view (under
the switch that turns off all reuse).

## 9. Mech parts

The same pattern: choose the weight and the parts, the rest follows. All constants here are judgement until piece A7 finds sources.

| What | The sum | 2 t scout | 8 t heavy | 100 t |
|---|---|---|---|---|
| Room for guns, armour and load | 35% of the weight | 0.7 t | 2.8 t | 35 t |
| One shot it can bear | 1 J of kick a kilogram (section 7) | 2,000 J: a 30 mm gun | 8,000 J: a 50 mm | 100,000 J: a 120 mm |
| Height | 3.4 x tons^⅓, no higher than the way is clear | 4.3 m | 6.8 m | 9.0 m |
| Each foot | 1.5 x its weight over what the floor bears (500 kPa taken) | 0.06 m² | 0.24 m² | 2.9 m², 1.7 m square |
| Power to walk at 3 m/s | 0.5 x weight x speed | 30 kW | 120 kW | 1.5 MW |

- **Budgets:** weight, power and heat. A part takes some of each. What is over budget is said in words, with the part that costs the most.
- **Parts:** frame, legs (two, four or six), torso, arms, cab, power, cooling, armour, and places for weapons.
- **Places for weapons** have a size (small to 250 kg, middle to 1 t, large to 4 t), a power share and a field of fire. A gun from
  section 6 goes into a place when its weight fits and the mech bears its kick. So the same gun can hang on power armour or on a mech.
- **Height.** A mech that grew evenly would be 16 m tall at 100 t. The ship's plan gives a walking mech 9.5 m of clear height
  ([home-grid.md](home-grid.md) 12.9), so from about 18 t on it grows wider and heavier, not taller. The ways for up to 150 t are the Ships
  session's work; the height, the width and what the floor bears come from there (section 13).

## 10. Rules every piece keeps

- **Numbers teach what a thing does, never how to make one.** No text, file or screen of ours has a drawing with measures, a
  print file, a pressure, a wall's thickness, a powder, a charge, or a step of making a gun or a round. The sums hold no such
  number, and a test reads the files for those words. The bench's shapes can't be exported.
- **Guns fire where they fire today:** `data/combat/places.ron` decides. On the quiet side the bench is open and the gun stays put away.
- **Nobody is hurt** on the front ring, and nobody can take a gun another person made.
- **Ammunition in use is unlimited, magazines are real:** you change the magazine, you never run out of them.
- **No price.** A design says what it is made of in kilograms. Money is nowhere.
- **The law, said where it is met.** Bullets that open are forbidden in war between states by a declaration signed at The Hague in 1899. The hollow
  point's card says so in one sentence, after a dated finding has been written from the treaty's own text.
- **Two modes.** Simple: three choices (what for, how it fires, how many rounds) and a good gun, offered only to those who can bear it. Full: every number, and you may try what throws you back. And as everywhere,
  the whole of it works from the keyboard alone, with the sound off, and in every language.

## 11. The bench

**No new page.** The Workshop page already has benches on the left. "Weapon bench" is one more, and when it is chosen the other
two columns show the gun. In the world the same bench stands in a home's workshop and in the armory in Town 5, and opens the same view.

- **Left, choose:** size (a slider with the real sizes marked, and a box to type one), how it fires, barrel, feed and number of
  rounds, the order of the bullets as coloured rounds you click or drag, stock, sights, brake.
- **Middle, see it:** the gun, turning; under it the row of figures, lit where they can use it (section 7); and the gun beside the chosen
  one at the same scale. So 20 mm explains itself.
- **Right, what follows:** weight, length, kick, speed, drop, spread, heat, harm by kind, each with a line that says what it means.
  Beside each number stands the one of the gun you compare with. Above them: the sentence on who can fire it, and the ways that help.
- **Under it:** Try it at the range (one press), Save, Send, Make it.

A mech uses the same three columns later. The website shows the bench as an example, as it does the Workshop.

## 12. The pieces

**One working before many:** the .45 rifle from bench to range needs A1 to A5 with the few rows it uses, and W1 to W4. Each piece is one
pull request, in the manner of [combat-on-two-rings.md](combat-on-two-rings.md) section 4. **A** pieces run without a screen and are cut for Grok. **W**
pieces need eyes and are for Claude, Aliens and combat.

| Piece | What it does | Done when |
|---|---|---|
| **A1 Sizes** | `sizes.ron`, and the rule that fills in a typed size (section 4) | Every number has a source or the word JUDGEMENT. Tests: each real row against the rule, within the limits of section 4; 37 mm typed; a width outside 5 to 155 refused in words |
| **A2 Kinds of bullet** | `bullets.ron`, and energy to harm (section 5). Steel gone through, from a source. The finding on The Hague 1899 | Tests: the harm table of section 5; hollow point above full metal jacket, in every size; a soft training round never harms |
| **A3 The order in the magazine** | `firing_orders.ron`: which kind is shot n (section 5) | Tests: 30 rounds of 2-2-1 are 12, 12 and 6, in order; 20 and 17 rounds; a half-used magazine put back; a belt; tracers at the end |
| **A4 The sums of a gun** | `gun_parts.ron`, `gun_sums.ron`, and a design read and worked out (sections 3 and 6) | Tests: the table of section 6, each within 35%; the first rifle's numbers of section 1; a design that asks for what isn't allowed is refused in words |
| **A5 Who can bear it** | `bearers.ron`: limits by row and by weight, skill and strength, why not, and what helps (section 7) | Tests: the table of section 7, each largest size within 1 mm; its examples from life; at 20 mm the three ways of section 1; skill and strength at their most stay below power armour; refused in simple, thrown back without harm in full realism |
| **A6 A shot of your gun** | The server fires a design: its spread, rate, magazine, order and harm, through `combat::shot` and `range.rs`. What goes through a body goes on with the rest | Tests: a whole round at the range with the first rifle; the same seed gives the same round on both sides |
| **A7 The sums of a mech** | `mech_sums.ron` (section 9), with sources | Tests: the five mechs of `data/items.csv`; 100 t stays under the clear height; a part over budget is named |
| **W1 The shape of a gun** | Section 8, near and far | Pictures of the .45 and the 20 mm in the game, and each budget met |
| **W2 The bench** | Section 11 in the Workshop page, English, Chinese and Spanish | The operator can make the rifle and the slider moves everything |
| **W3 Firing from the hand** | Hold it, aim, fire, change the magazine; kick, light, casings, sound | The first rifle fires 2-2-1, and the tracers are seen |
| **W4 The range in Town 5** | One lane of `range.ron` drawn, "Try it at the range" leads there | From bench to target and back without a loading screen |
| **W5 Mech parts** | Shapes, the same bench | One mech with one gun, before the rest |

Order: A1, A3, A4, A5, A2, A6, then A7. W1 and W2 can start as soon as the shapes of the files in section 3 are agreed. Until A4 is in, W2
works with the sums as written here.

**Budgets.** Working out a gun: under 0.05 ms. Building a shape: under 20 ms, off the main thread, once. A design sent to somebody who comes into
view: about 300 bytes, once. Firing: "started" and "stopped" with a seed; no message for each bullet. Casings and light are each
computer's own work.

## 13. Open

- **For the operator, with a suggestion each:** trying a gun at the range costs nothing; to keep it, it is made at a bench from
  materials (suggested). A mech's pilot sits inside, so its guns are aimed by the mech and not by the hand (suggested).
- **For the Ships session:** the clear height and width of the ways for a mech of up to 100 t, and how many kPa the floor bears
  under one foot. This plan takes 9.5 m and 500 kPa.
- **To find:** how wide the whole rounds are, the whole weight of four of them, steel gone through, the heat's 40%, the weight of the tanks that
  carry a 120 mm gun (said here from general knowledge), and real machines for section 9.

## 14. Sources

Read 2027-01-01 on Wikipedia, in the boxes of figures on each page: [.22](https://en.wikipedia.org/wiki/.22_long_rifle),
[9 mm](https://en.wikipedia.org/wiki/9%C3%9719mm_Parabellum), [.45](https://en.wikipedia.org/wiki/.45_ACP), [10 mm](https://en.wikipedia.org/wiki/10mm_Auto),
[5.56 mm](https://en.wikipedia.org/wiki/5.56%C3%9745mm_NATO), [7.62 mm short](https://en.wikipedia.org/wiki/7.62%C3%9739mm),
[7.62 mm](https://en.wikipedia.org/wiki/7.62%C3%9751mm_NATO), [.50](https://en.wikipedia.org/wiki/.50_BMG),
[14.5 mm](https://en.wikipedia.org/wiki/14.5%C3%97114mm), [20 mm](https://en.wikipedia.org/wiki/M61_Vulcan),
[30 mm](https://en.wikipedia.org/wiki/GAU-8_Avenger), [40 mm](https://en.wikipedia.org/wiki/Bofors_40_mm_L/60_gun),
[120 mm](https://en.wikipedia.org/wiki/M829). The speed of the .22 is printed without a unit; 370 m/s follows from its printed energy.

Whole guns: [.45, 1928](https://en.wikipedia.org/wiki/Thompson_submachine_gun), [.45, 2000s](https://en.wikipedia.org/wiki/Heckler_%26_Koch_UMP),
[service rifle](https://en.wikipedia.org/wiki/M16_rifle), [short rifle](https://en.wikipedia.org/wiki/AKM), [battle rifle](https://en.wikipedia.org/wiki/M14_rifle),
[7.62 mm belt gun](https://en.wikipedia.org/wiki/M240_machine_gun), [.50 belt gun](https://en.wikipedia.org/wiki/M2_Browning),
[.50 rifle](https://en.wikipedia.org/wiki/Barrett_M82), [14.5 mm rifle](https://en.wikipedia.org/wiki/Denel_NTW-20),
[30 mm cannon](https://en.wikipedia.org/wiki/Bushmaster_II), [120 mm tank gun](https://en.wikipedia.org/wiki/Rheinmetall_Rh-120). Kick and its
formula: [Free recoil](https://en.wikipedia.org/wiki/Free_recoil). The heaviest rifles: [.700](https://en.wikipedia.org/wiki/.700_Nitro_Express),
[.950](https://en.wikipedia.org/wiki/.950_JDJ). Tracers, belts and opening bullets:
[Tracer ammunition](https://en.wikipedia.org/wiki/Tracer_ammunition), [Expanding bullet](https://en.wikipedia.org/wiki/Expanding_bullet).
Whole rounds' weights from .22 to 7.62 mm: `data/items.csv`.

Seen only in a search's summary, not read on the page: the 20 mm round's length and weight (General Dynamics' data sheet, "maximum"); the plain
.45 bullet's 30 inches in gelatin ([Gun Digest](https://gundigest.com/gear-ammo/ammunition/making-the-case-for-45-acp-hardball/amp)) and the hollow point's 14 to 15
inches and 0.85 inch ([Lucky Gunner](https://www.luckygunner.com/labs/self-defense-ammo-ballistic-test)), which are estimates and separate tests in
different gelatin; tracers to about 900 m ([aircav.com](https://www.aircav.com/huey/ammo762.html)); the Army's 81 J and its
rounds a day ([Health Hazard Assessment](https://ph.health.mil/topics/workplacehealth/hha/Pages/Shock.aspx); that page and two Army papers would not open for us). Piece A1 or A2 reads each one before it goes into a file.
