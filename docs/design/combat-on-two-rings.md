# Combat on two rings: a range on the front ring, a fight on the back ring

<!-- planned files: (none: shots.ron, targets.ron, range.ron, many.ron, hold.ron and ways_in.ron are built) -->

The plan for shooting, blasts and fighting aboard the mothership, as the operator decided it in December
2026, cut into pieces that each fit one pull request. What is built is in
[creatures-and-combat.md](creatures-and-combat.md), [alien-invasions.md](alien-invasions.md) and
[game-modes.md](game-modes.md) section 7; this document does not repeat it.

Written 2027-01-01. **Checked against the code 2027-01-01:** nobody can fire a gun from the hand yet, the range is not
drawn in Town 5, a whole round can be fired without a screen, Peaceful or Combat is asked by place, a shot is a line,
a test times a fight with 6, 50, 100 and 200 attackers, with one person and with twenty,
who holds a street and a town is asked of how many stand there, hour by hour, and the server reads the bodies standing on each ring 2 street, on its own clock,
and every street of the back ring has several ways in, and none is ever without one.
Code it builds on: `crates/humanity-systems/src/combat/`, `crates/humanity-systems/src/attack_guns.rs`,
`crates/humanity-systems/src/ai/hunt.rs` (`CreatureGround`), `src/engine/attack_guns.rs`, `data/equipment.csv`, `data/combat/`.
R3 also made the yard gun call `combat::shot`, stopped a shot leaving its own ring, and scored paper by each target's facing.

## 1. What was decided

The operator's words:

- **Two rings (2026-12-27 and 28):** "The mothership has two rings. Ring 1 peaceful mode. Ring 2 combat mode."
  "what if one ring is the default peaceful ring and then the other ring is overran and needs to be reclaimed but, we
  just make there be so many enemies that it is impossible unless tons of people are working together?"
- **Guns on the front ring too, on one side of it (2026-12-28):** "What about the opposite side of the peaceful ring?
  Side one no guns. Side two guns. Ring 2 has guns both sides." And "Ring 2 would just have aliens."
- **The line between the sides (2026-12-28):** "We could also do an invisible wall. Like any bullets from the gun side
  to the no gun side just vanish. That way the no gun side never gets bothers." And "It'll be cool to see the smoke and
  debris and explosions end at a hard wall."
- **The range (2026-12-27):** "an armory with all the different weapons with all their custom variables and a great
  testing range for it. Players could run around blowing up the homes and stuff testing out the game physics. That'd also
  let us test the server capabilities."
- **Nobody is hurt on the front ring (2026-12-23):** "Players can't kill players while in peaceful mode ... we could even allow
  players to shoot, just make everything immortal in peaceful mode." Restated 2027-01-01 for the range: no player can
  damage another player there. And "No drill on the peaceful ring": no attack, no alarm.
- **The first task of the back ring (2026-12-27):** "players reclaiming and holding town 1 on the combat ring."
- **Players against players (2026-11-14, 2026-12-22):** first in an arena, which is a simulation: "like a holodeck", so
  nothing in a match reaches the ship, its air or a real body ([ship-life-support.md](ship-life-support.md) 13.7).
- **Aim help is gear, not a cheat (2026-12-24):** a targeting computer and a scanner, each with a price and a counter,
  open to everybody.
- **Order of work (2026-12-29):** how the game looks comes first, then the shared world, then combat: "the just
  weapons/physics testing on ring one and then the retaking the infested ring two."

## 2. The places

| Place | Guns | Aliens | Can a person be hurt by a person? |
|---|---|---|---|
| Ring 1 (front, bow), quiet side: Towns 7, 8, 1, 2, 3 | put themselves away | never | no |
| Ring 1, guns side: Towns 4, 5, 6, built first in Town 5 alone | yes: armory, range, blast yard | never | no; a blast may knock you over |
| Ring 2 (back, stern), all of it | yes | yes | yes, accidents happen |
| The Arena | every weapon | as the match says | inside the match only |

Town 5 stands opposite Town 1, 7.3 km away along the floor. The towns of the guns side, and that what breaks there mends
by itself, are suggestions told to the operator, who may change them.

## 3. Rules every piece keeps

- **The server decides** what a hit takes, and where a person may be hurt. The game on a person's own computer draws it.
- **Places, weapons, targets and numbers are data** a person can edit in Notepad, read by the server and the game alike.
- **A weapon's real numbers teach what it does, never how to make one.** No text says how a real gun, its ammunition or an
  explosive is made.
- **No theft,** in any mode: nobody can take what another person carries or leaves behind.
- **A flash** never comes more than three times a second.
- **Both modes:** Forgiving keeps whole-body damage and endless rounds on the range; Realistic may ask for more.
- **Said out loud:** every weapon and the range work with the sound off and from the keyboard alone.

## 4. The pieces, one pull request each

Each is code that runs without a screen, with its tests beside it. **P** is needed by both rings, **R** is the range, **B** the
back ring. Do them in this order; say on the pull request which one it is.

| Piece | What it does | Done when |
|---|---|---|
| **P1 Harm by place** | **Built 2027-01-01 (pull request 263).** One function says, for a spot on the ship, whether guns fire there and whether a person may be hurt; the rows are in `data/combat/places.ron`. The server's rule of [game-modes.md](game-modes.md) 7.5 asks it. | Tests: each row of section 2, both sides of each line, and a home stays safe |
| **P2 A shot is a line** | **Built 2027-01-01 (pull request 265).** From the muzzle, a direction and a seed: the first thing it meets among bodies, walls, shut doors and targets, with its spread. New file `combat/shot.rs`; walls and doors from `CreatureGround::between`, as the yard gun does. | Tests: it hits, misses, stops at a wall, goes over a low fence, and gives the same answer for the same seed |
| **P3 The wall between the sides** | **Built 2027-01-01 (pull request 267).** A shot that crosses from the guns side to the quiet side ends at the line. People and trams pass. | Tests: both directions, along the line, and a shot that starts on it |
| **R1 How each gun behaves** | **Built 2027-01-01.** `data/combat/shots.ron`: rounds a minute, magazine, time to reload, spread, kick, for the 18 rows of `data/equipment.csv` whose skill is marksmanship. Each number with its source. | A test fails for a gun without a row and for a number outside the range real guns have |
| **R2 Targets** | **Built 2027-01-01.** Plates that fall and stand up again, paper that counts rings, one that moves on a rail; `data/combat/targets.ron`. | Tests: a hit counts once, the ring is right, the plate stands again |
| **R3 A round at the range** | **Built 2027-01-01.** Pick a gun off the rack, a lane, a distance; shots, hits and the time; the best try is kept on your own computer only. `data/combat/range.ron`. | Tests of a whole round without a screen |
| **B1 Many attackers** | **Built 2027-01-01.** A measured answer to how many attackers one server step can bear. Six an attack is the most measured so far. `data/combat/many.ron` (tests only). Release, Linux VM, Intel Xeon, 4 cores: later step at the people, one person, 6 / 50 / 100 / 200 attackers: 0.076 / 0.236 / 0.500 / 1.268 ms; with twenty people: 0.121 / 0.289 / 0.522 / 0.760 ms. AI costs the most at every count. Hits landed at every count. | A test that prints the time for 6, 50, 100 and 200, and what costs the most |
| **B2 A place held or lost** | **Built 2027-01-01.** Who holds a street and a town, by how many stand there and for how long; it goes back slowly when nobody does, and never so far that few people have nothing to do. `data/combat/hold.ron`, `combat/hold.rs`. **Wired 2027-01-02:** the server reads the bodies on each ring 2 street (`combat/hold_live.rs`), saves hold with the ship, and sends it. Later, a piece of its own: time `ShipAttacks::step` with the picture packing. | Tests with made-up crowds, hour by hour; a headless test of a ring 2 street changing hold as bodies stand there |
| **B3 Ways in** | **Built 2027-01-02.** Every street of the back ring has several ways in (street, tram tunnel, below, lifts); the other side closes and opens them. A passage to the neighbour is not a way in from outside, and the passage between two streets is one thing with two ends. `data/combat/ways_in.ron`, `combat/ways_in.rs`. Not wired into a live attack yet. | A test: no street is ever without a way in |

After these, and by the people who can look at the game: firing from the hand and how it feels, the armory and range in
Town 5, the wall as a sight (smoke and sparks stop flat against it), things thrown by a blast, the town's first battle.

**Things thrown by a blast** have a plan of their own: the server works the throw out once and sends one message (where,
how strong, a seed, where each piece comes to rest), and every computer draws the flight itself. Fifty pieces sent
twenty times a second would be about 30 KB a second for each person near; one message is about 0.7 KB. Nothing of a
person's own is ever lost by it.

## 5. Who does what (from 2027-01-01)

- **Grok** (the bot of the operator's own account, [grok.md](../ai/grok.md), "Game code"): the pieces of section 4, in
  order. It works without a graphics card, so it cannot see the game.
- **Claude, Aliens and combat:** the two-player look at today's combat, the creatures, everything drawn, sounded and felt,
  and the reading of Grok's pull requests. It does not start a piece of section 4 that Grok has said it has.
- **The operator** says how it feels.

Files of today's fights that a piece must not rewrite without asking on the issue first: `attacks.rs`, `attack_jobs.rs`,
`ai/mod.rs`, `src/engine/frame_*.rs`, `src/engine/sim_boot.rs`. A piece that needs a line there says which one.

## 6. Open

- Which towns are the guns side, and whether homes there may be picked at all (the operator).
- What losing an arena match costs: nothing is the suggestion.
- How a carried bomb behaves at the line: the suggestion is that it does not go off on the quiet side.
