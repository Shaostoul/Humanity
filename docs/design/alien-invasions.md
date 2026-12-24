# Alien invasions: endless attackers from data, and an attack from first warning to clean-up

<!-- planned files: data/species/parts/fears.ron data/species/named/ data/species/names_never.txt data/colonies/attacks.ron data/gameplay/aboard.ron data/derelicts/ data/derelicts/practice_wreck.ron -->

**Status: direction decided 2026-12-22.** The operator took all seven recommendations of section 11
the same day ("Yes, all seven"). Section 10 says which rungs are built. What works today is in
[creatures-and-combat.md](creatures-and-combat.md); section 10 starts from it. (J) marks a judgement: a
number or a choice nobody has measured or decided yet.

Added the same evening from two more things he said: other forms of existence (2.8), raids on derelict
stations (section 13), and nobody being reckless on our own ships (4.1).

**Related:** [forward-operating-base.md](forward-operating-base.md) (the base that is attacked
most), [game-setting-and-intro.md](game-setting-and-intro.md) 3.5 and 10.5 (the story),
[mothership-master-plan.md](mothership-master-plan.md) (the ship), [ship-geometry.md](ship-geometry.md)
section 6 (damage), [detection-sensing.md](detection-sensing.md) (the senses),
[crowd-navigation.md](crowd-navigation.md) (how bodies find their way),
[loadouts.md](loadouts.md) section 7 (strikes and hit places),
[gravity-and-movement.md](gravity-and-movement.md) (moving without weight),
[server-rules.md](server-rules.md), [offline-progression.md](offline-progression.md),
[turret-defense-minigame.md](../game/turret-defense-minigame.md).

## 0. His words (quoted exactly)

> "An alien invasion is an event that'll happen. Including of infinite different alien species. From techy to animalistic to demons to whatever else we can dream up." (2026-12-22)

> "strictly PvE content that is humans vs nonhumans to symbolize a united humanity" (2026-11-14)

> "I like the idea of point defense turrets, flying around is fighter craft, and invasions of aliens, robots, demons, whatever. We could have human raiders as practice runs similar to fire drills or RimPac or whatever." (2026-11-14)

> "Aliens will regularly attack the FOB so, it'll be a constant fight." (2026-12-20)

> "what about interdimensional or extradimensional creatures? Other forms existence?" (2026-12-22, on what "demon-like" means)

> "Oh, kind of like the aliens from the movie Titan AE." (2026-12-22, on beings made of energy)

> "Just to specify there will be a PvP arena. However the lore of the story is humanity is united in peaceful harmony. We don't want humans doing anything reckless on the fleet ships but, by all means blow holes in the derelict alien station they're raiding." (2026-12-22)

> "We'd treat any arena combat as simulation, not "real-world" combat. Like a holodeck or VR sim so it can appear a gorey/destructive as it would normally but, "not real" to the fleet." (2026-12-22)

And on derelicts before the trap: "We could even do mock exploration missions of derelict stations to
start testing combat." (2026-12-20, [game-setting-and-intro.md](game-setting-and-intro.md) 10.5.2)

Invasions are not a new idea of his. The project's design of 2019 to 2023 already lists "Fleet
Events: Server-wide scenarios (alien invasions affecting facilities)"
([project-universe-design.md](../history/project-universe-design.md)). The same old writing greets
aliens as friends and has an alliance with some of them, so this plan never makes "alien" mean
"enemy".

## 1. In short

- **A species is twelve choices from lists in text files**: where it comes from, body, skin, how
  it moves, what it breathes, what it senses, how it gets in, its weapon, how it decides, what it
  wants, what scares it, what it leaves behind. A number (the seed) makes the choices, and each
  choice rules out what would not fit it. Size sets its strength and how long its legs are, and
  its legs set its speed, by what was measured on real animals.
- **There is no end to them, and we can say how many you would notice.** A test list of 117 parts
  in five families makes 71.7 million different part lists. A person tells them apart by fewer
  things, and 100,000 seeds gave about 7,800 that differ at a glance. More variety comes from
  adding parts, which anyone can do in Notepad.
- **Every species has an answer that is not a bigger gun.** The game refuses any species that
  cannot be beaten in at least two different kinds of way.
- **Some of them are not bodies at all:** a thing made of energy, a thing only partly in our space,
  one mind in many bodies, a life at another speed, a tune that spreads. They are rare, each has a
  rule of its own to learn, and many mean no harm (2.8).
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
- **It goes the other way too.** Crews raid derelict alien stations, and there every wall, door and
  hull can be blown open, with everything that follows (section 13).
- **On our own ships nobody is reckless.** Holes there come from attackers, debris or accidents,
  never from a player (4.1).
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
| Breathes | our air, its own air from a tank, nothing (it runs on power), heat, light | whether an emptied lock, a cold room or a cut cable stops it |
| Senses most | sight, light, radio, smell, sound, shaking of the ground | how to hide from it or mislead it (the six channels of [detection-sensing.md](detection-sensing.md)) |
| Gets in by | the door, cutting, acid, digging, drop pods, hidden in cargo, a tear, the ship's network | what the warning looks like and what must be repaired |
| Weapon | bite, claws, ram, sting, acid, spines, shock, cutter, bolts, beam, dust | one of today's five kinds of damage, near or far |
| Decides like | a swarm, a pack, raiders, a siege, a stalker, following orders, led by one, curious | how a wave behaves |
| Wants | food, a nest, metal, power, heat, water, quiet, the way out, something it lost, territory | where it heads, and how it might end without a fight |
| Fears | bright light, fire, water spray, loud sound, cold, dry air, losing its leader, losses | what drives it off |
| Leaves behind | bodies, wreck and parts, eggs, spores, acid pools, ash, shards, foul air, live batteries | the clean-up, and what can be learnt or salvaged |

**Families** say which parts belong together and set the look and the sound of the names. Each is one
file in `data/species/families/`. These five are bodies; 2.8 adds five that are not:

- **Animal-like:** living creatures, hungry, frightened or defending something.
- **Machine-like:** somebody's machines, or machines left running after their makers died. Never
  "the AIs": the ship's own AIs, like its people, are on the defending side.
- **Demon-like:** the crew's word for one family that comes through from elsewhere. They live on
  heat, dread one plain thing, and leave ash. No names, signs or figures from any living religion.
  Not everything from elsewhere is demon-like (2.8).
- **Fungus-like:** slow, patient, spreading by spores.
- **Crystal-like:** stone and light, eats metal and rock.

One more family is one more file. So is a species written by hand for the story, in
`data/species/named/`: it fills in the same twelve choices, picked instead of drawn.

### 2.2 How a seed makes a species that hangs together

1. The seed picks the family.
2. The slots are filled in the order above. Each part carries plain tags: what it **gives**
   (`legs`), what it **needs** (`legs`, to run), and what it **refuses** (`heavy`, to climb). Only
   parts that fit the tags so far can be drawn, and each has a weight saying how common it is.
3. Size is drawn inside the body's range, small ones as likely as large ones.
4. **Speed, health and strength come from size, not from more dice.** Top speed is what legs of
   its length can do (section 12). Health and damage grow with mass by
   one rule in `data/species/rules.ron`, and plate adds health and costs speed.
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
| the cold sparks (26, demon-like) | A flying cloud of embers that drinks warmth, through a tear | 43 kg, 5 m/s | Weapons hardly matter. Fire hoses, a chilled room, darkness, or a lamp as a lure. |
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
- **Use the place:** a shut door, cut the power, floodlights, sirens, fire hoses, or draw it into a
  craft lock and pump the lock down.
- **End it:** give it what it wants, give back what it lost, let it pass, stop what drew it.

**A hall is never emptied to stop them.** The homes stand on its roof. With the ring's air above that
deck and none below, the deck would come down, homes and all
([ship-life-support.md](ship-life-support.md) 13.3). What can be emptied, or chilled, is a room built for
it: a craft lock, or a room of the still disc. Such a room is not always near, so it never counts as one
of a species' two kinds of answer. In the test, 279 of 100,000 had nothing better for their second, and
those are thrown away and drawn again.

The sheet stores the answers, and people discover them. The Simplified mode shows them outright
(section 6).

### 2.5 The same species for everyone

- **One maker.** On a server, the server makes the species; offline, your own app does. The seed (its
  code) is a number the attack draws with its other draws, which come from the world's own seed, and
  everything about the species is worked out from it in whole-number arithmetic, so the same code
  gives the same species on any computer. The random-number library today's simulation uses
  does not promise the same results between versions, so this needs its own small generator (the
  same mixing step `sim_seed.rs` already uses).
- **The finished sheet is sent, not the seed.** It is about 1.2 KB, once. Two players then see the
  same species even if one has added parts or runs an older version. A player missing a part's
  model sees the plain body shape.
- **A species has a code** you can give a friend. With the same part files it makes the same
  species, for a solo game or a drill.

### 2.6 Adding to it with a text editor

A part, as it would look in `data/species/parts/fears.ron` (rung 6c; every line a part can have today is
explained in `data/species/parts/origin.ron`):

```ron
(
    id: "loud_sound",
    name: "loud sound",
    needs: ["hears"],        // only a species that hears can fear noise
    gives: ["flees_sirens"],
    weight: 30,              // how common; 10 is ordinary
    answers: [(kind: Place, says: "Sirens and alarms drive it off.")],
)
```

- Files are read again while the game runs, like the other data files.
- `just validate-data` checks every part and draws thousands of species from the files. A file of one's
  own with a mistake in it is left out whole, and for one of the game's own the copy in the program is
  used; the game says which file and why.
- A part with an id that is there already takes that part's place; any other is one more.
- The finished sheet becomes a creature the way a row of `data/creatures.csv` does today, so
  damage, armour, loot and the Dev page's spawn tool all work on it. An attack may also name a row
  of `creatures.csv` directly, as [forward-operating-base.md](forward-operating-base.md) section 5
  expects.

### 2.7 How they look and sound

Built for the animal-like family on 2026-12-23 (section 10, rung 6b; 6d for the voice); the animals of `data/creatures.csv` are still
box figures. The technique, one body plan at a time:

- **Modelled parts on a shared skeleton for each body plan**, with sockets where heads, limbs and
  weapons join, and one skin material for each skin part.
- **Legs that place themselves on the ground**, so any leg length and any slope walks properly.
- **Size, colours and patterns from the sheet**, built on each player's computer.
- **A voice from the sheet too**: a few recorded or synthesised calls per family, shifted by size.

One body plan is modelled and checked before a second is started.

### 2.8 Other forms of existence

He asked: "what about interdimensional or extradimensional creatures? Other forms existence?" Those are
two questions, so the plan keeps them apart:

- **Where it comes from.** "Elsewhere", another dimension reached through the makers' devices, is one
  choice of origin. Many kinds can have it.
- **What sort of being it is.** Five more families are not bodies from another planet. Some come from
  elsewhere, some from a storm, a cold world or an old recording.

Each has **one rule of its own**, which the crew learn by meeting it, and then it can be dealt with.

**Field-like: made of energy.** A glow that runs along cables, or wraps itself round a piece of metal
and wears it.
- *The feel he has in mind:* "Oh, kind of like the aliens from the movie Titan AE." What the plan takes
  from that is an idea: **their craft and their bodies are the same stuff.** A craft can come apart into
  a boarding party, and the party can flow back together into a craft. The film's people belong to its
  studio, so ours share nothing else with them: not the name (it goes on `names_never.txt`), not the
  blue see-through figures, not their ships' shapes, their ruler or their quarrel with humanity.
- *Ours:* the colours of hot metal and polar lights, no faces, always moving, wrapped round something
  solid and plain to see: a ring, a girder, a dead machine. They come from storms and stars, and they
  follow current as moths follow a lamp.
- *Its rule:* it cannot hold itself together, so it always rides on something. Take that away and it
  goes out. A craft of theirs is held by one large solid piece at its heart, and every body that leaves
  it carries a small piece away.
- *It notices* live current and radio. It does not see or hear you.
- *It gets in* along cables and antennas. The warning: lamps dim and brighten slowly, radios hiss,
  compasses turn.
- *What works:* blows and bullets go straight through the glow, and the game says so in words at the
  first one: "Straight through. Hit what it rides on." The solid piece can be hit and broken with
  anything, and then the glow goes out. Or clip an earthed cable to the piece, or cut the power. Lead it
  off with a live cable somewhere else. If it came from a storm, show it the way back. So all four kinds
  of answer (2.4) are there, and nobody is left holding a weapon that does nothing.
- *Hostile?* Mostly it is a moth at a lamp. Some may live in Agartha's storm as neighbours (J).

**Slice-like: only partly here.** Shapes that appear from nowhere, swell, shrink and are gone. Two
pieces that do not touch can be one creature.
- *Its rule:* you see only the slice of it that is passing through our space, as a sheet of paper would
  see only rings of a hand pushed through it. You can touch it only while a piece is here, and it can
  touch you only then. A piece stays 2 to 6 seconds, in a rhythm people can learn (J).
- *It notices* only heavy things moving. Keep still, and swing a loaded crane as a lure.
- *It gets in* at a thin place: within 30 m of a makers' device or a tear (J). A shut door does not
  stop it, because it goes round by a way we cannot point to. So it is held to those 30 m, and is never
  in a home.
- *What works:* strike while a piece is here. Push a pole or a cable through a piece and it is pinned,
  like a page on a nail. Or find the part of it that is caught in the device, and free it.
- *Hostile?* Many do not know we are here.
- *It leaves* things turned into their own mirror image: a left boot comes back as a right boot, and
  mirror-image sugar still tastes sweet but does not feed you.

**Shared-mind: one mind in many bodies,** or a mind with no body, which works through machines.
- *Its rule:* what one of them sees, all of them know. The more that are linked, the cleverer it is.
  One that is cut off is simple and lost. There is no leader to fell.
- *It gets in* by doors nobody locked (it knows what a handle is for), in cargo, or as the bodiless
  sort, through the ship's network. The warning: small animals standing in a row, watching; or machines
  that all stop at the same moment.
- *What works:* shut doors between its bodies, or jam the link. Show one of them something false and it
  fools them all. Thin them out and it grows dull. Or talk: persuade one and you have persuaded all, so
  this is the easiest kind to make peace with.
- *Hostile?* It wants room, food, or somebody to talk to.
- It is not "the AIs". The ship's own AIs are on our side, and they notice this one first.

**Other-pace: living at another speed.** Two sorts.
- *The quick* live at about twice our pace (J), for seconds at a time. They run hot and must stop to
  cool. Something moving very slowly is furniture to them, so walk slowly and they pass you by. Hold a
  door until they overheat, or lay out food: they are always hungry.
- *The slow* live at about a thousandth of our pace (J): a column or a sheet of stone that crosses a
  hall in days. Nobody notices until someone compares today's picture with yesterday's. The slow one
  does not know we are here. Move the warmth it is growing towards, or leave it a message it has time to
  notice, such as one lamp left lit for a week. This is the one attack with a calendar instead of a
  clock, and it needs no fighters at all.
- Only the creature's pace changes, never the player's own time, or two players could not share a room.

**Pattern-like: a tune that spreads.** It has no body. It is a tune, a slow drift of colours or a shape
growing in frost, and it lives in whatever repeats it: speakers, drones, birds, crew who hum.
- *Its rule:* each copy makes others. If each makes more than one, it spreads. If each makes fewer than
  one, it fades, as an illness does.
- *It gets in* by radio, or in a recording or a piece of salvage somebody brought home (section 13). The
  warning: the same four notes in two different places.
- *What it does:* whatever carries it stops its work. Crew stand and hum. They come to no harm, and feel
  foolish afterwards.
- *What works:* switch off what repeats it, and shut the section until it fades. Play its opposite. Or
  finish it: some are somebody's message, and the right answer ends them.
- **It never works on the player.** It never takes control of your character, and nothing in the game is
  made to act on the real person: no flashing, no sound meant to unsettle a body. The tune can be turned
  off and shown in words.

**What is real and what is made up**

| Family | Real | Made up |
|---|---|---|
| Field-like | Glowing balls in storms are reported, and what is very likely one was recorded in 2012, with soil in its light. In computer models, dust in hot gas forms twisted strands that copy themselves. The rule is real: such gas cannot hold itself together by its own magnetism alone | One that lasts, moves where it wants and wants things |
| Slice-like | The geometry is exact: a ball passing through a sheet is a circle that grows and shrinks, and a glove turned through a fourth direction comes back as the other hand. Some theories let gravity, and only gravity, leak into extra dimensions, which is why this one feels weight. Experiments down to 0.05 mm have found no sign of any | An extra dimension big enough to live in |
| Shared-mind | A swarm of bees chooses a home by a kind of vote that works much as a brain's cells do | One awareness across many bodies, or a mind that moves between machines |
| Other-pace | Clocks really run at different rates: those on navigation satellites gain about 38 millionths of a second a day. Small, busy animals see faster flicker than large, slow ones. Some microbes deep under the sea floor may take a century to make new cells | A place or a creature whose pace differs enough to see |
| Pattern-like | Some misfolded proteins pass on their shape with no genes at all. Whale songs pass from one population to the next across an ocean. Whether a thing spreads or fades does turn on one new copy each | A tune that wants to be heard |

This table belongs on the game's planned page "What is made up in this game"
([game-setting-and-intro.md](game-setting-and-intro.md)).

**Rare, on purpose.** The same test was run with 144 parts for these five (section 12). Nothing got
stuck, and every one had at least two kinds of answer. But 100,000 seeds gave only 296 that look
different, against about 7,800 for the bodies. Their strangeness is in the rule, and a rule is new only
once. So about one attack in ten is one of these (J), and only after a server has met three ordinary
kinds. The other nine keep the variety.

**In data,** a family file has four more lines, and a family that leaves them out is an ordinary body:

```ron
here: InSlices(stay_s: (2.0, 6.0), within_m: 30.0),  // or Always, or OnlyInCopies
touched_by: [Blows, Pins],                           // or [Earthing, ItsCarrier], or []
minds: OneEach,                                      // or OneForAll
pace: 1.0,                                           // 2.0 is twice ours
```

So a person can make a sixth in Notepad out of the same four rules. On the network each costs no more
than a body: a slice is one entry in the list of section 7, and a pattern is one number for each section
of the ship.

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
following orders. Demon-like ones, and some of the other forms (2.8), come through the makers' own
devices.

### 3.2 The ways in, on the steel ship

The ship's own shape decides these. The rings turn once in 96 seconds to give weight, so their rim
moves at 151 m/s, and anything clinging to the outside hangs from it as if from a ceiling. An
attacker that lets go is 450 m away ten seconds later. The hull is 592 mm of steel, which no hand
weapon goes through. So nobody simply walks up and cuts a hole, and each real way in is a place
with its own defence.

| Way in | Why there | The warning | What holds it |
|---|---|---|---|
| The still disc: docks, hangars, the gateway | It does not turn, so it is the easy place to come alongside | Long: seen on approach | Turrets, fighter craft, dock doors |
| The hangar locks under the rings | Doors in the underside's floor, for craft that match the rim's speed. Nobody can force one: both doors lift inward, and the air holds a shut one with about 16,000 tonnes. They follow one of our own craft in | Long, then seconds | Do not work the lock while anything unknown is near, turrets handing the target round the rim. Once they are in the lock, keep the inner door shut and let no air in |
| The roof's glass | Panes, not armour; a fall of 54.5 m to the ground | The approach, then breaking glass | Crews on the roof walks, nets, lights. Only over shared ground: parks, squares, Main Street |
| The bow ring's glass front wall | Glass, facing open space at the train's open end; it moves at the rim's speed | Long | Shutters, turrets, the promenade cleared |
| Hidden in cargo or salvage, or as eggs | People bring it in themselves | None outside; signs inside: sounds, missing stores, a sick animal | Inspection, quarantine, trackers |
| A tear | Only near the gateway or a makers' device | Instruments and lights misbehave | Keep the device's hall clear and its doors shut |
| The ship's network | Machine-like kinds, and a mind with no body | Doors and drones do odd things | Unplug the section, start it again clean |
| Cables and antennas | Field-like kinds only | Lamps dim and brighten, radios hiss | Earthed cables, power off |
| A signal or a recording | Pattern-like kinds only | The same few notes in two places | Speakers off, the section shut until it fades |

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

These are times to thin air with nobody patching and nothing feeding the space. **How the ship really
answers a hole** is [ship-life-support.md](ship-life-support.md) section 13. Its sums are in the code
(`sealing.rs`). The operator decided its open points the same day, "I like your suggestions, let's go with that":
halls that stay open, a refuge at the foot of every home's lift, and spare air for each ring. So:

- **A holed hall is left open.** The ring's air comes down into it through flaps in the deck, so nobody
  has seconds to run. They walk 10 m from the hole, where the wind is a breeze, and the hole is patched.
  Shutting the hall airtight would thin the holed hangar in 8 seconds and bring the homes down (2.4).
- **Shutters across a hall are for intruders and smoke,** not for air. There is one every 228 m. It gives
  5 to 10 seconds of warning, then takes 20 to 40 to close. A person can shut it, crank it or weld it, and
  each has a small door in it. So the fight inside a hall is a fight for the next shutter and its small
  door. A shutter holds a species' breakers for about 3 minutes, and a welded one for 6 (J).
- **Airtight doors are for small rooms:** the craft locks, the refuges and the still disc. The disc is
  where a hole is truly dangerous, because its rooms are small and nothing feeds them.

Agartha's own air can be breathed, so a hole in the base lets in the storm and its grit, not a vacuum.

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
place in every mode, and sitting it out there costs nothing. The refuge at
the foot of each home's lift ([ship-life-support.md](ship-life-support.md) 13.4) is for storms and lost
air. It is not for hiding from attackers, because those who come from outside come up through that level.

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

### 4.1 On the fleet's ships nobody is reckless

His words: "We don't want humans doing anything reckless on the fleet ships". So a player or a crew
member never holes a fleet ship, and never fights another person outside a drill. **The Arena is a simulation,**
like a holodeck: anything can be fired and broken in it, and none of it is real to the ship
([ship-life-support.md](ship-life-support.md) 13.10). A hole
comes only from attackers, from debris, or from an accident, and an accident is a machine that failed or
a craft that lost control. It is never something a player set out to do.

**The Arena is no exception, because nothing in it is real.** It is a simulation in the town (his words, at
the top). Every weapon, charge, walker and craft works there, and it looks as bad as it would for real, or
softer if you choose. But a match has walls, air and wounds of its own, and they are gone when it ends
([ship-life-support.md](ship-life-support.md) 13.7). An invasion is the opposite: it is real, so what it
breaks stays broken until somebody mends it, and the hurt stay hurt until somebody treats them.

**It must not feel like an invisible wall,** which is a rule you walk into that nothing in the world
explains. So four things are always true:

1. **The reason is a real thing you can look at:** a lock on a fuse, a permit on a cutter.
2. **You are told before you try,** in words, on the thing itself.
3. **Something always happens.** A clang, a scuff, a lamp that stays green. Never nothing.
4. **The place where you can is named,** and it is near: the Arena, a job, the practice wreck.

| If you try to | What happens | Why, in the world | Where you can |
|---|---|---|---|
| Set off a breaching charge | It clamps on and shows a steady green SAFE: "It hears the ship. It will not arm here." | Its fuse has two locks. One opens only out of reach of the fleet's beacon. The other opens only once everybody in the crew has moved back. Real fuses have two separate safeties too, and one waits until the thing is well away. Charges are kept in one locked store on the still disc and handed out for a raid | The Arena, the practice wreck, a derelict |
| Cut the hull or a bulkhead | The cutter stays cold and shows the plate's mark: "Pressure wall. Needs a hull permit from Engineering." | Real yards inspect and sign a permit before anyone cuts. On a repair job the permit comes with the job. In an alarm it lights on any inner door, so nobody is left trapped | A job, the practice wreck, a derelict. In your own home, the builder |
| Hit a person | In Peaceful it lands and hurts nobody. In Combat it is real ([game-modes.md](game-modes.md) section 7; the operator, 2026-12-23: "accidents and friendly fire happens") | The world is Peaceful or Combat, and everybody there was told so before they joined | Combat, the Arena's simulation |
| Smash shared things | It thuds and leaves a scuff the crew wipe off next day. Cups and crates do break | Walls are steel, and shared glass is in layers | The practice wreck |
| Ram the ship with a craft | The dock takes the controls, brings you in and tells you so | A harbour pilot does the same | Open space, well away |
| Open the inner and outer doors of an airlock together | The second stays shut and its lamp shows why | One door at a time is what makes it an airlock | Nowhere |

- **During an attack nothing changes.** Charges still will not arm aboard. What the defenders have is
  doors, light, sound, hoses, foam, nets and hand weapons. Anything a defender breaks in a fight goes on
  the repair list and is nobody's fault.
- **On a server, the server decides,** so a changed copy of the game cannot get round it: it takes no
  record of damage to a fleet ship from a player.
- **In a solo game these are values in a text file,** `data/gameplay/aboard.ron`, like everything else a
  person may want to change.
- **Today** a blow can land only on a creature, and nothing but the builder makes a hole in a wall. So
  this must arrive with the first charge (13.8), not after it.

## 5. How people learn: drills

- **A drill is an attack with crew playing the raiders**, in bright tops with marker weapons. His
  comparison is fire drills and naval exercises. It is the only time the attackers are human, apart
  from arenas.
- **It runs on the same rules as the real thing**: the same warning, doors, jobs and lengths. A
  hit marks you out for a minute, and nothing breaks or is used up.
- **It can be any species.** The raiders act the part, so a crew can practise against a kind the
  server has met, or a code from a friend.
- **Anyone can call one** for their own home, crew or section. The ship holds one regularly, and
  joining is a choice.
- Drills train the same skills as the real work.
- **Fire, power and light, and an air leak** get drills of the same kind: [drills.md](drills.md). The fire drill is built.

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

**Peaceful or Combat** stands above both (2026-12-23; [game-modes.md](game-modes.md), section 7). Everything in this plan
about being hurt, dying, wreckage and holes is Combat's. In Peaceful the same attack comes with the same warning and the
same jobs, and:

- **a blow takes nothing.** Whoever has taken too many rests for half a minute, and attackers leave them alone meanwhile;
- **no attacker dies.** One that has had enough goes back the way it came. It leaves no body and no loot, so what a
  person learns from a kind comes from watching it and from what it drops while it is alive;
- **the air stays in.** Whatever a kind does to a wall is drawn and closes again.

**Comfort, separate from both.** These are your own even on a server:

- Leave out demon-like kinds, spider-like bodies, crawling swarms, things that appear from nowhere, or
  tunes that repeat. In a solo game they are never drawn. On a server you see a plain shape in their place, with the same size and moves.
- Blood off, which is the level to start with.
- No strobing lights unless you turn them on. Every alarm is in words, light and sound, so nobody
  needs to hear it or to see colour.

## 7. Servers and budgets

All of these are targets for waves of hundreds. What rung 5 measured with the six attackers that can come today is in
section 10, 5c.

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

- New enemies are never human, except in drills and in the Arena's simulation.
- No player or crew member holes a fleet ship or fights a person aboard, outside a drill.
- The Arena is a simulation. Nothing in a match reaches a person, a home, the ship or its air. An invasion is real.
- Nobody raids a station that somebody lives in.
- No kind is an enemy for what it is. It is an enemy for what it is doing.
- Every species has at least two kinds of answer.
- No looks, names or sounds from other people's games, films or books.
- Nothing about an attack reaches outside the game: no real files, messages, account or devices.
- No AI model is needed. Attackers decide by rules in data.
- The game says plainly that an attack is coming, and how to have fewer.

**Needed from other plans**

- **The ship's sealing layers,** planned in [ship-life-support.md](ship-life-support.md) section 13. Holes,
  parts and the deck's flaps are in the code since 2026-12-22, and nothing is drawn yet. Its 13.7 answers what this
  plan asked:
  - shutters close on smoke, on an alarm or by hand. The deck's flaps open by themselves. The refuges'
    and the disc's doors are shut by people, or are already shut;
  - a space with nothing feeding it has thin air (70 kPa) after 0.0031 x its volume / the hole, and air
    that clouds thinking (37.6 kPa) after 0.0083 x, in seconds, m3 and m2;
  - a part's state is 8 bytes, sent when it changes: which part, open, shut, held or lost, who may open
    it, the hole and the pressure;
  - people get out by the small door in every shutter and by the protected stairs;
  - nobody has to be anywhere in the first 8 seconds, because the hall stays open.
- **Holes, doors and the air in each room,** as data: rungs 1 and 2 of
  [ship-life-support.md](ship-life-support.md) 13.9, one code for the fleet's ships, the derelicts and the
  Arena. What this plan needs from it, told to that lane 2026-12-22:
  - a hole says who made it, and on a fleet ship it refuses a person, whatever cause is written;
  - a door says how far open it is, and whether it works, is stuck, welded or broken;
  - a hull says what is outside it, because outside the base there is air;
  - a room's air is a list of gases, and a room has its narrowest cross-section, for the wind in a corridor;
  - a match in the Arena is a hull of its own that is never saved.

  A section held or lost, how long a door withstands breakers, and where on the wall a hole is stay here.

  Built 2026-12-22, checked against the code (`sealing.rs`): all of it but the list of gases. Air is oxygen, carbon
  dioxide and the rest, and smoke joins it with whatever makes smoke. A match is a hull of its own under another name.
  Three things to plan around: two rooms at the same pressure do not mix their air; a narrow place gives the
  wind there but does not slow the flow, so a real bottleneck is an opening between two rooms; and the ship's
  own halls have no doors in that data until the shutters are built, so derelicts, bases and the Arena go first.
- **Damage and repair** as records: [ship-geometry.md](ship-geometry.md) section 6.
- **Walls and doors that bodies respect:** [crowd-navigation.md](crowd-navigation.md) rung 1 is
  built, for people. Attackers use the same since rung 1 (2026-12-22).
- **Weapons that reach, and hit places:** [loadouts.md](loadouts.md) rungs 7 and 8.
- **Arenas first.** The operator put player arenas before this kind of fighting, to get combat and
  gear right. Rungs 1 to 5 below use what combat can do today and need not wait. Rung 6, where
  species start to fight differently, does.

## 10. The rungs

Each works by itself and is checked before the next. The first five use one attacker kind.

**Built so far: rungs 1 to 3 (2026-12-22), rungs 4 and 5 (2026-12-23).** How they work is
[creatures-and-combat.md](creatures-and-combat.md) sections 2.4 and 2.7 to 2.19.

**Rung 2, the first attack.** Something came aboard in a crate of salvage in the mall's service yard.
Ten minutes after the first noises, hive drones come out, cross the yard to the provisions market's
goods door, break it, go in after the food and leave the way they came. It runs in your own world only,
by itself, and nobody has to go. When it comes, how strong and how long are
`data/attacks/schedule.ron`; where is `data/attacks/ways_in.ron`. What it leaves for later:

- **The market holds no goods in the game yet**, so nothing is counted as lost. The tenth of 3.4 waits
  for a stock to take it from.
- **The crate stays whole** when they come out from behind it.
- **The crew mend the door** an hour of play later. Since rung 3a a person can do it sooner.
- **No crew stand guard**, so an attack is sized by you alone, and one with you off the ship is over at
  once: the crew dealt with it.

**Rung 3, in three parts** (designed 2026-12-22 from what the game had: no way to mend a door, no way to
treat anybody but yourself, no pay for an attack, and no crew at all in your own world, because crew come
only from a server). Each part is finished and checked before the next.

*3a. The door, and thanks (built 2026-12-22).* A job is a row of `data/attacks/jobs.ron`: when it can be done, how long it
takes, what it does, what it teaches and what it pays.

- **One press starts it.** Stand at the inside of the door, press the Use key, and the work goes on by
  itself until it is done. Press again or step away and it stops. Nobody has to hold a key down.
- **Brace it** from the warning until the door gives. Each brace takes 10 seconds to set and stands 120, up
  to eight at once (J). The braces take the blows first, and the door only when they are worn through, so one
  set on a door that is already damaged counts at once. One hive drone does 4.5 a second, so a person who keeps bracing
  holds the door against three or four of them until they give up.
- **Mend it** once it is broken. Forgiving: one patch. Realistic: clean the edges to bright metal, fit a
  plate and brace it, weld it a short run at a time, then test it. Each step says why it is done. The work
  is at the edge of the frame the door shuts against, which is what gave, and the plate is there to see. The
  crew's own hour goes on meanwhile, so it is mended either way.
- **The ship supplies the plate and the rods.** It is the ship's door. Nothing is counted out of a store,
  because the ship keeps no count of its own stores in your own world yet.
- **Everybody who helped is thanked and paid the same** when it is over, 25 CR (J), whether they set braces
  or stopped attackers. Going home pays nothing and costs nothing. Mending pays 15 CR (J).
- **Settings > Gameplay > Fighting** starts here (section 6): Forgiving or Realistic. For now it decides
  only how a door is mended, and it says so.

*3b. The hurt (built 2026-12-22).* If they get in, some of the crew who were at the door are hurt: one for each
attacker that got to it, three at the most (J). If the door holds, nobody is. They sit at a table in the
mall's food hall, a short walk from the door, each with a ring that says what is wrong.

- **Treating one is the same kind of job** at a person instead of a door: stand by them, face them, press the
  Use key once. Forgiving: one go of first aid. Realistic: each kind of hurt in its own steps, with the
  reason for each. It pays 5 CR a person (J) and trains first aid.
- **Three kinds:** bleeding (press, bandage over the pad, keep warm), a bite (wash, cover) and an arm that may
  be broken (keep still, splint where it lies, check the fingers). What each step says comes from the
  first-aid guides in the Library, which name their sources, because somebody may do in life what they
  learned here.
- **Who cannot wait goes first.** The ship's medics see to them one after another, 15 minutes of play each
  (J), whoever is bleeding first. So all of them are seen to within the hour, whether you help or not, and
  nobody dies of the wait.
- **They are the crew of `data/npc/crew.ron`**, there in your own world because the attack brought them, and
  gone once they are well and you are not near. The robot is never hurt.
- **What it leaves for later:** they sit even when the guide would have them lie flat, because there is
  nowhere to lie but a bed; nobody looks hurt yet beyond the ring and the words; you do not use up a
  bandage of your own; and they do not talk.

*3c. The drill (built 2026-12-22).* The same row, with crew in bright tops as the raiders. Nothing has to be put
back when it ends, because nothing is ever harmed: that is simpler than a copy of the world, and it cannot
go wrong half way.

- **A blow marks somebody out**, and does nothing else. You are out for a minute (J): the raiders leave you
  alone, and you can do nothing at the door, but you can still help the hurt. A raider who is hit walks back
  out, and the drill is over when all of them are out.
- **The door gives and is whole again.** What it stands is the drill's own number, and no drill is held at a
  door that is really broken.
- **Crew play the hurt**, so treating them can be practised too, and somebody you have begun on stays until you
  have finished, though the drill is over. A drill pays nothing. It trains the same
  skills as the real work.
- **The clock to the next real attack stands still** while a drill is on.
- **How often the ship holds one** is a setting of its own, Drills, since the fire drill: the first after two hours played, then one about every 8 to
  14 (J), a fire and an attack in turn ([drills.md](drills.md) section 7). A new character's first real attack never comes before a drill of one.
  With **Drills only** nothing real comes.
- **Anyone can call one**: Settings > Gameplay > Drills > Hold an attack drill now. Its warning is a minute long, not
  ten, so nobody waits long for practice they asked for.
- **What it leaves for later:** the raiders carry no marker weapons and move as fast as the kind they play;
  nobody can choose which kind; it is held only where a real attack can come, so not at your home or section;
  and mending the door cannot be practised, because the door is whole when the drill ends.

**Rung 4, the yard gun, in three parts** (designed 2026-12-23). It guards the mall's service yard, the one way
in there is so far. Each part is finished and checked before the next.

*4a. It guards while it has power (built 2026-12-23).* A gun on a mount that turns two ways hangs high on the yard's end wall and looks
down its whole length, so whatever goes for the goods door crosses its view.

- **It is off until somebody switches it on.** Between attacks the ship keeps it off and locked. From the first
  warning its cabinet, on the market's side of the wall, can be switched on: one press, a few seconds (J). It is a job
  like bracing the door, so whoever does it has helped and is thanked for it. It goes off again when the attack is over.
- **It is one of the ship's machines**, on the ship's own supply, and draws more while it tracks and fires. With no
  power it stops where it is and fires nothing. The lamp on it says which: green when it guards, dark when it cannot.
- **It fires at attackers only,** the one nearest the door that it can see. It knows the badge of everybody
  in the fleet, and it never fires at a person, a crew member or an animal (4.2). A wall or a shut door stops its fire.
- **Its rounds break up on hard surfaces,** a real kind made for places like ships, where a round that goes
  through a wall or glances off steel is worse than a miss. So it cannot hole anything.
- **It takes time.** It has to turn, settle, and fire several rounds for each of them, so it thins a wave rather
  than ending it, and bracing the door buys it time. Its numbers are `data/attacks/guns.ron`.
- **In a drill it fires paint.** A raider who is hit is out.
- **It does not make attacks bigger.** Their size is settled when the warning starts, from the people (3.1), and
  nobody has switched it on by then.

*4b. Aimed by a person (built 2026-12-23).* Real ones are worked from a screen and a hand control some way off, which is
what the cabinet has. Press the Use key at it once the gun is on, and you see through its camera: look around to turn
it, and press the key you strike with to fire. Press Use again, or walk away, and it goes back to guarding by itself.

- **By hand it fires more than twice as often** (J), and where it points is up to you. It turns no faster, so you still
  have to lead it.
- **By itself it never fires through one of ours.** With a person or an animal in its line it holds its fire, and says
  so. By hand it stops for nobody: a round hits whoever is in its way, and whether that hurts them is Peaceful's or
  Combat's to say (game-modes.md, 7.5).
- **Your body stays at the cabinet,** looking the way it did, and can be hurt there.
- **Hitting somebody with it teaches gunnery.**

*4c. Looked after (built 2026-12-23).* Only with Settings > Gameplay > Fighting on Realistic (section 6). On Forgiving it
runs while it has power, and that is all. The work is done at its cabinet like switching it on, with the reason for
each step, and whoever does it is thanked.

- **It holds 60 rounds** (J). With a third of them left or fewer it can be loaded again; empty, it stops. The card counts them.
- **It gets too hot** after 45 rounds in one go (J), and then it rests for half a minute. By itself it is
  empty before that. By hand, held on without a pause, it is not, so short bursts pay.
- **It jams** after about 70 rounds (J), sooner or later than that by chance. Clearing it is three steps: switch it off,
  lock it and try it; take the stuck round out; and switch it on again with hands and tools out of the way.
- **Always full, cold and clean when it is switched on:** the crew see to it between attacks.

*What it leaves for later:* cutting its cable and feeding it another way, which waits for a kind that goes for
cables (rung 8); more than one gun; and building one yourself.

**Rung 5, on a server, in four parts** (designed 2026-12-23 from what the server has). A server keeps the clock, the
food stores and the crew's errands, and passes on where people are. It has no creatures, no health, no hits and no doors:
each computer keeps its own. Each part is finished and checked before the next, and with no attack on, none
of them costs anything.

*The one idea:* the server runs the same code your own world does (`AttackSystem` and `AISystem`, which already
compile into it), in a small world of its own that is there only while an attack is on or something it broke is still
broken. It has its own thread and its own lock, so a fight never holds up the server's clock or the chat. Your
computer then stops running attacks of its own and fills the same `Attacks` from what the server says, so the card,
the alarm, the braces and the gun work as they do now. An attack is not written twice.

*5a. One attack for everybody (built 2026-12-23).* The server decides when, how big, which step it is in, the door, its
braces, the gun and the hurt. It sends that record whole, under 300 bytes, when somebody joins, at once when it goes into
another step, and once a second while a number in it moves. A clock that only runs down is never sent: every game runs it.
What happened (one is coming, somebody was hurt, it is over) is sent once as news, and each game puts it into its own
person's language.

- **Work is asked for:** "I am at this door and start on a brace." The server looks where that person stands, then
  and all the while, and does the work as time goes by. Two people can brace one door; anything else is one person's
  at a time. Each has their own work, is marked out of a drill by themselves, and is thanked for what they did.
- **It starts only when enough people are on:** `enough_on` in data/attacks/schedule.ron, 2 (J), and its clock runs only
  then. At 0 none comes by itself. The server's owner can start one, or call a drill, whenever there is somebody (Admin).
- **Sized from everybody who is on.** Each counts as a healthy person with bare hands, whatever they carry, until the
  server knows what they have ([loadouts.md](loadouts.md) section 11).
- **A restart ends it as a retreat** (section 8): a door they had forced stays broken until it is mended, and a drill
  leaves nothing.
- *Checked by:* two games on one server show the same step, door and clock at every tenth of a second from the
  warning to the end, and somebody who comes in half way shows the same.

*5b. The attackers walk on the server (built 2026-12-23).* It keeps the walls, floors, furniture and doors of the place that is attacked, read from
the ship it already loads, and where everybody's feet are. A door that is not held opens there by the same rule as
in the game.

- **In the ship's metres.** Your own game counts from your home and each home is somewhere else, so whatever is sent
  is counted from the attacked place's own corner.
- **The grid waits.** Every creature looks at every other one, which is nothing with the six that can come today. It has to be
  there before a wave is bigger than that (section 7).
- *Checked by:* four attackers with nobody near take as long over every step on a server as in your own world, and it ends
  the same way. The walls, doors and furniture round the door are the same for both.

*5c. Where they are, in the short form (built 2026-12-23).* Twelve bytes a body: which one, where (three numbers, to the
centimetre), which way it faces, what it is doing, how hurt it is and how fast it goes. They go straight to each person near, not
through the one channel that carries the chat, with the server's time on each batch. The nearest 30 go ten times a second and
the rest twice, to people within 250 m (section 7).

- **Drawn a moment late, by the server's clock,** as other people are: 150 ms, so that a word that is held up a little
  does not show. It is always somewhere the attacker really was, never a guess.
- **A slower line sees it a little later.** Two people see the same attacker as far apart as it goes in the difference between
  their lines: with 20 and 180 ms, 1.1 m at most when it runs at full speed. The plan had promised half a metre
  for that, which holds only at a walk. It does not decide a fight, because each is judged by what they saw (5d).
- **Nothing that has to arrive goes this way.** Whoever falls behind is sent the newest and never the ones between.
- *Checked by:* two games with those lines draw all six on the way they went, smoothly, from the crate to the door. Measured:
  about 740 bytes a second for each person with six about, and 0.07 ms for a step of the server's. The one step in which
  they come out and look for their way takes 7 ms, on the attack's own thread.

*5d. Hits are asked for and judged (built 2026-12-23).* You say whom you struck, with what and when. The server checks that
you were near enough, that you are not swinging faster than you can, and that no wall was between, at the moment you saw,
up to 0.4 s back: the 150 ms, and a line of 125 ms each way. The damage comes from the server's own copy
of the weapon's row, not from what you say.

- **A blow on you** is the server's to decide too. What your armour stops and what health you have left stay on your own
  computer for now, as they are today for everything else. So on an open server somebody could cheat about their
  own hurt. They could also say that they hold a better weapon than they do, or know an ability they do not. Health and
  gear kept by the server are [loadouts.md](loadouts.md) section 11's work.
- **Whoever strikes the last blow has what it carried,** and everybody who struck one that went down is thanked for it.
- **They leave the dead alone.** Your game says when you have died, and when you are up again.
- **The gun by hand** works there too, for one person at a time. Whoever comes to it after them is told that somebody has it.
- *Checked by:* a blow from too far, through a wall or too soon does nothing; two people hitting one attacker both count;
  and somebody with a line of 180 ms fights two of them while somebody else watches, and both see the same.

**Rung 6, species from parts, in four parts** (designed 2026-12-23 from what a creature can do in the game today). One
family, animal-like. Each part is finished and checked before the next.

*The one idea:* **a part is added only when what it says is true in the game.** A row that says "it climbs" goes into the
files together with the climbing, never before. So the first files hold fewer parts than section 2.1's examples, a sheet
never promises what play does not do, and the check for two kinds of answer (2.4) counts only answers a person can
really use that day. Every later rung adds the parts it makes true.

*6a. The maker and its files* (built 2026-12-23, `crates/humanity-systems/src/species.rs`; not seen in the game yet).
`data/species/` as in 2.1 to 2.6, and the code that reads them, checks them and draws a species from a seed. It is on the card, on the Cheats page and in both kinds of world. A row of `data/attacks/schedule.ron` names a family where it names one species now, so each attack
brings its own kind, never one like the last five, and always one that could get in if nobody did anything. A creature of `data/creatures.csv` can still be named there.

- **The first parts:** five worlds it can come from; a low body on two, three or many pairs of legs; five skins; walking
  and running; breathing easily or not for long; bite, claws and ram (a sting waits until a sourced first-aid guide says
  what to do about one, since the hurt are treated as real hurts are); the ways of deciding that differ in play today (how far off one turns on you,
  and how many of them have to fall before the rest give up); and wanting food, water or a nest.
- **What a skin does is real:** it stops a share of each of the game's five kinds of damage and lets another through more
  easily, in the same numbers as a person's own armour, and it tells a blade from a hammer from a point. So what you strike
  with matters, for the first time, and the words of each blow say when it was the right thing or the wrong one.
- **Its sheet travels, not its seed** (2.5). It is saved with the attack, so a game that was closed half way goes on with the
  same kind, and a server sends it once with the news that one is coming.
- **It looks like today's box figure,** in its own size, colours and number of legs, until 6b.
- **For whoever makes parts:** the Cheats page draws a species from a code and puts one in front of you, and shows its whole
  sheet. `just validate-data` draws thousands.
- *Checked by:* 100,000 seeds, none stuck, every one with two kinds of answer that work. The same seed gives the same sheet
  on Windows and on Linux, to the last digit: one test, run on both. A part written into a file while the game
  runs is in the next species drawn. No two in a row look alike (2.3).

*6b. The body.* One body plan, properly modelled: the low body on pairs of legs, which all three of 6a's bodies are. The body is grown
round a skeleton that the sheet gives, as one mesh for each species, so it has no seams at any number of legs; skull, jaw, eyes,
teeth, claws and plates are made parts that sit on sockets. Legs place themselves: each foot stays where it was put until its
turn comes, then steps to where the body is going, on whatever ground is there. The order of the steps and how long a
foot stays down come from published measurements of animals, by speed and size. The same skinning on the graphics card that
draws people draws these. How, with the numbers and where they come from:
[the research of 2026-12-23](../reference/research/2026-12-23-creature-bodies/README.md). In this order:

1. **Legs and speeds that fit each other** (built 2026-12-23, with 6a). A leg's length follows from the weight, as measured on
   mammals: all of it on four legs, 0.8 of it on six low ones, 0.6 on many. Nothing goes faster than its legs can carry it: 5.9 m/s
   for a prowler of 60 kg and 2.7 for a crawler of 35. One that only walks can be outrun at every walking pace. *Checked by:* over 100,000 seeds a
   foot is never down for less of the time than an animal's is.
2. **One prowler with a bare hide,** grown and drawn like the people (written 2026-12-23: `crates/humanity-animation/src/grown/`,
   `src/engine/creature_bodies.rs`; the crawler and the hundredleg have plans too, `data/species/bodies/`). The boxes stand in until a species'
   body is grown, and on a computer that draws people as boxes. *Checked by:* its volume fits its weight, it has no holes, and a
   picture shows one animal with no edges at its joints.
3. **Steps,** for all three bodies (written 2026-12-23: `grown/steps.rs`). *Checked by:* no foot slides more than a centimetre while it bears weight, over every size and
   speed the files can make.
4. **Weight:** it eases into a turn and a run, gives when it is struck, and falls as a body falls (written 2026-12-23, in
   `grown/steps.rs`: it leans into a turn, noses up as it sets off, gallops from the speed where an animal of its weight does, and
   comes down on its side, or a low wide one on its belly, as fast as a thing falls).
5. **The other four skins, and less detail further off** (written 2026-12-23: `grown/skin/`, `data/species/skins/`). Nobody draws
   a skin. It is painted onto the body once it is grown, from patterns that its file lays over each other: folds, cells, scales, warts,
   lumps, blotches, short hair. Each is worked out from where a spot is on the body, never on the picture, so the cuts in that
   picture do not show. Plates of horn and tufts of fur are shapes of their own, so one sees them in the outline: where plates lie is
   in the body's plan. Every body is grown twice. From 40 times its own size on (16 m for one of 60 kg) it has a third of the
   points and a picture of 256 texels instead of 1,024. *Checked by:* somebody who was not told names each skin from a picture at 8 m,
   and thirty of them near you fit section 7's share of a frame.

**Whose patents are near it** was read on 2026-12-23: [none is used by this plan](../reference/findings/2026-12-23-creature-patents.md), as far as an
AI could tell from the United States' own. To keep it so: steps are worked out from the creature's own weight and legs, never scaled from
a reference creature; no diagram of it is drawn to animate by; and if players can ever share species they made, the list others see is not
chosen by what they already have.

*6c. Answers in play.* What it senses with, what it dreads and what it wants begin to matter. In four steps, each checked before
the next (designed in full and written 2026-12-23, `ai/senses.rs`, `attack_scares.rs`, `attack_gifts.rs` and `attack_notes.rs` in
`crates/humanity-systems/src/`; not seen in the game yet; the numbers are J):

1. **Senses.** One more list, `senses`. A part of it says how far round it notices somebody (all round, or only in front), whether a wall
   stops that, and how much further or less far by how fast they move: one line of numbers, so a new sense is a few lines in
   Notepad. The first three:
   - *Eyes:* only what is in front of it, and nothing through a wall. Come from behind.
   - *Ears:* all round. Somebody who walks is noticed from the row's usual 8 m, somebody who runs from 20 m, and somebody who
     stands still from little more than 1 m. Crouching helps because it is slower; there is no rule for it.
   - *The ground:* the same as ears, but through walls and shut doors too, and somebody who stands quite still is not there at all.

   Whoever strikes one is noticed, whatever it senses with. Once it has noticed somebody it goes for them for a few seconds after
   it has lost them, so nobody can flicker in and out of its notice. How fast a person moves is worked out from where they are, so a server
   needs nothing new sent. *Seeing less in the dark waits* until the game can say how light a spot is.
2. **Dreads.** One more list: a horn, a floodlight, a spray of water, or nothing we have. All three stand in the yard over the
   goods door, each with its own switch on the wall inside, a press like the gun's. They share one supply, so **one of them runs at a time**, for 30 s, and then
   that one rests for 45 s. Whatever dreads it keeps out of its reach while it runs, and each time a kind is driven off costs it heart: the third time it has
   had enough and goes. On a kind that does not dread it, it does nothing, but for one thing that is true of any horn: nobody's steps are heard
   while it sounds. So who knows the kind presses once, and who does not loses a minute of the door for each wrong guess.
3. **Wants.** Food, or a jerrycan of water, put down on a marked spot in the yard, 12 m from the door, draws off the ones who came for it. Each
   takes one and goes. It comes out of what a person carries, and is eaten: this costs something. When all of them went like that the attack
   is over, the door is whole, and the thanks are the same as for a fight. One that came to nest wants neither.
4. **What is known of it, and kinds that come back.** Each part says when people learn of it: at first sight (body, skin, how
   it moves), when it is struck, when it turns on somebody, when something drives it off, when it takes what it was given. What is known is on the attack's
   card and stays with the ship, and on a server it is everybody's. About half of the attacks are then by a kind that was here before (2.3), never the
   same twice in a row, or nobody could use what they learnt. Fighting on Forgiving shows the answers from the start (section 6).

- **More ways of deciding:** one that is led (the largest of them, twice as heavy as the others and so larger to look at, whose fall ends it),
  beside the pack and the wary.
- *Checked by:* one attack is won in each of the four kinds of way, and somebody who read the notes does better than
  somebody who did not: a test plays both, and compares what is left of the door.

*6d. Its voice and its names* (written 2026-12-23: `src/engine/creature_voices.rs`, `data/species/parts/voice.ron`; not heard in the game yet).
A few calls for the family, made by us and shifted by size, that say what it is about to do.

- **Three voices:** one growls, one hisses, one clicks. Each has five calls: it has found somebody (rises), it is about to strike
  (short and rough), it is hurt, it goes home (falls), it dies. `scripts/make-hit-sounds.js` works them out from numbers.
- **The heavier, the deeper.** One recording is played slower for a heavy one and faster for a light one, by its mass to the power
  -0.36: the best pitch for an animal to be heard far off goes with its mass to the power -0.4, and the notes of its throat with -0.33
  ([Fletcher 2004](https://www.phys.unsw.edu.au/music/people/publications/Fletcher2004.pdf)). The one that leads a pack is the deepest of them.
- **No blow comes without a warning.** One draws back for 0.45 s before every blow, the first too: it calls and leans back, so whoever
  cannot hear it sees it, and whoever steps out of its reach by then is not hit. On a server that is sent with where it is.
- **Not a wall of noise.** Three calls at once at the most, the nearest, and those that are about to strike before any other.
- **Two names.** What the crew call it by its looks ("plated prowler"), and, once one has turned on somebody, a name after its call: two or
  three syllables that go with the voice ("Grorum", "Shefir", "Chatok"). The syllables are chosen so that no two or three make a rude word, a
  brand or somebody else's creature, and a test reads every name there can be. So no list of forbidden words is read in play.

**Rung 7, sections held and lost, in three parts** (designed 2026-12-23 from what the mall and an attack are in the game
today; every number is J). 7a and 7b are written and not seen in the game yet; 7c waits for the ship's shutters. One section first: the provisions market, 24 by 37 m, behind the goods door. It has two
doors to the walk and windows along it, so whoever passes can see who is in there. Today whatever gets in leaves by itself
within minutes, one that came to nest too.

*7a. Some stay* (written 2026-12-23: `attack_held.rs`, the `section` of a way in `data/attacks/ways_in.ron`).

- **Who:** only a kind that came for somewhere to nest. The others go on taking what they came for and leaving, so most attacks end
  as they do today.
- **When it is lost:** their time inside is up, some of them are in there, and nobody of ours is. While somebody stands in the market
  it is still being fought for, and it is not lost.
- **What that is:** the market's doors to the walk shut and stay shut to people passing, with a red lamp over each. Its lamps go out,
  and its trading posts say why they are closed. They settle round the middle and build three nests there. The card on the HUD
  goes; a line on the map and the ring over the door stay, for whoever wants to do something about it. No other attack comes meanwhile.
- **What it never is:** a home, a way anybody needs, or somebody's things. The street, the walk, the shops and the food hall go on as before.
- **Taking it back, whenever anybody likes:** the Use key opens a door, and they are as they were in the yard: they notice people in
  their own way and dread what they dread. Two of the three scares get a second place, inside. When the last one is down or gone, the market is ours.
- **If nobody does, the crew do,** after two hours played. That earns nobody anything and costs nobody anything.
- **Then the clean-up:** each nest is one job at Forgiving (12 s of holding the key), and at Realistic the steps a person would take: gloves on,
  soak it and wait, bag it, wash the floor, take the gloves off and wash your hands. They are the steps for mouse nests and
  droppings ([CDC](https://www.cdc.gov/healthy-pets/rodent-control/clean-up.html)): wet first, never swept or vacuumed dry, or what is in it is
  in the air. The lamps come back with the last one, or when the crew have cleaned it: 20 minutes a nest.
- *Checked by:* a kind that nests holds the market and one that is hungry does not; somebody standing in it keeps it from being lost; it is taken back
  by a fight and by a scare; a game closed and opened again finds it as it was; and a player who stayed at home finds nothing of theirs
  changed.

*7b. The crew hold it* (written 2026-12-23: `attack_watch.rs`, the `watch` of a way in `data/attacks/ways_in.ron`). Until then only the person
playing was counted, so an attack far from them always got in, unless the gun stopped it.

- **A watch behind the door:** four of the crew inside the goods door, day and night, each by name, as a row of data: where they stand, what they
  can take and how hard they strike. They are a number until somebody is within 60 m or there is an attack at their door, and then they are
  people in the world, who cost nothing while they stand.
- **They set a brace** by the time the attackers come out, and fight whatever gets in. They keep to the market: nobody runs out after
  anything. While one of them is on their feet in there it is not lost.
- **Whoever can fight no more walks out** to the seats in the food hall, and nobody goes for them on the way. There they are one of the hurt, for a
  person to see to or for the medics, and once they are well they are at their post again. Where every seat is taken they are back after an
  hour. Until then the watch is smaller, and the card says how many stand there. None is hurt for good.
- **The attack is sized against the watch and the people there,** or a watch would make every attack an easy one.
- **It is always fought out as bodies.** The plan was to work it out as groups when nobody sees it (3.7). A handful of guards costs what the
  handful of attackers does, who were always bodies, and one way of reckoning cannot disagree with another. Groups wait until so many
  fight in so many places at once that it matters, which is the base (rung 9).
- **In your own world nobody thanks you for what the watch did:** only for those that you struck yourself, or that no guard touched.
- **In a drill they stand aside.** It is for whoever plays it.
- **On a server** the server says who stands, and once the attackers are out, where each of them is, in the same 12 bytes as an attacker. While
  nothing is on, each game puts them at their posts by itself and nothing is sent.
- *Left out:* the change of the watch by the hour, which belongs with the crew's own days; and anything in their hands, since they strike as a
  person with a baton would but hold none yet.
- *Checked by:* tests with the shipped watch against 24 shipped kinds and nobody else there: on Few they hold more often than on Normal, and
  most of the time; whoever is out of the fight is not counted; a room with one of them in it is not lost; and in a drill none of
  them moves.

*7c. One section after another* (not built: it needs the shutters). The walk, the food hall and the hall under the mall. Those have no doors that could hold, until the ship's
shutters stand in the world ([ship-life-support.md](ship-life-support.md) 13.9, rung 5). Then they go on to the next section when one is theirs, a
shutter holds them for about 3 minutes and a welded one for 6 (3.3), and holding the next one is the fight. A part's state is
sent as the 8 bytes that section 9 names.

**Rung 8 comes in six steps** (planned 2026-12-23; 8a to 8e built the same day). The machine-like family goes first, and of it the attack with nobody
in it, because that is the one won without a weapon, and because the machines that come later use it.

*8a. The network* (built 2026-12-23). Something gets into the controls of the provisions market. Nothing comes through a door, and nobody is hurt.

- **One cabinet, one part of the ship.** The market's doors and lamps, and the horn over its goods door, hang on one cabinet on
  the arcade, beside the market's own door, so it can be reached whatever the doors do. It is a real machine in the ship's
  data, with a cable to the rest of the ship and, on a hook on its face, the clean copy: a card that is plugged into nothing until it is needed.
- **What people notice:** a door that opens with nobody near it. Then more: doors open and shut, lamps go down and come up again, the horn sounds by
  itself. Each of those is a row of data with how often it happens, and each really happens in the world. Lamps change
  slowly, a second or more each way, so none of it can flash.
- **It never locks anybody in.** Any door it shuts gives way to whoever stands at it for a moment and a half, as a ship's door has to, and it shuts none within 3 m of a person. The guard gun is not on it: what can fire has a switch
  of its own that no cable reaches. It never touches a home. And it is in the game's world only (3.2): never the
  player's own computer, files, messages or account.
- **What a person does,** at the cabinet, in this order, which is the order in life:
  1. **Unplug the cable.** From then on it cannot go further, and it can do nothing to the doors: they are opened by hand, and the lamps burn low.
  2. **Start it again from the clean copy.** The lamps come back one after another as each part of it is up.
  3. **Plug the cable in again.**

  On Realistic there are two more: check the copy before using it, by comparing the number on its seal with the one in the book, and change who is allowed
  in before the cable goes back. Plugged in before it was started clean, it is in there again, and a notice says why; on Forgiving the
  cable cannot go back too soon.
- **What is at stake:** the market is out of use for as long as it lasts. If nobody comes, the
  crew pull the cable themselves after a quarter of an hour: the market stays dark for an hour, and then it is clean. So it always ends, and what nobody did costs an hour of one
  shop.
- **Done early it is nearly nothing.** The cable can be pulled while it is only one door, and the tills are not even closed yet.
- **On a server** it is sent when something about it changes: the step it is at and what it is doing. The clocks are not sent, and there are no bodies to send.
- **Left for later:** the cold cases, the floodlight and the spray, which need a machine's power to be switched from the attack; and a second cabinet, once
  this one has been played.
- *How we know it works:* a person who has never held a weapon ends it from the first sign to the last step and is thanked; nobody can be shut in by it,
  tried at every door at every moment of it; plugged in too early, it comes back; a drill leaves everything as it was; and with nobody there it ends by
  itself within its longest time.

*8b. One machine that walks* (built 2026-12-23). The family itself: one more file, `data/species/families/machine_like.ron`, with lists of parts of its own
(`data/species/parts/machine_*.ron`), and one new body, built hard: a hull on four beams, with flat plates, edges worn bright, bolts, and joints that show.
What is true of it, each a part with an answer:

- **It runs on what is in its cells.** Four on its back glow, and go dark one after another as they empty. They last nine minutes in one kind and five in another,
  counted from when it is out of its crate. In the last quarter it is slow, and with the last cell dark it goes home. So a door that holds is an answer by
  itself. The attack's card says how many still glow, for whoever cannot see them.
- **Some are here for more.** Any battery you can carry on the third mark in the yard, and each takes one and goes.
- **Some follow orders.** One of them has a mast on its back and carries them. When that one falls, the rest go home. Others have each their own orders, or count
  what they have lost, or do one task and hardly look round.
- **It sees where its lamps point,** and nothing beside them; or it listens, and then the horn is too much for it.
- **Plate stops a blade.** A point goes in at the joints, and a heavy hammer does it too. Fired tiles shatter; an open frame breaks. Water from the spray gets into the joints of
  some, and drives them off.
- **What strikes it rings, and throws sparks instead of dust.** It hums, and the hum tells what it is about to do, as the animals' calls do.
- **Left out:** that somebody with a lamp lit is seen from far off. Nobody can carry a lit lamp in the game yet; that part is added when they can.
- *How we know it works:* the same checks as for the animals (100,000 seeds, two answers each), a person who was not told says "a machine" from a picture at
  8 m, and one attack by them is ended with power packs alone.

*8c. Both at once* (built 2026-12-23). The machines come to the goods door while the network opens it for them. Braces hold a door whatever its controls say, so
there are two jobs in two places: somebody at the door, and somebody at the cabinet.

- **The first sign is the door itself,** standing open with nobody near it, and a hum from the yard. The card says that it is held open for them, and where
  the cable is; a second ring marks the cabinet.
- **Pull the cable and it shuts.** Then they have to break it, as in any attack. The horn, the gun and the marks in the yard work as ever.
- **Brace it and it is shut too,** for as long as the braces hold. Then it opens for them, and the door is not broken.
- **When they are gone** what is in the cabinet is still there: the attack goes on as 8a's, with nobody in it, unless somebody has cleaned it by then.
- *How we know it works:* unplugged, the goods door stays shut and has to be broken; left alone, it opens; braced, it is shut until the last brace gives; and
  plugged in before it is clean, it opens for them after all.
- In data it is one line of a row in `data/attacks/schedule.ron`: `opened_by`, the cabinet.

*8d. One that grows* (built 2026-12-23). The fungus-like family. A tank in one of the crates of salvage in the mall's yard leaks, and something is growing in
the wet beside it. Nobody comes through a door, and nobody can be hurt.

- **It spreads.** One patch lies by the crate. Where it is damp enough for its kind each patch makes others beside it; where it is not, none does, and those that are
  there shrink away. That is what mould does, a thousand times as fast. There are never more than 40.
- **Damp is one number for a place.** A drier over the yard, with its switch inside the goods door beside the others, brings it down. The water spray brings it up, so what
  drives off a machine feeds this one.
- **What a person does.** On Forgiving: switch the drier on, wait until it says that the place is dry enough, and wipe each patch away; one press goes on to the patch
  beside it. On Realistic, in the order in life: shut the tap of what leaks, because no drier gets a place dry while the water runs; put on gloves, goggles and a mask; wash it off with
  soap and water, not bleach; and bag it. Wiped away while it is still damp, it comes back, and pays nothing.
- **What is at stake:** through an open goods door it gets into the provisions market, whose tills are shut until it is clean. A shut door keeps it in the yard, and the door opens
  for whoever comes near it, so the thing to watch is where people stand.
- **If nobody comes,** the crew dry the yard and clean it, patch after patch, after a quarter of an hour.
- **Its species:** how it spreads (puffs that jump far, threads that creep, or runners that make for the market), how much damp it lives on (wet, damp, or hardly any), what it
  dreads (a draught, daylight, or nothing but dry air), and which of five looks it has. The one that needs the least damp cannot be dried out on Realistic until the tap is
  shut. One that dreads daylight shrinks under the floodlight however damp it is.
- **Left out:** warmth and cold as answers. Nothing aboard can make a yard warm or cold yet. They come as parts of their own when something can.
- **On a server** a patch is its place to 10 cm and its size in quarters, sent when one of them changes, at most once a second.
- **Checked by:** tests that with the drier on all of it goes, of every kind; wiped with the place damp, it comes back unpaid; behind a shut door it never reaches the market, and through an
  open one it does; with nobody there it ends by itself; and a second player's game shows the same patches. *Still to do:* somebody who was not told finds the way to end it from the card alone.
- In data: `data/attacks/growths.ron` (where one can start and how it goes there), `data/species/families/fungus_like.ron` with its four lists, and the drier, one more row of
  `data/attacks/scares.ron`.

*8e. Those that eat metal* (built 2026-12-23). The crystal-like family: living stone on six legs. They came aboard in the crates of salvage, and a steel
door is food to them as much as the scrap was.

- **They do not strike the door. They eat it,** all the time they lie at it, with a fine grinding that is gone 14 m off, where a blow is still heard at 40. So the first sign is
  quiet, and whoever waits for the banging has waited too long: the attack's card says that they are eating it. A brace is steel too, and holds as long as its steel lasts.
- **What a person can do without fighting.** Scrap metal on a fourth mark in the yard, by weight: two kilograms each, and each takes its share and goes. Gold, silver and platinum are never
  taken out of anybody's pack for it. The floodlight: some go to the brightest there is, and while it is on they lie where it falls and leave the door alone. It draws them,
  so it does not count as one of the three times that make a kind give up. The horn, for those that ring with its note until they would crack. The spray, for those that are hot
  inside, because cold water splits hot stone.
- **In a fight** they are hard and brittle. A blade or a point does next to nothing. A hammer breaks them, and steel on such stone throws sparks, as it does in life.
- **They have no eyes.** Some feel the floor shake, so whoever stands still is not there for them, and running is noticed from far off. Others feel warmth, from close by.
- **They leave shards,** quartz or sulphur, which a workshop can use.
- **Its species:** where it grew (in the dark, by a hot star, or in a hollow stone), what it is made of (milky quartz, smoky quartz, or fool's gold in cubes), what it feels, how it
  decides, and which light, note or cold it cannot stand. Nothing they are made of is see-through yet: the pictures of creatures cannot show that, and milky stone is not see-through in life
  either.
- **New for it, and there for any kind:** a crystal in the bodies' files (`point`), a kind that eats a door (`eats`), one that goes to something (`follows`), and marks that count by weight
  (`each` in `data/attacks/gifts.ron`).
- **Checked by:** tests that an attack by them is ended with scrap metal alone; that with the light on the door is not touched, and that they go back to it when the light goes out; that nobody hears a
  blow; that what nobody took comes back to the gram; and the same as for the others (100,000 seeds, two answers each). *Still to do:* a person who was not told says "stone" or "crystal" from a
  picture at 8 m.

*8f. Demon-like,* last and not second as the table has it, because they come through a makers' device and there is none aboard yet. It has its own plan written before it is built.

Two things building rung 1 showed, for the rungs after it:

- **The home's automatic doors opened for every animal**, so the hens could use the coop's door. An
  attacker would have opened the front door by walking up to it. Doors now stay shut to anything
  hostile. A hen can still open a door that an attacker then comes in by.
- **An attacker stayed on its own floor,** so a person upstairs was safe from it. Since 2026-12-23 it takes the stairs and the ramps
  (rung 3a of [crowd-navigation.md](crowd-navigation.md)). It takes no ladders and no lifts, so whoever can lift the ladder or stop the lift
  still has a safe place. Walls, ceilings and the hull's outside are rung 7 there.

| # | What is built | How we know it works |
|---|---|---|
| 1 | **One attacker that behaves.** One row of `creatures.csv` finds its way with the crowd's paths, cannot walk through walls or shut doors, moves at its own speed, and attacks because of a side it is on, not a hard-coded rule. Solo only | A test: with the door shut it never gets in; with it open it arrives by the door. A rig shows it in the world |
| 2 | **One attack at one gate.** Warning, approach, breach, retreat, from one row of data, against one wall and one door. The Attacks setting | Off gives none. Few gives one, with its warning first. It ends by itself, held or not |
| 3 | **The other jobs, and the drill.** The broken door is patched and welded, the hurt are treated, and the same row runs as a drill with crew as raiders | A person who never strikes a blow finishes the attack and is credited. After a drill, nothing is changed |
| 4 | **A turret**, from the turret design's first slice, fed with power and looked after | It stops a set wave when powered and not when unpowered |
| 5 | **On a server.** The server runs the attackers, in the short binary form | Two players see the same attacker, as far apart as it goes in the difference between their lines. Bytes and times are measured against section 7 |
| 6 | **Species from parts.** The generator and one family, animal-like, with one body plan properly modelled | 100,000 seeds: none stuck, all with two kinds of answer. Two computers agree. A part added in Notepad appears |
| 7 | **Sections held and lost**, crew holding the ones without players, on top of the ship's sealing layers (rungs 1, 2 and 5 of [ship-life-support.md](ship-life-support.md) 13.9) | A section is lost and taken back. A player away the whole time finds their home untouched |
| 8 | **Machine-like, then demon-like, then fungus-like and crystal-like**, each with its own way in: the network, the tear | Each family has one attack that is won without weapons |
| 9 | **The base's constant fight** on its schedule, storm side first and the dark tube later | A week of the schedule on a test server: no zone is lost for good, no player's lot is touched |
| 10 | **Fighter craft**, once flight is ready | A wave is thinned before it lands |
| 11 | **Dealing with them:** wants met, trade, kinds that become neighbours | A species that was paid stops coming, and warns of another |
| 12 | **The other forms of existence** (2.8), one at a time, easiest first: shared mind, field, other pace, pattern, slice | Each is ended once in each of two kinds of way. A person who read its notes does better than one who did not |

**How a hit feels is a rung of its own** (section 14), after rung 3 and before the turret, so that it is
there when fighting grows. Built 2026-12-23, but for the parts that wait for the shared effects.

**The raids have three rungs of their own** (13.8), fitted between these: the practice wreck after rung
2, a dead station after rung 6, stations without end after rung 8. The practice wreck is where walls
first break, because nothing there needs saving. Every later rung in which something breaks through a
wall uses what was proved there.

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
   of what "magic" is ([respawn-and-revival.md](respawn-and-revival.md)). *Made narrower the same
   evening* by his "what about interdimensional or extradimensional creatures?": the word is for one
   family, and 2.8 has the others.

**One question is open,** from the raids:

8. **When does the first real alien station come?** Question 1 allows derelict stations before the
   trap. His words of 2026-12-20 call those missions "mock", and the film has a silent galaxy. *I would*
   make every derelict before the trap the fleet's own practice wreck, and keep the first real alien
   station for the wreckage round Agartha, so that finding one is part of the shock. The other way is one
   lone alien wreck before the trap, as the first hint that somebody else was here. Solo games and other
   servers can raid from the start either way.

## 12. Where the numbers come from

The sums and the species test are scripts anyone can run:
[docs/reference/research/2026-12-22-alien-invasions](../reference/research/2026-12-22-alien-invasions/README.md).

- **Speed from legs** (what species are made with since 2026-12-23): a leg's reach from the weight, and
  how long a foot is in the air, as measured on animals; the numbers and their sources are in
  [the research on bodies](../reference/research/2026-12-23-creature-bodies/README.md). It gives lower
  speeds than the next line, because an animal at a flat-out gallop is off the ground for much of its stride, which no body
  in the game can do yet.
- **Top speed from mass:** Hirt and others, "A general scaling law reveals why the largest animals
  are not the fastest", Nature Ecology & Evolution, 2017
  ([page](https://www.nature.com/articles/s41559-017-0241-4)); the numbers for running and flying
  are in its supplementary table 4. Shares taken off for plate, digging and creeping are (J).
- **Air through a hole:** the choked-flow equation as NASA Glenn gives it
  ([page](https://www.grc.nasa.gov/WWW/k-12/airplane/mflchk.html)), for air at 20 C, with 0.6 for a
  rough-edged hole (J). It comes to 119 m3 of air a second through each square metre.
- **Finding a leak:** the astronaut Robert Thirsk's account of the space station's drill, 2015
  ([page](https://robertthirsk.ca/2015/09/25/crew-response-to-rapid-station-depressurization/)).
- **Three flashes a second:** the web accessibility standard, WCAG 2.2, success criterion 2.3.1
  ([page](https://www.w3.org/WAI/WCAG22/Understanding/three-flashes-or-below-threshold.html), read 2026-12-22).
  It allows more for a small or faint flash. This plan does not, because it is simpler to keep.
- **Groups fighting groups:** Lanchester's laws, 1916, read in summary only
  ([page](https://en.wikipedia.org/wiki/Lanchester%27s_laws)).
- **The bowls of oatmeal:** Kate Compton's phrase, read in Rabii and Cook, "Why Oatmeal is Cheap",
  2023 ([paper](https://ar5iv.labs.arxiv.org/html/2305.02131)).
- **The other forms of existence.** The test is the same script with 144 more parts. The sources below
  were read as abstracts and search extracts, not as whole papers:
  - balls of light in storms: Cen and others, Physical Review Letters, 2014
    ([news](https://physicsworld.com/a/burning-soil-fuels-ball-lightning/));
  - dust strands that copy themselves, in a computer model: Tsytovich and others, New Journal of
    Physics, 2007 ([page](https://iopscience.iop.org/article/10.1088/1367-2630/9/8/263/meta));
  - hot gas cannot hold itself together alone: Faddeev and others on Shafranov's theorem, 2000
    ([paper](https://arxiv.org/abs/physics/0009061v2));
  - gravity and extra dimensions: Adelberger and others, 2003
    ([review](https://arxiv.org/pdf/hep-ph/0307284)), and Lee and others, 2020, down to 0.052 mm
    ([paper](https://arxiv.org/pdf/2002.11761));
  - a glove turned through a fourth direction: a paper on Newton's coat of arms
    ([paper](https://arxiv.org/pdf/1310.7494)); mirror-image sugar:
    [L-glucose](https://en.wikipedia.org/wiki/L-Glucose);
  - bees and brains: Seeley and others, Science, 2012
    ([news](https://news.cornell.edu/node/271186));
  - satellite clocks: Richard Pogge, Ohio State
    ([page](https://www.astronomy.ohio-state.edu/pogge.1/Ast162/Unit5/gps));
  - who sees faster flicker: Healy and others, Animal Behaviour, 2013
    ([paper](https://pmc.ncbi.nlm.nih.gov/articles/PMC3791410)); slow microbes: Trembath-Reichert and
    others, PNAS, 2017 ([abstract](https://ui.adsabs.harvard.edu/abs/2017PNAS..114E9206T)), whose
    figures run from under a year to hundreds of years, where older methods gave thousands;
  - shapes that pass themselves on: prions ([paper](https://pmc.ncbi.nlm.nih.gov/articles/PMC33918));
    whale songs: Garland and others, Current Biology, 2011
    ([abstract](https://pubmed.ncbi.nlm.nih.gov/21497089/)); spreading or fading:
    [CDC](https://www.cdc.gov/cfa-behind-the-model/php/data-research/rt-estimates/).
- **Raids:** the air sums above, with a suit at 29.6 kPa of oxygen (4.3 psi, as NASA's suits:
  [page](https://en.wikipedia.org/wiki/Extravehicular_Mobility_Unit)). The wind near a hole assumes air
  drawn evenly from every side. The push on a station takes all the lost air as leaving one way, so it is
  the most it could be. Two separate safeties in a fuse: the United States standard MIL-STD-1316, read in
  a slide set about it ([slides](https://ndia.dtic.mil/wp-content/uploads/2010/fuze/IVAHaring.pdf)).
  Permits before cutting: 29 CFR 1910.252
  ([text](https://www.law.cornell.edu/cfr/text/29/1910.252)). Weight from a cable: Gemini 11, 1966
  ([NASA](https://www.nasa.gov/mission/gemini-xi)).
- **The yard gun:** a gun on a mount that turns two ways, worked from a screen and hand controls away from it, as
  the United States Army's ([page](https://en.wikipedia.org/wiki/CROWS)) and a patent for one
  ([page](https://patents.google.com/patent/US5949015)) describe. Clearing a jam follows the United States' rule for
  working on machines that could start: the power is cut and locked off, that is tried before anybody reaches in,
  tools and people are clear before it starts again, and whoever put the lock on takes it off (29 CFR 1910.147, read
  2026-12-23: [text](https://www.law.cornell.edu/cfr/text/29/1910.147)). Rounds that break up on hard surfaces, and that they are used
  aboard ships and aircraft: ([page](https://en.wikipedia.org/wiki/Frangible_bullet)). All but the rule were read as
  search extracts, 2026-12-23. How fast it turns, fires, hits, heats and jams is (J).
- **Getting an intruder out of a building's controls:** the United States' guide to the security of machines that run things, NIST SP
  800-82 revision 3, September 2023 ([document](https://nvlpubs.nist.gov/nistpubs/SpecialPublications/NIST.SP.800-82r3.pdf)), read 2026-12-23. For an
  incident it lists taking infected systems off the network and going over to working by hand (pages 115 and 116), with a look first at what
  unplugging would stop. It wants copies kept where the same incident cannot change or destroy them, and checked before they are needed (page 112). The United States'
  agency CISA says the same of working by hand ([page](https://www.cisa.gov/resources-tools/resources/primary-mitigations-reduce-cyber-threats-operational-technology)).
  That the clean start comes before the cable goes back is what the order means, not a line quoted from either. The times are (J).
- **Mould:** the United States' environment agency, EPA, read as search extracts 2026-12-23: dry what is wet within 24 to 48 hours, keep the
  air below 60 % humidity, wear an N-95 mask, gloves and goggles, wash hard surfaces with mild detergent and water, and do not reach for bleach
  ([guide](https://www.epa.gov/mold/brief-guide-mold-moisture-and-your-home),
  [slides](https://www.epa.gov/mold/mold-information-slideshow),
  [directory](https://www.epa.gov/indoor-air-quality-iaq/tribal-iaq-resource-directory-mold-and-moisture)). How fast ours grows is (J).
- **The ship's sizes:** [mothership-master-plan.md](mothership-master-plan.md) 1.14 to 1.21 and
  3.22.16. **A ring's air:** [ship-life-support.md](ship-life-support.md) section 12.

## 13. Raids on derelict stations: the other direction

His words: "by all means blow holes in the derelict alien station they're raiding." Everything before
this section is something coming to us. Here a crew goes to a dead alien station and comes back with what
is worth having. **Nothing there needs saving,** so every wall, door and hull can be cut, blown or pulled
down. The price is what really follows.

### 13.1 What counts as derelict

- **Nobody lives there.** Many of those in the wreckage round Agartha "are still alive just trying to
  figure out how to get out" (his words, 2026-12-20). So a raid starts with a call and a wait. If somebody
  answers, it is a visit, and visits have trade in them, not charges.
- **Not the swarm.** The stations that make the barrier are shielded, "so no one can get to them"
  ([game-setting-and-intro.md](game-setting-and-intro.md) 10.5.2). Raids go to the wreckage round the
  planet.
- **Before the trap, a practice wreck** (question 8). An old hull the fleet fitted out for the purpose,
  with drones and crew playing what is aboard. It is to a raid what a drill is to an attack, and it can
  be blown full of holes and rebuilt.

### 13.2 Getting there

1. **Find it.** Sensors pick it out, a chart from an earlier raid shows it, or somebody sells you the
   place. You see its size, whether it turns, whether it still holds air, and what moves aboard.
2. **Choose a way in, and pack for it.** Charges, cutters, lines, air, a stretcher. The store hands out
   the charges and counts them back in.
3. **Fly out** from the still disc, which does not turn. Until craft can be flown, the shuttle flies
   itself. One to eight people (J), and crew fill the empty seats.
4. **Come alongside.** The craft must match how the station moves. A tumbling one is steadied first with
   lines, or entered at its middle, where it hardly moves.
5. **Go in** by a lock that still works, by a hole that is already there, or by one you make.
6. **Leave in time.** Your air is the clock. The shuttle waits, and says when it cannot wait longer.

### 13.3 What is aboard

A station is made from parts, as a species is: who built it, its shape (ring, spine, cluster, shell),
its state (air, power, turning, cold), and what has moved in since. The lists are files in
`data/derelicts/`.

- **It is built for its makers.** Six low legs mean low doors and no chairs. You learn what they were
  before you find one.
- **What moves in it:** machines still following orders, animals that nested, or one of the other forms
  (2.8). Old cables are where a field-like one lives, and an old recording may be better left unplayed.
- **Or nothing moves,** and the station itself is the danger. Some raids have no fight in them.

### 13.4 What is worth taking

| What | Why anyone wants it |
|---|---|
| Metal and parts | Bulk, for repairs and building. Without weight it is easy to lift and still hard to stop |
| Makers' parts | Rare pieces nobody can make yet |
| Records | What a species fears, before it ever attacks you. The crew's notes fill in early |
| Seeds and samples | For the gardens and the gene vault, through quarantine |
| Charts | Other stations and, on the story servers, clues to the secret that let some of the others leave |
| Something that belongs to somebody living | Giving it back is worth more than keeping it, and may make a neighbour (3.6) |

- **The dead are not loot.** They are left in peace or taken home to their own.
- **What comes back goes through quarantine,** because "hidden in cargo" is one of the ways into the ship
  (3.2). A careless raid is how some attacks begin.

### 13.5 What a hole does to the people who made it

Worked out like the holes in 3.3. "Gone" here is 30% of normal pressure.

| Space | A fist-sized hole | A doorway charge (2 m2) | A hull charge (12 m2) |
|---|---|---|---|
| A cabin, 50 m3 | gone in 50 seconds | in a third of a second | at once |
| A hall, 1,000 m3 | 17 minutes | 5 seconds | under a second |
| A whole small station with every door open, 50,000 m3 | 14 hours | 4 minutes | 42 seconds |

- **The wind is strongest where there is least room.** In an open hall, a doorway-sized hole pulls hard
  only close to it: 17 m/s at 1.5 m away, 4 m/s at 3 m. In a corridor it blows at 38 m/s all the way along
  and pushes with the weight of about 60 kg. So clip on first, stand to one side, and shut the door behind
  you. It lasts only as long as the air does.
- **Then it is quiet.** Sound comes only through what you touch. Fires go out. What breathes air dies or
  runs.
- **Your suit matters more than your armour.** A tear of 1 cm2 empties half a kilo of oxygen in under two
  minutes. One of 0.1 cm2 takes 19 minutes. Everybody carries patches.
- **Test the air before you cut.** Theirs may be poison, or it may burn once it meets yours, and then the
  spark is the bomb.
- **In a turning station the floor is the way out.** One of 40 m radius with ordinary weight turns once
  in 13 seconds. Fall through a hole in its floor and you leave at 20 m/s: ten seconds later you are 160 m
  away. A line stops that. Without one, the shuttle has to come and get you.
- **The station moves.** Letting out one hall is nothing you would notice. Letting all the air out of one
  side of a 5,000-tonne station sets it drifting at up to 6 m/s. Let out sideways at the rim, it could set
  the whole station turning once in 39 seconds.
- **What you cut loose keeps going.** Pieces fly off at the speed they left with, and the shuttle has to
  come back through them. A ten-tonne beam drifting at a walk still crushes whatever it meets.
- **Cut what holds it up and it comes down.** The same sums that hold up a building decide it
  ([ship-geometry.md](ship-geometry.md) section 6). Charges are only ever a push of a given size. The game
  never says what is in one or how to make it.
- **It stays broken,** for everybody on that server. A stripped station is stripped, and another is
  found.

| Part | Forgiving | Realistic |
|---|---|---|
| Your own side's blast | Knocks you down | Hurts you as it hurts anyone |
| The wind | Arrows show where it will blow before you fire | You work it out |
| Suits | Seal themselves, with a clear count of the air left | Patches, by hand |
| Holes | Clean, with no falling structure | Torn metal, falling structure, a station that starts to turn |
| Lost outside | The shuttle fetches you | It fetches you if your air lasts |

If you die out there you wake as usual, and your pack follows the Death setting.

### 13.6 For people who do not fight

Flying and docking; reading the air and the gauges; cutting and opening what is stuck; handling lines;
first aid in a suit; reading the makers' records; sorting and weighing salvage; quarantine at home. A raid
where nothing moves is finished by these alone, and pays the same (J).

### 13.7 What it needs, and what it costs

- **Built already:** creatures (rung 1 has them find their way), breathing (no air harms you), a spacesuit as
  an item, and ordinary rooms from data.
- **Not built:** holes in walls, moving without weight ([gravity-and-movement.md](gravity-and-movement.md)),
  flying ([vehicles-and-flight.md](vehicles-and-flight.md)), and a hole that empties a room by its size
  ([ship-life-support.md](ship-life-support.md) 13.9, rung 1; today any unsealed room loses 5% a second).
- **Sent to each player:** each hole once, a few hundred bytes (ship-geometry.md section 6), and up to 50
  loose pieces big enough to hurt, as 12-byte entries inside section 7's ceiling of 8 KB/s (J). Dust,
  sparks and small scraps are each computer's own.
- **Frame time:** the same allowance as a fight in section 7. A raid and an attack are never in the same
  place.

### 13.8 The raids' rungs

| # | What is built | How we know it works |
|---|---|---|
| R1, after rung 2 | **The practice wreck.** Six rooms from `data/derelicts/practice_wreck.ron`, swung round on 225 m of cable so that it has ordinary weight and needs no new way of moving. A ride out, one attacker aboard, charges and a cutter that open doors, inner walls and the hull. The rules of 4.1 come with it. Solo only | A holed room empties within a tenth of the time in 13.5. The attacker comes through a hole somebody made. The same charge will not arm aboard the ship, and says why |
| R2, after rung 6 | **A dead station.** No weight, lines and loose pieces, salvage carried home through quarantine | A raid is finished with no fight. A person who lets go is fetched. Something hidden in the salvage is caught, or is not |
| R3, after rung 8 | **Stations without end,** from parts, with a crew on a server; ones that turn and break up; the other forms once rung 12 has them | 1,000 made stations: every one has a way in, a way out, and something worth taking. Two players see the same hole |

A wreck on 225 m of cable turns once in 30 seconds, and anything that breaks off leaves at 47 m/s. So the
circle it swings in must never point at the ship.

## 14. How a hit feels

Asked for by the Orchestrator on 2026-12-22, from a list of game tools the operator had asked about. The
aliens are the first enemies most people will meet, so a hit must be something you can see and hear.

**Built 2026-12-23**, with the dust, the sparks and the light last (14.5). How it works in the code: [creatures-and-combat.md](creatures-and-combat.md)
2.10.

**What there was before** (read in the code, 2026-12-22). In the world, a hit you gave was one line of words
("Bare hands hits Wolf for 3"). A hit you took was a notice with its ordinary chime, a wound on the screen and less
health. The blow itself made no sound, the picture did not move, no arm moved, and the creature did not react.
Only while a page was open did the edges of the screen glow when you were hit (`src/gui/attack_alert.rs`).

### 14.1 Three sizes

Every number here is (J) until it has been tried in the game.

| Size | When | How far the picture moves | What the body does | How long |
|---|---|---|---|---|
| Small | A heavy creature's step near you. A graze: under 5% of full health | 2 mm | nothing | 0.1 s |
| Medium | An ordinary hit, given or taken: 5 to 25% | 1 cm taken, 4 mm given | the one who strikes leans in, the one struck leans away and lightens | 0.25 s |
| Large | A door giving way, or over 25%. Something dying is this size too, but moves the picture only 4 mm | 4 cm | it falls over; dust from the floor or the door | 0.6 s |

Each is at its full size within 3 m and gone by 30 m; a blow on a door by 45 m, and a door giving way by 60 m. Several at once add
up, but never past 5 cm.

### 14.2 The rules

- **Only the picture moves, never the body.** The place the world is drawn from shifts a little, with
  smooth noise that dies away. It shifts and does not turn, so where you look, what you aim at, what is in
  reach and where you stand do not change. The smoothing of edges is told the shifted place, or every hit
  would smear the picture.
- **Reduce motion turns the shift and the leaning off,** and something that dies is down at once. The sound,
  the lighter body and the words stay.
- **At most three bright flashes in any one second, on the whole screen,** and never a strong red one. That
  is the web's accessibility standard, because faster flashing can cause seizures. A fourth is not drawn;
  its sound and its words still come. One counter covers everything that flashes, the glow round an open page
  included. That glow keeps to two and a half a second by itself since BUG-686
  (`MOST_FLASHES_A_SECOND` in `src/gui/attack_alert.rs`); its "Flash white" style had blinked 5.7 times a second.
- **Every cue has a second form,** so nobody needs to hear it, or to see it.
- **The mark hides nothing you read.** Ahead it stands under the compass and whatever card is up there,
  behind it stands over the hotbar, and it never comes over what you aim at. In the game on 2026-12-23,
  right at the edge, it had covered the compass and the hotbar.
- **Time never stops on a hit,** because the world is shared with others.
- **Nothing holds up your controls.** No cue takes a key away, turns your view or slows your step. If a
  wound slows you, that is the wound's own rule and the screen says so.
- **Recoil is drawn in the hands.** A weapon that kicks moves in your grip and your aim stays where it was.
  If one is ever to throw your aim off, that is written in the weapon's own row.

| What happens | Heard | Seen | In words |
|---|---|---|---|
| You are hit | a thud, from the side it came from | a mark at that edge of the screen, and the small shift | "You are bitten." (there today) |
| You hit it | a blow, by what you hold | it leans and lightens | "Bare hands hits Wolf for 3" (there today) |
| You miss | a swish | your arm passes | "Out of reach - step closer" (there today) |
| Something dies | it falls (each species' own last call is not built) | it falls over | "Wolf is dead" |
| A blow lands on a door | a hammer blow | the one who strikes it leans in or swings, a mark at that edge when the door gives | the attack's card |
| A door gives | a crash | the door is open; sparks, their light and dust | the attack's card |
| Something heavy walks near you | its steps | a mark at that edge of the screen | the attack's card, when it is part of an attack |

### 14.3 As data

`data/combat/hit_feel.ron`: a row for each size (how far, how long, how much lighter, how far it leans) and a
row for each event that says which size it is, how far off it is noticed, its sound, its mark and its words.
The movements of an arm are rows of `data/characters/gestures.ron`. All of it can be changed in
Notepad while the game runs. **Theme > Movement** gets one slider, Camera shake, 0 to 100%, beside the
attack glow that is there now. Reduce motion sets it to nothing.

### 14.4 What it costs

- **Network: nothing.** It is worked out on your own computer from hits your game already knows of. On a
  server those are the hits of section 7.
- **Processor:** nothing when nothing is hit. At most 0.1 ms a frame in the thickest fight (J, not
  measured), inside section 7's 2.0 ms. Eight cues play at once at most, and the weakest go first.
- **Graphics card:** no new pass. The shift is a different place to draw from, and a lighter body is one
  number. Dust comes out of section 7's 1.0 ms for effects.
- **Download:** six short sounds, 265 KB, made by us from numbers (`scripts/make-hit-sounds.js`), and four
  movements out of the free (CC0) clip file we already use, 162 KB.

### 14.5 The rung

| # | What is built | How we know it works |
|---|---|---|
| F, after rung 3 | **How a hit feels.** The three sizes, the sounds, the mark at the edge, the leaning and the one counter for flashes, on the attackers of rung 2 and on farm and wild animals alike | A test for each rule: with the shake at its largest, the aim, the reach and the body's place are the same to the last digit; Reduce motion gives no shift; ten hits in a second draw three flashes; a row with no second form is refused. In the game: a small, a medium and a large hit side by side, with the frame time |

**Who strikes is seen to strike.** Watching a drill on 2026-12-23, a raider stood with its arms at its sides while
the door was "breaking down". Now the ones at a door take turns, and each blow that is heard is one of
them: a creature leans into it, a person punches. The punches are real movements from the clip file our people
already walk with, laid over whatever the body is doing ([character-animation.md](character-animation.md) section 18). Your own
arm swings too, and in first person only your arms move, never your view.

**What flies off when a hit lands** (built 2026-12-23, not looked at in the game yet) is played by the shared effects
([visual-effects.md](visual-effects.md)), which hold the three flashes a second and Reduce motion for everything on the
screen. Five files of `data/effects/`, and the groups `hit` and `firing` of `data/effects_when.ron`:

| What happens | What is seen |
|---|---|
| A blow or a round lands on a body | a puff of dust where it lands, more of it on a bigger body and from a harder blow |
| Somebody falls | dust off the floor, as they land |
| A blow on a door | grit where it is struck, and dust shaken off the top of the frame on both sides |
| A door gives | one shower of sparks with its light, as steel tears off steel, and dust along the floor |
| The guard gun fires | a flame and a little smoke at its muzzle, and a light that stays up through a burst: one flash, not one a round |

**Sparks only where there would be some.** Bone, claw and fist on steel give none, and a blow on a body gives no light:
the body itself gets lighter, as before. With Reduce motion the dust stays and the sparks, the flame and the door's flash go.

**Nobody has listened to the sounds yet.** They were made from numbers and checked by measurement alone: how loud,
how long, how deep. Each can be turned up or down, or heard, in Settings > Audio > Sound levels.

It needs one thing from the sound engine: game sounds have no place in the world yet
([audio-engine.md](audio-engine.md) section 6), so until that is built the side a blow came from is shown
and not heard.
