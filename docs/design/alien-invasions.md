# Alien invasions: endless attackers from data, and an attack from first warning to clean-up

<!-- planned files: data/species/families/ data/species/parts/ data/species/parts/fears.ron data/species/named/ data/species/names_never.txt data/species/sizes.ron data/attacks/ways_in.ron data/attacks/schedule.ron data/attacks/jobs.ron data/colonies/attacks.ron -->

**Status: direction decided 2026-12-22.** The operator took all seven recommendations of section 11
the same day ("Yes, all seven"). Section 10 says which rungs are built. What works today is in [creatures-and-combat.md](creatures-and-combat.md); section 10 starts from it. (J)
marks a judgement: a number or a choice nobody has measured or decided yet.

**Related:** [forward-operating-base.md](forward-operating-base.md) (the base that is attacked
most), [game-setting-and-intro.md](game-setting-and-intro.md) 3.5 and 10.5 (the story),
[mothership-master-plan.md](mothership-master-plan.md) (the ship), [ship-geometry.md](ship-geometry.md)
section 6 (damage), [detection-sensing.md](detection-sensing.md) (the senses),
[crowd-navigation.md](crowd-navigation.md) (how bodies find their way),
[loadouts.md](loadouts.md) section 7 (strikes and hit places),
[server-rules.md](server-rules.md), [offline-progression.md](offline-progression.md),
[turret-defense-minigame.md](../game/turret-defense-minigame.md).

## 0. His words (quoted exactly)

> "An alien invasion is an event that'll happen. Including of infinite different alien species. From techy to animalistic to demons to whatever else we can dream up." (2026-12-22)

> "strictly PvE content that is humans vs nonhumans to symbolize a united humanity" (2026-11-14)

> "I like the idea of point defense turrets, flying around is fighter craft, and invasions of aliens, robots, demons, whatever. We could have human raiders as practice runs similar to fire drills or RimPac or whatever." (2026-11-14)

> "Aliens will regularly attack the FOB so, it'll be a constant fight." (2026-12-20)

Invasions are not a new idea of his. The project's design of 2019 to 2023 already lists "Fleet
Events: Server-wide scenarios (alien invasions affecting facilities)"
([project-universe-design.md](../history/project-universe-design.md)). The same old writing greets
aliens as friends and has an alliance with some of them, so this plan never makes "alien" mean
"enemy".

## 1. In short

- **A species is twelve choices from lists in text files**: where it comes from, body, skin, how
  it moves, what it breathes, what it senses, how it gets in, its weapon, how it decides, what it
  wants, what scares it, what it leaves behind. A number (the seed) makes the choices, and each
  choice rules out what would not fit it. Size sets its strength, and its speed by a law measured
  on real animals.
- **There is no end to them, and we can say how many you would notice.** A test list of 117 parts
  in five families makes 71.7 million different part lists. A person tells them apart by fewer
  things, and 100,000 seeds gave about 7,800 that differ at a glance. More variety comes from
  adding parts, which anyone can do in Notepad.
- **Every species has an answer that is not a bigger gun.** The game refuses any species that
  cannot be beaten in at least two different kinds of way.
- **Everyone on a server meets the same species**, because the server makes it once and sends the
  finished sheet, about 1.2 KB.
- **An attack has seven steps:** warning, approach, breach, the fight inside, holding or losing a
  section, retreat, clean-up. Every step has work for people who never fight, and it is real
  work: finding a leak, treating the hurt, feeding the crew, moving animals, making power safe.
- **Attackers want something**, and some attacks end when they get it, get it back, or are talked
  to.
- **Homes are never the target, and nobody comes back to a ruin.** Shared places really break and
  wait to be repaired. What you own is safe while you are away, except what you chose to build
  outside the base's walls.
- **You choose how much of it you meet:** Attacks can be Off, Drills only, Few or Normal.
- **First to build:** one attacker kind, that respects walls and doors, at one gate.

## 2. A species from data

### 2.1 The parts

A species is one choice from each of twelve lists, in this order. Each list is a file in
`data/species/parts/`, and a part is a few lines a person can add in a text editor.

| Slot | Examples | What it changes in play |
|---|---|---|
| Where it comes from | a dark world, a heavy world, a sea world, open space, built, "elsewhere" | what it can stand: weight, cold, no air |
| Body | two legs, six low legs, limbless, shell dome, wheel, floating bag, a cloud of small ones | size, which doors and ducts it fits, where to aim |
| Skin | hide, fur, horn plate, slime, metal plate, crystal, bark, embers | armour, and what hurts it |
| Moves by | walking, running, climbing, leaping, burrowing, rolling, drifting | speed, and where it can reach |
| Breathes | our air, its own air from a tank, nothing (it runs on power), heat, light | whether venting, chilling or cutting power stops it |
| Senses most | sight, light, radio, smell, sound, shaking of the ground | how to hide from it or mislead it (the six channels of [detection-sensing.md](detection-sensing.md)) |
| Gets in by | the door, cutting, acid, digging, drop pods, hidden in cargo, a tear, the ship's network | what the warning looks like and what must be repaired |
| Weapon | bite, claws, ram, sting, acid, spines, shock, cutter, bolts, beam, dust | one of today's five kinds of damage, near or far |
| Decides like | a swarm, a pack, raiders, a siege, a stalker, following orders, led by one, curious | how a wave behaves |
| Wants | food, a nest, metal, power, heat, water, quiet, the way out, something it lost, territory | where it heads, and how it might end without a fight |
| Fears | bright light, fire, water spray, loud sound, cold, dry air, losing its leader, losses | what drives it off |
| Leaves behind | bodies, wreck and parts, eggs, spores, acid pools, ash, shards, foul air, live batteries | the clean-up, and what can be learnt or salvaged |

**Families** say which parts belong together and set the look and the sound of the names. Five to
start with, each one file in `data/species/families/`:

- **Animal-like:** living creatures, hungry, frightened or defending something.
- **Machine-like:** somebody's machines, or machines left running after their makers died. Never
  "the AIs": the ship's own AIs, like its people, are on the defending side.
- **Demon-like:** what the crew call the things that come through from elsewhere. They live on
  heat, dread one plain thing, and leave ash. No names, signs or figures from any living religion.
- **Fungus-like:** slow, patient, spreading by spores.
- **Crystal-like:** stone and light, eats metal and rock.

A sixth family is a sixth file. So is a species written by hand for the story, in
`data/species/named/`: it fills in the same twelve choices, picked instead of drawn.

### 2.2 How a seed makes a species that hangs together

1. The seed picks the family.
2. The slots are filled in the order above. Each part carries plain tags: what it **gives**
   (`legs`), what it **needs** (`legs`, to run), and what it **refuses** (`heavy`, to climb). Only
   parts that fit the tags so far can be drawn, and each has a weight saying how common it is.
3. Size is drawn inside the body's range, small ones as likely as large ones.
4. **Speed, health and strength come from size, not from more dice.** Top speed follows a published
   law measured over hundreds of kinds of animal (section 12). Health and damage grow with mass by
   one rule in `data/species/sizes.ron`, and plate adds health and costs speed.
5. The species gets up to four **kinds of body**: scouts, the main body, breakers (large, few) and
   a leader. They are the same species at different sizes.
6. **The answers check** (2.4). A species with too few answers is thrown away and drawn again.
7. It gets two names. The crew's nickname is made from what you notice first ("the grey
   drillers"). Its own name is built from the family's sounds and checked against
   `data/species/names_never.txt`, which lists insults and names from other people's games, films
   and books.

Checked on 100,000 seeds with the test list ([the
scripts](../reference/research/2026-12-22-alien-invasions/README.md), a calculation and not game
code): no seed got stuck, and no species came out with fewer than two kinds of answer.

Five species the test made, with their seeds in brackets. They were chosen from the first ten
printed. Their parts, sizes and speeds are exactly what came out; a person made up the names.

| The crew might call it | What it is | Main body | What works |
|---|---|---|---|
| the signal walkers (3, machine-like) | Walks on two legs in metal plate, comes in by the door, fires a beam, follows orders | 57 kg, 5 m/s | It came to stop a radio noise. Switch the noise off and it goes. Radios off hides you; cutting the power it feeds on slows it. |
| the drillers (17, fungus-like) | A bark-covered dome that digs in from below and chokes the air with dust; a swarm | 180 kg, 4 m/s | It lives on light and wants water: lamps out, a line of fire, or a tank of water opened outside. |
| the glass mites (21, crystal-like) | Six low legs, crystal shell, drops in pods, settles in and fires a beam | 7 kg, 2 m/s | Brittle, so blunt blows. Radio noise drives it off. It wants metal: give it scrap. |
| the cold sparks (26, demon-like) | A flying cloud of embers that drinks warmth, through a tear | 43 kg, 5 m/s | Weapons hardly matter. Fire hoses, a chilled section, darkness, or a lamp as a lure. |
| the lamp runners (41, animal-like) | Six low legs, scales, hidden in cargo, shocks what it touches | 110 kg, 15 m/s | Nobody outruns it, so doors matter. It runs to light and hates cold. It is only hungry. |

### 2.3 "Infinite", said honestly

Two species with different numbers are not different to a person. Writers on generated worlds call
this the "bowls of oatmeal" problem: ten thousand bowls can each be unique and still look the same
(section 12). So:

- **We count what people notice:** body, skin, movement, weapon and way of deciding.
- **A server never sends two alike in a row.** A new species must differ from the last five in at
  least three of those. In 5,000 attacks in a row that meant drawing again about once in five, and
  never more than four times.
- **New parts beat new seeds.** One new body multiplies with everything that fits it. That makes a
  part the best thing a modder can add.
- **Species come back.** About half of attacks (J) are by kinds the server has met before, so what
  people learnt about them is worth something. New players can read it: the crew's notes on a
  species fill in as people study what it left behind, and are shared by the whole server.

### 2.4 No species without an answer

There are four kinds of answer. A species must have at least two; in the test, 97 in 100 had three
or four.

- **Fight:** what hurts it more (blunt blows on brittle shells, the joints of plate, its leader).
- **Hide or mislead:** how to defeat its main sense (stay still, stay dark, lure it with a lamp).
- **Use the place:** vent or chill the section, cut the power, floodlights, sirens, fire hoses, a
  shut door.
- **End it:** give it what it wants, give back what it lost, let it pass, stop what drew it.

The sheet stores the answers, and people discover them. The Simplified mode shows them outright
(section 6).

### 2.5 The same species for everyone

- **One maker.** On a server, the server makes the species; offline, your own app does. The seed is
  mixed from the world's own seed and the attack's number, in whole-number arithmetic, so the same
  world gives the same species on any computer. The random-number library today's simulation uses
  does not promise the same results between versions, so this needs its own small generator (the
  same mixing step `sim_seed.rs` already uses).
- **The finished sheet is sent, not the seed.** It is about 1.2 KB, once. Two players then see the
  same species even if one has added parts or runs an older version. A player missing a part's
  model sees the plain body shape.
- **A species has a code** you can give a friend. With the same part files it makes the same
  species, for a solo game or a drill.

### 2.6 Adding to it with a text editor

A part, as it would look in `data/species/parts/fears.ron`:

```ron
(
    id: "loud_sound",
    name: "loud sound",
    families: ["any"],
    needs: ["hears"],        // only a species that hears can fear noise
    refuses: [],
    gives: ["flees_sirens"],
    weight: 30,              // how common; 10 is ordinary
    answer: (kind: Place, says: "Sirens and alarms drive it off."),
)
```

- Files are read again while the game runs, like the other data files.
- `just validate-data` checks every part and draws thousands of species from the files. At start, a
  part that breaks the rules is left out, and the game says which file and line and why.
- The finished sheet becomes a creature the way a row of `data/creatures.csv` does today, so
  damage, armour, loot and the Dev page's spawn tool all work on it. An attack may also name a row
  of `creatures.csv` directly, as [forward-operating-base.md](forward-operating-base.md) section 5
  expects.

### 2.7 How they look and sound

Today every creature is a box figure. The real technique, one body plan at a time:

- **Modelled parts on a shared skeleton for each body plan**, with sockets where heads, limbs and
  weapons join, and one skin material for each skin part.
- **Legs that place themselves on the ground**, so any leg length and any slope walks properly.
- **Size, colours and patterns from the sheet**, built on each player's computer.
- **A voice from the sheet too**: a few recorded or synthesised calls per family, shifted by size.

One body plan is modelled and checked before a second is started.

## 3. How an attack runs

### 3.1 When, how big, and by whom

- **Where and when** is data, in one shape: `data/attacks/schedule.ron` for the ship,
  `data/colonies/attacks.ron` for a base. The base is attacked often, because going there is
  choosing the fight. The ship is attacked seldom.
- **Only in played time.** An attack never starts or runs in a closed solo game. On a server one
  starts only when enough people are on.
- **Not in your first hours** (J), and never before you have been offered a drill (section 5).
- **Sized once, when the warning starts,** from the people on and the crew standing guard. People
  who join later make it easier. People who leave are replaced by crew.
- **Points, so any species is a fair fight.** One body's worth is the square root of its health
  times its damage a second. That follows from Lanchester's square law for groups where everyone
  can reach everyone (section 12). The five examples come to 12 to 33 points a body, so the same
  attack is about 80 drillers or 220 glass mites. A wave is a share of the defenders' own points:
  about half at Few, nine tenths at Normal (J).
- **A doorway changes the sum.** When only a few can fight at once, numbers count for much less.
  Holding a door instead of a hall is real tactics, and the game teaches it.
- **It always ends.** Every attack has a longest length (about 40 minutes for the largest, J).
  After that they leave with what they have.

**Who they are, in the story** (decided, section 11). The canon already has the reason there is no end of
kinds. The trap has been catching travellers for millennia, and "many are still alive just trying
to figure out how to get out" (10.5.2). So the attackers at Agartha are mostly **others who are
stuck too**: hungry, short of metal, water and power, or sure that the newcomers brought the way
out. More arrive as the trap catches them. Machine-like ones are the old war's machines, still
following orders. Demon-like ones come through the makers' own devices.

### 3.2 The ways in, on the steel ship

The ship's own shape decides these. The rings turn once in 96 seconds to give weight, so their rim
moves at 151 m/s, and anything clinging to the outside hangs from it as if from a ceiling. An
attacker that lets go is 450 m away ten seconds later. The hull is 592 mm of steel, which no hand
weapon goes through. So nobody simply walks up and cuts a hole, and each real way in is a place
with its own defence.

| Way in | Why there | The warning | What holds it |
|---|---|---|---|
| The still disc: docks, hangars, the gateway | It does not turn, so it is the easy place to come alongside | Long: seen on approach | Turrets, fighter craft, dock doors |
| The hangar locks under the rings | Doors in the underside's floor, for craft that match the rim's speed | Long, then seconds | Locks shut, turrets handing the target round the rim |
| The roof's glass | Panes, not armour; a fall of 54.5 m to the ground | The approach, then breaking glass | Crews on the roof walks, nets, lights. Only over shared ground: parks, squares, Main Street |
| The bow ring's glass front wall | Glass, facing open space at the train's open end; it moves at the rim's speed | Long | Shutters, turrets, the promenade cleared |
| Hidden in cargo or salvage, or as eggs | People bring it in themselves | None outside; signs inside: sounds, missing stores, a sick animal | Inspection, quarantine, trackers |
| A tear | Only near the gateway or a makers' device | Instruments and lights misbehave | Keep the device's hall clear and its doors shut |
| The ship's network | Machine-like kinds only | Doors and drones do odd things | Unplug the section, start it again clean |

At the base the ways in are the gate, the wall, the pad, digging, and later the dark tube. Each
place lists its own in `data/attacks/ways_in.ron`, and an attack only picks a species whose way in
exists there. So diggers come to bases, never to a steel hull.

**The network attack is only ever in the game's world:** doors, drones and turrets aboard. It never
touches, or pretends to touch, a player's real computer, files, messages or account.

### 3.3 What a hole does

Worked out for air rushing out through a clean hole (section 12). "Thin" is 70% of normal
pressure, about the air at 3,000 m. A ring has so much air that a hole there is a repair job. A
single hangar has so little that it is a run for the door.

| Space | A fist-sized hole | A 1 m2 hole | A 4 x 4 m hole |
|---|---|---|---|
| One ring (2.09 billion m3) | about 20 years | 75 days | 5 days |
| One hangar hall, all the way round the ring (55 m wide, 13 m high) | 37 days | 9 hours | 33 minutes |
| One 55 x 55 x 13 m hangar, if it were shut off by itself | 3.4 hours | 2 minutes | 8 seconds |
| A lock and hangar as big as the base's (20 x 60 x 15 m), on an airless world | 1.5 hours | 1 minute | 4 seconds |

These are times to thin air with nobody patching. As drawn today, hangars open onto a hall that runs
right round the ring between fire walls. So with the largest hole there is a real choice. Leave the
hall open, and everyone in it has half an hour. Shut off the holed hangar, and the hall is saved,
but whoever is inside has seconds. **How the ship seals itself is not designed here.** The fleet
design lane is writing the sealing layers (home, hangars, a section of a ring, the ring, the disc),
and this plan uses them (section 9). Agartha's own air can be breathed, so a hole in the base lets
in the storm and its grit, not a vacuum.

### 3.4 The seven steps

| Step | What happens | Length (J) | Fighters | Everyone else |
|---|---|---|---|---|
| 1. Warning | Something is seen, or signs are found. What is known goes on every screen, in words, light and sound together | 10 minutes for a usual one, 30 or more for a large one, almost none for a stowaway | Arm, take posts, man turrets | Stow loose things, move animals, fill water, start the pots |
| 2. Approach | They cross the open ground outside | 2 to 5 minutes | Turrets, fighter craft, decoys | Shut doors in order, power to the turrets, watch the sensors |
| 3. Breach | They reach a way in and work on it | 1 to 5 minutes | Hold the door | Brace it, weld it, or clear the section and shut the next one |
| 4. The fight inside | They head for what they want | 5 to 20 minutes | Slow them, use what they fear | Treat the hurt, route power and air round the fight, carry supplies, find what they want |
| 5. A section held or lost | It is theirs when no defender is left standing in it | any time | Take it back when ready | Keep the next section running without it |
| 6. Retreat | They are driven off, get what they came for, lose heart, or run out of time | 1 to 3 minutes | Let them go, or follow | Count people, check who is missing |
| 7. Clean-up | Leaks, acid, eggs, fires, wreckage, the hurt, the tired | hours of ordinary work, whenever people like | Sweep for stragglers | Most of the work, and most of the reward |

**A lost section is never a dead end.** Its doors are shut, its systems are off, and its
neighbours carry the load. It can be taken back at any time. If nobody does, the crew take it back
within a day (J).

**What they do there** follows from what they want. Metal-eaters strip a store, hungry ones clear
growing trays, nesters lay eggs. Most they can take from a shared store is a tenth (J).

### 3.5 For people who do not fight

This is most of the work, so it is most of the design. Each job is a row in `data/attacks/jobs.ron`
naming its skill, and it pays the same as fighting (J).

| Job | What you really do | Skills it trains |
|---|---|---|
| Find the leak | What station crews do: gather, work out how long the air lasts, then shut hatches a part at a time and watch the pressure until the leaking part is found | life_support |
| Patch and shore | Clean the edge, fit a plate, brace it, weld it, test it | welding, construction, repair |
| First aid and triage | Sort by who cannot wait, stop bleeding, open airways, hand over | first_aid, medicine |
| Move people | Lead a street or a hangar's crew to somewhere safe, count heads, find the missing | rescue, leadership |
| Move animals | Calm them, move them in small groups, keep kinds apart | animal_husbandry |
| Power and pipes | Make a damaged board safe, feed the turrets another way, close the right valve | electrical, plumbing, hvac |
| Fire | Find the fuel, shut its air, pick the right extinguisher | firefighting |
| The network | Unplug the bad section, restore it from a clean copy | networking |
| Cook | Hot food and water for hundreds, safely, at odd hours | cooking, nutrition |
| Supply | The right thing to the right door in time | logistics, driving |
| Watch | Read the sensors, say what is known and what is not | electronics, tactics |
| Talk | Work out what they want, and offer it | mediation |
| Clean up and study | Handle acid, spores and sharp waste, wash down, sort salvage, keep notes | sanitation, chemistry, radiation_safety |

A person can also do none of it. Homes are never the target (section 8), so your own home is a safe
place in every mode, and sitting it out there costs nothing. The storm refuge planned under each
home ([mothership-master-plan.md](mothership-master-plan.md) 1.16) is on the underside, beside the
hangars, so it is the place to go only when the attack comes from above.

### 3.6 Ending it without a fight

Every species wants something. If the defenders find out what, they can sometimes give it, return
it, or stop what drew the attackers. That ends the attack as a win, with the same reward. Some kinds
cannot be talked to, and the sheet says so once people know them. A kind that was dealt with fairly
may stop coming, trade, or send a warning about others (a later rung).

### 3.7 Where no player is

Crew hold the sections with no players in them. They are worked out as groups, not as bodies, by
the same points as in 3.1. For example, 40 crew against 20 equal attackers lose 4 of their own by
the time half the attackers are down; 20 against 20 lose 10. A section with no player can be
lost, but nothing in it can be destroyed for good (section 8). Crew who fall wake in a new body, as
players do.

## 4. What defends

Four layers. Each can be built, looked after and used, which are three different ways to play.

1. **Seeing them early.** Sensors, patrols, and people who notice things.
2. **Outside: turrets and fighter craft.** Turrets follow
   [turret-defense-minigame.md](../game/turret-defense-minigame.md): built, fed with power and
   ammunition, kept in order, then aimed by a person or left to track by themselves. A turret on a
   turning ring sees a target for only part of each turn, so it hands it to the next; the still
   disc's turrets keep theirs. Fighter craft meet attackers further out, and need the flying of
   [vehicles-and-flight.md](vehicles-and-flight.md) first.
3. **At the door.** Walls, shut doors, lights, sirens, hoses, foam, decoys. These use what a
   species fears, so they are chosen after the warning says what is coming.
4. **Inside.** Crew and players, with what they carry. Hand weapons cannot hole the hull, but they
   can break glass, pipes and cables, and what you break you repair.

## 5. How people learn: drills

- **A drill is an attack with crew playing the raiders**, in bright vests with marker weapons. His
  comparison is fire drills and naval exercises. It is the only time the attackers are human, apart
  from arenas.
- **It runs on the same rules as the real thing**: the same warning, doors, jobs and lengths. A
  hit marks you out for a minute, and nothing breaks or is used up.
- **It can be any species.** The raiders act the part, so a crew can practise against a kind the
  server has met, or a code from a friend.
- **Anyone can call one** for their own home, crew or section. The ship holds one regularly, and
  joining is a choice.
- Drills train the same skills as the real work.

## 6. Two modes, and how much of it you meet

**Settings > Gameplay** gets two rows, as data like the others in `data/gameplay/levels.json`. In a
server's shared world the server's rules decide both, as they do today.

**Attacks**

| Level | What it means |
|---|---|
| Off | None, on the ship or at a base. Nothing in the game needs an attack to be finished |
| Drills only | Practice, when you join one |
| **Few (the one to start with, decided)** | The ship seldom, with a long warning. The base on its schedule, small |
| Normal | The ship now and then, the base often |

**Fighting**: Forgiving (the one to start with) or Realistic.

| Part | Forgiving | Realistic |
|---|---|---|
| Knowing the enemy | Its answers are shown when it is first seen | You find them out and write them down |
| Speed | Never faster than you can run | What its size gives it |
| Its senses | Sight and sound, simple | All six channels |
| Hits | Anywhere is the same | Where it lands matters (loadouts.md rung 7) |
| Wounds | One bar, treated with one kit | By place and kind, treated step by step |
| Air and holes | A warning, a clear time left, doors that shut themselves | Real pressure, real hatches |
| Turrets and power | They run while powered | Ammunition, heat, wear, wiring |
| Repair | One patch, one material | Clean, brace, weld, test |
| Crew | Hold on their own | Can be ordered, and tire |

**Comfort, separate from both.** These are your own even on a server:

- Leave out demon-like kinds, spider-like bodies, or crawling swarms. In a solo game they are never
  drawn. On a server you see a plain shape in their place, with the same size and moves.
- Blood off, which is the level to start with.
- No strobing lights unless you turn them on. Every alarm is in words, light and sound, so nobody
  needs to hear it or to see colour.

## 7. Servers and budgets

All of these are targets. None has been measured in the game, because creatures are not on the
network at all today.

| Shared, decided by the server | Worked out on each computer |
|---|---|
| The species sheet, once | Its model, colours, voice, how its legs move |
| The attack: where, how big, which step it is in | Alarms, lights, music (the score already takes a 0 to 1 intensity) |
| Where each attacker near you is, and what it is doing | The steps between two updates |
| Hits, after the server checks distance, timing and line of sight | Sparks, smoke, flames, dust, blood |
| What broke, and who repaired it | How the broken plate looks |
| Which sections are held or lost | Attackers too far away to matter |

**Network, for each player in the thick of it**

| What | Size and rate | Bytes a second |
|---|---|---|
| The 30 nearest attackers | 12 bytes, 10 times a second | 3,600 |
| Up to 170 more within 250 m | 12 bytes, twice a second | 4,080 |
| Hits, damage and section states | a few hundred bytes now and then | under 300 |
| **Ceiling** | | **8 KB/s; nothing with no attack on** |
| Once an attack | the attack's record 0.25 KB, each species 1.2 KB | |

- One 200-attacker fight with 100 players in it is about 0.8 MB/s from the server (6 Mbit/s).
- Today's position messages are text of about 250 bytes. Sent that way, the first two rows would
  be about 160 KB/s for each player. So attackers need the short binary form
  [crowd-navigation.md](crowd-navigation.md) section 8 already plans for crew.

**The server's own work:** 1,000 attackers finding their way 10 times a second is about 2 ms a
time on one core by crowd-navigation.md's figures, or 2% of that core. Today's creature code
compares every creature with every other, so it must use a grid first.

**Your computer**

| Work | Budget each frame |
|---|---|
| Up to 200 attackers with bodies: thinking (solo), moving, animating | 2.0 ms of processor |
| Drawing them | 2.5 ms of graphics card |
| Effects: sparks, smoke, flames | 1.0 ms of graphics card |

- A wave of 1,000 is 200 bodies near you and 800 as moving groups further off.
- The ship's plan already spends the whole 8.3 ms a frame that 120 frames a second allows
  ([mothership-master-plan.md](mothership-master-plan.md) section 5). So a fight inside holds
  **60 frames a second** on the operator's graphics card (an RTX 4070), and far scenery steps down
  first.
- On a computer that cannot do it, the game says so and names the setting: fewer bodies, more
  groups, the same attack.

## 8. What can be lost

Three ways were weighed, and B was decided (section 11):

- **A. Nothing lasts.** Everything is as it was when the attack ends. Safe, but repair means
  nothing and the base's "constant fight" has no stakes.
- **B. Shared things break and are mended; what is yours is safe. Decided.**
- **C. Everything can be lost.** The most tense, and it breaks a rule already set: nobody comes
  back to "a ruin I could not prevent" ([offline-progression.md](offline-progression.md)).

What B means:

| Thing | Can it be damaged? | Can it be gone for good? |
|---|---|---|
| Your home and what is in it | No. Homes are never the target | No |
| Your home, if you are there and chose "fight at my home" | Yes | No: one button puts it back as it was |
| Shared parts of the ship: docks, stores, parks, Main Street | Yes, and it waits for repair with real materials | No |
| Shared stores | Up to a tenth taken | The amount taken, yes |
| The base inside its walls | Yes, zone by zone from the gate. A player's own lot counts as a home | No. The barracks never falls |
| What someone built outside the walls | Yes | Yes, as already decided. The design is kept, and part of the material lies in the wreck |
| What you carry | By the Death setting ([death-and-your-pack.md](death-and-your-pack.md)) | By the Death setting |
| You, and the crew | Yes | No, within the link you wake in a new body |
| Animals and plants | Yes | That one, yes. Its kind, no: saved seed and the gene vault (the fleet design lane is planning it) bring it back |
| Skills, notes, names, credit | No | No |

And three rules about being away:

- **Nothing happens to what is yours while you are away.** Not on a server either. The one exception
  is already decided: what you build outside the base's walls is at your own risk.
- **Shared damage left alone does not spread.** The crew make it safe within a day (J). The rest
  waits for anyone who enjoys the work.
- **If the server restarts, or a solo game is closed, in the middle of an attack,** a server's
  attack ends as a retreat, and a solo game's picks up where you left it.

## 9. Rules that must stay true, and what this needs from other plans

**Rules**

- New enemies are never human, except in drills and arenas.
- No kind is an enemy for what it is. It is an enemy for what it is doing.
- Every species has at least two kinds of answer.
- No looks, names or sounds from other people's games, films or books.
- Nothing about an attack reaches outside the game: no real files, messages, account or devices.
- No AI model is needed. Attackers decide by rules in data.
- The game says plainly that an attack is coming, and how to have fewer.

**Needed from other plans**

- **The ship's sealing layers** (the fleet design lane, not landed on 2026-12-22):
  - which doors shut by themselves and how fast, and which a person can shut, force or weld;
  - how long each closed part's air lasts with a hole of a given size;
  - how a part is marked held, lost, sealed or open, in a few bytes;
  - a way for people to get out of a part that has just shut;
  - where a hangar's people go in the first 8 seconds of a large hole.
- **Damage and repair** as records: [ship-geometry.md](ship-geometry.md) section 6.
- **Walls and doors that bodies respect:** [crowd-navigation.md](crowd-navigation.md) rung 1 is
  built, for people. Attackers use the same.
- **Weapons that reach, and hit places:** [loadouts.md](loadouts.md) rungs 7 and 8.
- **Arenas first.** The operator put player arenas before this kind of fighting, to get combat and
  gear right. Rungs 1 to 5 below use what combat can do today and need not wait. Rung 6, where
  species start to fight differently, does.

## 10. The rungs

Each works by itself and is checked before the next. The first five use one attacker kind.

| # | What is built | How we know it works |
|---|---|---|
| 1 | **One attacker that behaves.** One row of `creatures.csv` finds its way with the crowd's paths, cannot walk through walls or shut doors, moves at its own speed, and attacks because of a side it is on, not a hard-coded rule. Solo only | A test: with the door shut it never gets in; with it open it arrives by the door. A rig shows it in the world |
| 2 | **One attack at one gate.** Warning, approach, breach, retreat, from one row of data, against one wall and one door. The Attacks setting | Off gives none. Few gives one, with its warning first. It ends by itself, held or not |
| 3 | **The other jobs, and the drill.** The broken door is patched and welded, the hurt are treated, and the same row runs as a drill with crew as raiders | A person who never strikes a blow finishes the attack and is credited. After a drill, nothing is changed |
| 4 | **A turret**, from the turret design's first slice, fed with power and looked after | It stops a set wave when powered and not when unpowered |
| 5 | **On a server.** The server runs the attackers, in the short binary form | Two players see the same attacker within half a metre. Bytes and frame times are measured against section 7 |
| 6 | **Species from parts.** The generator and one family, animal-like, with one body plan properly modelled | 100,000 seeds: none stuck, all with two kinds of answer. Two computers agree. A part added in Notepad appears |
| 7 | **Sections held and lost**, crew holding the ones without players, on top of the ship's sealing layers | A section is lost and taken back. A player away the whole time finds their home untouched |
| 8 | **Machine-like, then demon-like, then the others**, each with its own way in: the network, the tear | Each family has one attack that is won without weapons |
| 9 | **The base's constant fight** on its schedule, storm side first and the dark tube later | A week of the schedule on a test server: no zone is lost for good, no player's lot is touched |
| 10 | **Fighter craft**, once flight is ready | A wave is thinned before it lands |
| 11 | **Dealing with them:** wants met, trade, kinds that become neighbours | A species that was paid stops coming, and warns of another |

The base's own rung 4 ("One attack") is this plan's rungs 1 to 3 at the base's gate. Whichever
place exists first gets them first.

## 11. The seven questions, decided 2026-12-22

Asked "Go with all seven recommendations in the invasion plan?", the operator answered "Yes, all
seven". Each recommendation stands as decided.

1. **Do real attacks come before the trap?** The film says the first three systems are empty and
   the galaxy reads as silent. *Decided:* on the story servers, before the tragedy there are
   only drills, debris and derelict stations, so the first real attack lands as a shock. Solo games
   and other servers follow their own Attacks setting.
2. **What can be lost?** *Decided:* B in section 8. Shared things break and are mended, your
   home is never the target, and nothing of yours is lost while you are away, except what you chose
   to build outside the base's walls.
3. **Can the base ever fall?** *Decided:* no. It can be pushed back zone by zone to the
   barracks, which always holds. A server may choose "the base can fall".
4. **What do Attacks start at?** *Decided:* Few, because an invasion "is an event that'll happen".
   Hostile wildlife stays a setting of its own, and still starts at Off.
5. **May some attacks end by talking or giving, and may some kinds become neighbours?**
   *Decided:* yes to both.
6. **Who are they, at Agartha?** *Decided:* mostly others caught in the same trap, some of the
   old war's machines, and things that come through the makers' devices.
7. **What is "demon-like" in the fleet's world?** *Decided:* the crew's word for whatever comes
   through the makers' devices, never anything from a real religion. This touches the open question
   of what "magic" is ([respawn-and-revival.md](respawn-and-revival.md)).

## 12. Where the numbers come from

The sums and the species test are scripts anyone can run:
[docs/reference/research/2026-12-22-alien-invasions](../reference/research/2026-12-22-alien-invasions/README.md).

- **Top speed from mass:** Hirt and others, "A general scaling law reveals why the largest animals
  are not the fastest", Nature Ecology & Evolution, 2017
  ([page](https://www.nature.com/articles/s41559-017-0241-4)); the numbers for running and flying
  are in its supplementary table 4. Shares taken off for plate, digging and creeping are (J).
- **Air through a hole:** the choked-flow equation as NASA Glenn gives it
  ([page](https://www.grc.nasa.gov/WWW/k-12/airplane/mflchk.html)), for air at 20 C, with 0.6 for a
  rough-edged hole (J). It comes to 119 m3 of air a second through each square metre.
- **Finding a leak:** the astronaut Robert Thirsk's account of the space station's drill, 2015
  ([page](https://robertthirsk.ca/2015/09/25/crew-response-to-rapid-station-depressurization/)).
- **Groups fighting groups:** Lanchester's laws, 1916, read in summary only
  ([page](https://en.wikipedia.org/wiki/Lanchester%27s_laws)).
- **The bowls of oatmeal:** Kate Compton's phrase, read in Rabii and Cook, "Why Oatmeal is Cheap",
  2023 ([paper](https://ar5iv.labs.arxiv.org/html/2305.02131)).
- **The ship's sizes:** [mothership-master-plan.md](mothership-master-plan.md) 1.14 to 1.21 and
  3.22.16. **A ring's air:** [ship-life-support.md](ship-life-support.md) section 12.
