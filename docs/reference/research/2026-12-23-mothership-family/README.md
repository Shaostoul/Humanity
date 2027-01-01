# A family of motherships from the same parts (2026-12-23 to 25)

Five ships, what stands on our disc, floors with Mars's and the Moon's weight, one way to hold every ring without spokes, a flower of coloured film for a sail, a beefier disc, a lotus of towers round it, roads that climb to the middle, and halls where the cargo moves.

The operator, 2026-12-23, with a still from somebody else's film (three thin hoops of growing size on a thick still body), kept here
as a feeling only: "is this how the central static structure should look compared to the rings? I'm guessing the static disc we want
kinda the size it is but, I'm trying to figure out how our designs could change for variation sake on other motherships."

`node ships.js` sizes four ships and what stands on our disc; `nested.js`, `link.js`, `sail.js` (how large a sail that moves the ship would be), `flower.js`, `vanguard.js`, `lotus.js`, `facing.js` (which way the ship points), `outside-lamps.js`, `asteroid.js`, `spiral.js` (the roads and the even nest), `middle.js` (what fits into our open middle) and `traffic.js` (what a day's cargo is) size the rest. Each checks that its parts fit and prints every figure below.
`node sheets.js <folder>` draws nine sheets, flat and to scale (it wants `family.png` and `grip.png` in the folder, both 2000 wide). `node view.js <ours|growing|port|factory|family|nested|nestedcut|back|pier|hub|harbour|leaving|disc|link|hoop|grip|sail>
2000 out.png [moment]` makes the pictures, `node ground.js <nested|innermost|mars|moon> 1600 out.png` the views from a street, and `node clip.js <flower|wheels|leaf|loose|pane|hall|arrival> <folder>` seven short films (the flower that opens at sunrise, and the same pictures backward, as it shuts; the great wheels between the rings, from a balcony, `wheel-hall.js`; one leaf's glass folding into its containers, drawn by `leaf-foot.js`; the leaves let go in a surprise attack; a drone changes a torn pane, `pane-change.js`; the cargo hall under a town with everything moving at the speed of life, `cargo-halls.js`; the arrival at the ship, `arrive.js`). `bow-street.js` is the film of the bow shutting, seen from Main Street: its first lines say how to run it. `node leaf-foot.js 2560 24 out.png 2 0.4` draws the foot of a leaf as a still, `node road-sheets.js <folder>` the two sheets of the roads. Five independent checks found
many faults, all mended here (the list is near the end). All of it is a proposal: the generator has one size of ring to an order today, and no still body but the disc.

`node shots.js <folder> 2560 4 [ours-|growing-|port-|factory-|nested-|opening-|flower-|bow-]` draws the named pictures of the five ships and their key parts (one row each in `shots.js`), and `node drawings.js <folder> [ship]` one technical drawing of each. `node spec.js` writes [the ship's spec sheet](../../../design/mothership-spec-sheet.md), [a ring's](../../../design/ring-spec-sheet.md), [the disc's](../../../design/disc-spec-sheet.md) and, as an idea, [the ship's with its flower open](../../../design/outside-spec-sheet.md) from these sums, and `node spec.js --check` says whether they still agree.

**Close up, things are real things.** The operator, 2026-12-24, on the picture of the cargo hall: "The blocks don't really look like anything. Could we make them look like real stuff? Like oh, this is a corrugated steel shipping container.", and
of pipes and tanks: "could we make the pipes and stuff mostly transparent so we can see liquids and stuff sloshing around for fun? We'd still have opaque mounting and decorations". So the pictures where a person stands close to things have a
second way of drawing: `trace.js` follows light through real shapes, with soft shadows, and water that bends what is behind it. `props.js` is the one set of parts for all of them, true to size: 20 and 40 foot containers with ribs, corner castings, door
bars and a number of their own (four letters, six figures and a check figure, as real boxes have, but ending in F, which no real box does), the jaws that hold them, a loader's arm, a tug, tanks in frames, tall tanks and pipes with clear walls, crates, cases, a freighter
and people in suits. What stands in a box and where it goes are two lists at the top of that file. A large picture takes hours: with `BESIDE=2` two helpers go on while a game or a build runs, and a drawing that was stopped goes on from its last five minutes when the same command is given again. **In the still hall nothing has weight,** so water does not lie at the bottom: it clings to a tank's wall round a hollow of air, or drifts in balls.
`node cargo.js hall 2560 24 out.png 5` draws the port's cargo hall (about 50 minutes on five cores), `tank` the tanks close up, and `parts` every part once on a floor. `node cargo-halls.js town 2560 24 out.png 5` draws the hall under a town, with weight, and `dock` the one behind our docks, without. **In a film whose eye stands still only what moves is drawn again:** the empty hall is drawn once, with many looks at each point, and every picture of the film after that is a third to two thirds of the work.

## The answers

1. **Ours keeps its thin spine and its disc.** The middle of our rings is where the daylight runs, at up to 368 suns, so nothing can
   stand there. The docks, tanks and masts go on the disc's back, where nothing is in the way.
2. **Other ships can look very different with the same rings.** A ring comes in five sizes, each made of the same piece: eight blocks
   round with a town centre in it. One, two, three, five or eight pieces make a ring. Eight pieces is ours.
3. **Every ring needs a twin its own size, turning the other way.** So a "port with one ring" has two thin hoops side by side, which
   look like one.
4. **What a ship is for sets how thick its still body is.** Ours holds two rings' pull. The port holds ships. The factory holds a mountain.
5. **Even the smallest ring is comfortable by the figures we have.** It turns 1.8 times a minute.
6. **Rings within rings work,** and hold 1.90 times the homes in the same length. Its people lose half their sky and live by lamps, so it is a sister ship's shape and not ours.
7. **A narrow floor with Mars's weight and one with the Moon's fit in our own ring.** Together they cost the homes about a fiftieth of their daylight at most.
8. **Every ring can be held one way, with no spokes and no cables:** on magnets, in a still hoop between the two rings of a pair. Leaning the rings a little turns the ship with no fuel.
9. **The sail is a flower of 39 leaves behind the disc,** made of coloured film in panes that one person can change. It is worth having for its looks, for the yard's power and as a radio ear. To push the ship a sail would have to be more than half as wide as the Moon.
10. **A beefier disc makes a good scout and fighter,** and the rings stay linked without it.
11. **A lotus of towers round the disc works.** Two crowns that turn opposite ways give its people weight, and the long petals behind them stand still. The operator chose this look on 2026-12-24.
12. **Facing the star costs no fuel** as long as the ship's axis stays in the plane of its orbit.

## Five sizes of ring

| Blocks round | Pieces, each with a town centre | Across | One turn | Turns a minute | Walking with the spin makes you heavier by | A flat floor 55 m long, a plot's length round the ring, leans at its ends by | Hull |
|---|---|---|---|---|---|---|---|
| 8 | 1 | 621 m | 34 s | 1.76 | 5.2% | 5.4 degrees | 72 mm |
| 16 | 2 | 1,201 m | 48 s | 1.24 | 3.7% | 2.7 | 125 mm |
| 24 | 3 | 1,782 m | 59 s | 1.01 | 3.0% | 1.8 | 188 mm |
| 40 | 5 | 2,943 m | 76 s | 0.78 | 2.3% | 1.1 | 349 mm |
| 64 | 8 | 4,685 m | 97 s | 0.62 | 1.9% | 0.7 | 745 mm |

Four, six and seven pieces work too.

- **Comfort.** Up to 2 turns a minute "should be no problem for residents and require little adaptation by visitors" (S1). At 1 g that is any
  floor more than 224 m from the axis; the smallest ring's is 290. The evidence is thin: small studies, and nobody has lived in a ring.
- **What you would notice in the smallest ring.** The street curves up plainly. Walking one way round makes you 5% heavier and the other way
  5% lighter; walking along the ship changes nothing. A ball thrown up lands to one side.
- **Its homes need floors that follow the curve,** in steps or bent: a flat one as long as a plot sags 1.3 m below the curve in the middle.
- **Nothing drives fast there.** Our trams keep within a tenth of your weight. In the smallest ring that is 9 km an hour, a slow bicycle, and it is only
  1.8 km round, so people walk.
- **It has one town centre and nothing opposite to balance it,** so there the centre is split into two halves, one on each side.
- **The next size up, 13 pieces, is not for steel.** It would be 7.6 km across, and holding itself up would take 292 of steel's 355 MPa.

## How the spins cancel

A ring holds turning the way a flywheel does, and a wide ring holds far more. A metre of our ring's length holds as much as
4.5 m of the 40-block ring or 19 m of the 24-block one. So there are two ways:

| | How | What it costs |
|---|---|---|
| **Twins** (*recommended*) | every ring has a twin its own size beside it, turning the other way | two of everything, which is what we do already |
| One of each size | the two small rings together turn against the big one: 672 m of the 24-block and 1,338 m of the 40-block against 329 m of the 64-block | nothing cancels until the last ring is built, so a ship that grows cannot do it. If one ring stops, the rest turn the ship |

**No ring can go without.** With a single ring round it, the factory and its rock would turn the other way once an hour, and the port's
harbour would have to spin so fast that it would burst. (The two bodies' weights, 60 and 40 million t, are judgements.)

## The four ships

| | Ours | The growing ship | The port | The factory ship |
|---|---|---|---|---|
| What it is for | a home that travels | a ship whose yard never stops | where other ships load, trade and are mended | makes the parts of rings from an asteroid |
| Homes, before the town centres' plots are taken off (ours has 33,498 with them) | 33,682 | 21,048 | 7,220 | 360 |
| People, if every plot grows food | about 127,000 | 79,000 | 27,000 | 1,400 |
| Rings | 2 of 64 blocks | 2 of 24, 2 of 40, 2 of 64 | 2 of 40, thin | 2 of 8 |
| Long and across, tip to tip | 6.8 by 5.1 km | 6.4 by 5.1 | 3.3 by 2.9 | 3.0 by 4.3 with its wings |
| Still body across | 300 m | 60, 80, then 200 m | 520 m | 770 m |
| What sets that | two rings' pull when the ship turns | the same, for each pair | ships inside it | the asteroid inside it |

- **The growing ship.** Its yard sits at the stern and builds each pair of rings wider than the last, so the oldest and smallest are at
  the bow. The gap in front of each pair lets that pair's own daylight in, so nothing has to shine through the older
  rings and the old rings are never rebuilt. The first pair takes the yard 93 days, the second 169 and the third 399: a small ring weighs
  less, but fewer of the yard's heads fit round it. The disc grows with them, and its old rims show on its back like a tree's rings.
- **The port.** A still hall 400 m across inside, open at both ends, with 70 berths along its walls: 10 round and 7 rows. Each takes a ship 400 m
  long and 61 m wide, as big as the largest container ship on Earth (S2). The largest port being built, Tuas in Singapore, will have 66 berths
  (S3). A clear lane 250 m wide runs down the middle. The wall is 60 m thick and holds the stores. The daylight goes round the outside of it.
- **The factory ship.** Its stern opens like a flower and closes round a whole metal asteroid up to 589 m across, which weighs as much as one of our rings.
  A long one has to be cut first, and the ring's soil, glass and air come from stony rock instead. A year's work on it is 50,000 t an hour
  and 73 GW. That leaves as heat from four wings of 1,600 by 1,700 m. The power comes from a sheet of solar cells 16.5 km across,
  standing off the ship and not drawn, which sheds the light it cannot use from its own back. Today's trials of catching an asteroid in a bag use one 10 m wide (S12).

**The light, and a body in its way.** Our spine ends behind its mirror, so the mirror is lit from one side. Where the body has to run
through the mirror (the port, and the growing ship's second and third pairs), light from one side would lose 18 to 41% in the body's shadow.
There the mirror has two slants, like a roof, and a film on each side.

## What stands on our disc and spine

**The spine stays bare and mirror-bright.** About a fifth of the daylight glances along it (plan 1.26), and anything standing up from
it would burn. What it has is flush: 34 hatches, the rail inside it, and between the two rings the still hub, 80 m of gap where small craft dock
with a spoked wheel turning on each side.

**On the disc's back**, eight of nearly everything, one for each town centre:

| What | Size | Why that size |
|---|---|---|
| The main hub | 300 m across, with a dome of 120 | the spine's end; the dome is a judgement |
| 8 piers, 16 berths | 530 m long | a ship of 400 m on each side |
| 16 cranes | reach 75 m | one on a rail at each edge of a pier, across the 10 m gap and a ship 61 m wide. The space station's arm reaches 17.6 m and moves 116 t (S7). Nothing here has weight, so a crane is built to reach and to stop a load. Belfast's yard cranes, 140 m wide, lift 840 t (S8) |
| 8 water tanks | 130 m across | a jump stopped halfway has 0.31 TWh to put somewhere: 8.9 million t of water, 30 C warmer |
| 8 air tanks | 100 m across | one ring's whole air as liquid, the hangars under the homes included (S9). The largest gas tanks on Earth are 100.6 m wide (S4) |
| 1 repair bay | 480 by 110 m, 100 high | the one hall there that holds air (plan 3.22.16), with room for a whole ship; the size is a judgement |
| 8 main engines | flat banks 110 m across | the drive pushes from the stern (plan 1.18); electric engines, the size a judgement |
| 8 cooling blades | 260 by 375 m | the disc's three reactors, the panels of plan 1.25 |
| 3 dishes | 70 m on masts of 120 | NASA's largest (S5). The masts let them see past the rings; three, so that one always sees any place round the ship |
| 150 hatches | | nobody on the plate is more than 243 m from one: 27 minutes hand over hand at 0.15 m a second (a judgement: no source gave a speed). A suit's spare oxygen lasts 30 (S6). Work out on a blade or a mast goes in a cart that carries its own air |
| Rails | four hoops and 64 spokes | the space station moves its arm and its carts on rails too (S7) |
| Painted figures | 200 m tall, and 60 on the piers | read from 72 and 22 km, by the road-sign rule of an inch of letter for every 30 feet (S10). The flag on NASA's rocket hall is 64 m tall (S11) |
| 64 yard arms | folded round the rim | they build the next ring on the other side |

The gateway, where transports come out of a jump, is a place in open space behind the disc and not a thing on it.

## What the generator needs for it

- **An order lists its rings,** each pair with its own size and the gap in front of it, where today it has one size and a count.
- **A still body:** a list of stretches, each from, to, how wide, and what it holds (nothing, a harbour, tanks, a mouth).
- **What stands on the disc is a list of fittings in data:** a kind, how many, how far out, which way. The piers, tanks and blades above are its first rows.
- **One rule for every ring:** as many town centres as it has pieces of eight blocks.
- **One joint for every pair:** a single record (below).

## Rings within rings: the fifth ship

The operator: "What if we nest rings within rings?" `node nested.js` works it out. Rings of 3, 5 and 8 pieces stand one inside the
other, each at its own speed, so every floor has your full weight, within a hundredth.

| | Ours | The nested ship |
|---|---|---|
| Homes | 33,682 | 64,002, or 1.90 times as many |
| Length of the rings | 5,420 m | 5,460 m |
| Rings | 2 of 64 blocks | 2 of 64, 4 of 40, 4 of 24 |
| Weight of ring for each home | 26,426 t | 22,370 t |
| How long the yard takes | 937 days | 1,507 |

- **Not quite twice the homes.** A metre of the two inner rings has as much floor as a metre of the outer one (3 + 5 = 8). But an inner ring as long as
  the outer one would tumble, so there are two short ones in its place, with gaps between.
- **The sky.** Another ring's hull hangs 851 m over the outer floor and 561 m over the middle one. It is 79 degrees wide, nearly half the sky from side to side,
  and slides past at 25 m a second. You still see your own floor curve up for 101 degrees each way. Only the innermost rings look like ours.
- **Daylight.** Lamps under each inner ring's hull make the day for the ring outside it: 31.5 GW, 105 of the 128 reactors that one for every 500 homes gives.
  The outer rings could have real sunlight instead, sent down the gap as a thin ring of light. The middle ones just miss: the beam spreads to 1,433 m, and the clear
  gap ends at 1,385.
- **Heat is what makes it hard.** The inner rings see only each other, never space. Their 30 GW has to cross joints between turning
  and still parts, to a still brim 8.5 km across, standing between the two halves of the ship. The largest joint of that kind tried on the ground carried 0.0003 GW.
- **No air between them.** Even turning the same way, air in the gap would drag with 0.5 GW; turning opposite ways, 302.
- **All the rings of one nest turn the same way,** and the nest beside it turns the other way. So the spins cancel, and neighbours pass slowly.
- **They cannot touch.** At worst, with stretch, heat, crowds, bending and a turning ship all added up, two rings wander 58 m toward each other where they have
  785, and 37 where they have 495.
- **Craft cannot drop out of the floor of an inner ring.** They would hit the next ring's glass at 90 to 114 m a second. So 30,320 homes, 47%, keep their craft at the still hub.
- **If one failed,** something let go from an inner ring meets the next roof 11 to 14 seconds later at that same speed. A whole middle ring coming loose would
  hold as much motion as 0.17 million t of TNT. So the inner rings need the best guarding on the ship.
- **Getting about,** roof to roof: 15 minutes from the outer ring to an inner one, 9 between the inner two, 16 to the other outer ring.
- **Dose near a star,** mSv a year: 49 to 55 in the outer rings, 70 to 78 in the middle ones, 67 to 73 in the innermost. Ours is 89 to 94.
- **How far it could go.** With every size from 2 pieces to 8 inside each other: 4.4 times one ring's floor, under a ceiling 270 m up.

### Stacked evenly

The operator, 2026-12-25: "it kind bugs me that they're not evenly stacked inside each other." The Orchestrator's answer: 64, 48, 32 and 16 blocks, each ring as long as it is wide in the same measure, all held round one still middle. `node spiral.js` works it out, and it holds.
The pictures named `even-...` in `shots.js` show it; those named `nested-...` show the first way, 64, 40 and 24.

| Blocks round | Across | Long | Homes in it | The floor moves at | A town centre every eight blocks |
|---|---|---|---|---|---|
| 64 | 4,685 m | 2,670 m | 16,841 | 338 mph | 8 |
| 48 | 3,524 m | 2,004 m | 9,746 | 292 mph | 6 |
| 32 | 2,362 m | 1,338 m | 4,332 | 239 mph | 4 |
| 16 | 1,201 m | 672 m | 1,083 | 169 mph | 2 |

Two of each, turning opposite ways across the ship's waist: 8 rings, 64,004 homes, 1,469 million t.

- **Better than the first way:** 8 rings and not 10; every step is the same 581 m; every ring turns against its own twin, so each level cancels by itself; every ring is held at the waist, by a still hoop that stands on the still middle.
- **Worse:** the next ring hides 99 degrees of the outer floor's sky, where it was 79. The tightest room between two rings is 495 m, where it was 785 and 495. The ring overhead weighs 200 million t, where it was 101, and holds 2.4 times the energy of motion. The ship weighs 2.6% more for the same homes.
- **The same in both:** nearly half the homes cannot drop a craft out of their floor, lamps make the day, and 30 GW of heat has to cross joints between turning and still parts. Real sunlight as a ring-shaped beam reaches an inner ring only if it comes in from both ends, and the disc stands before one of them.
- **It stays a sister ship.** Ours keeps its size and its open sky.

## The open middle, and a colony ship inside ours

Worked out 2026-12-31. **Decided 2027-01-01: the spine goes** (master plan 1.32). The operator, 2026-12-29, about the spokes: "They're between the two rings going to the center. No ships could fly through that with the nested colony
spaceships". `node middle.js` has the sums, and `node middle.js <folder>` draws them to scale.

Our middle is open out to 2,256 m from the axis, and 5,420 m long. The ships of the even nest, each flying by itself, fit in like this:

| Ship that comes in | Across | Long | Room all round |
|---|---|---|---|
| 48 blocks | 3.5 km | 4.1 km | 495 m |
| 32 blocks | 2.4 km | 2.8 km | 1,075 m |
| 16 blocks | 1.2 km | 1.4 km | 1,656 m |

- **With the spine there is no way in for them.** Small craft have a lane 1.4 km wide beside its light, but another colony ship would meet the spine's end and the mast.
- **The rings do not need the spine.** Its steel was there for one thing, the ship's turn once a day, and the still ring takes that at the rim with 2.7 times to spare (above, "The joint, part by part").
  The still ring then has no towers either.
- **The daylight needs another holder.** It is a strip along the spine today. Proposed: a tube of woven glass film as wide as the spine, lit from inside from the disc: about 510 t, where the spine's steel is 18 million.
  It draws back into the disc ahead of a ship that comes in, so the homes ahead of that ship keep their day; beside it they live by lamps. *Judgement:* 100 g a square metre, and 1 part in 100 of the light stays in it as heat.
- **Right through the ship** goes only without the disc, which closes the stern. It lets go and moves off first, since it can fly alone. At 5 m a second a 48-block ship is through in 32 minutes.
- **What it costs: the still way along the ship.** Without a spine the three still rings are not joined. People and goods for the bow ring ride through the stern ring.
- **Not worked out:** what holds the mast, its mirror and the two ends of the jump field; how steady a ship keeps itself beside a ring that passes at 147 m a second, 495 m away; who has the right of way.

## A ship that is the spine while it is there

Thought through on 2027-01-01, not decided. The operator, when the spine went: "Or we design a ship that's specifically designed to function as a spine. A role only the spine could fulfill? I don't know." `node spine-ship.js`
has the sums, and `node spine-ship.js <folder>` draws it. The question: what can only something do that is long, straight, still and in the exact middle?

| Job | What the numbers say | |
|---|---|---|
| **An engine ship** that pushes the whole mothership for a journey | It can be built: 1 km a second in a year takes 31 MN, 780 GW and 20 million t thrown out behind. But it pushes best from behind the disc, where its jets meet no home, and need be neither long nor in the middle. Between the stars we jump, and a jump pushes nothing. | a good tug, no spine |
| **A launching track** for craft and cargo | 565 m a second (1,260 mph) at the bow after 19 seconds at 3 g. That saves a craft 17% of its weight in fuel. A craft of 500 t that comes off it strikes like 19 t of TNT, with homes on every side. | not among homes |
| **A yard without weight** for the next colony ship | The disc's yard already builds rings at its rim. Inside, a ship of 48 blocks would shade three homes of four for 14 months. | no |
| **A long telescope** | How fine it sees goes by how wide it is, not how long. Mirrors on the big leaves' ends stand 31 km apart, 5.7 times our middle's length, and they stand in the dark. | no |
| **The ship's Sun** | Only a thing in the exact middle is as far from every home as from every other, and straight above all of them. Nowhere else can one thing shine over 32,000 homes alike. | **yes, this one, for the eye** |

**Recommended: a ship that is our Sun.** It lies in the middle with its stern on the disc, 5.4 km long and 300 m across, and its skin of woven glass film shines. The lamps are in the disc, whose blades shed their heat.
Overhead it looks 7.4 degrees wide, fifteen full moons side by side. It weighs about 14,000 t, a thirteen-hundredth of the spine: film 500, booms and hoops 1,500, a way for people along it 5,100, the glass ball on its front end 5,100, engines and crew 1,500.

- **The homes don't need it for their light.** That comes from lamps under the glass roof, decided on 2026-12-23, and takes 27 of a ring's 34 reactors. From the middle the light has to come through the roof, which keeps 28% of it: 38 reactors, four more than there are.
  A tenth of the day from the middle fits. It takes one reactor a ring more, and the tube then looks as bright as a sunlit cloud. (*Corrected the same day:* the first version had all the light come from it, and forgot the roof.)
- **For the people aboard:** the day gets a place it seems to come from. In the evening the light goes red and runs out toward the bow, and at night its skin can show stars, northern lights or fireworks, the same for every home. And the observatory the operator wanted for weddings and pictures is back, on its front end: the stars ahead, and both rings turning behind you.
- **Is the middle open when it is away? Yes, all of it.** Nothing stays behind but a coupling on the disc. It flies out at the bow in 18 minutes and waits beside the ship, for 76 t of fuel out and back. Big guests come in by night, when it is dark anyway; one that stays into the day shades the homes it stands over, and they live by lamps. Smaller craft need not ask: round it 2,100 m are clear.
- **It should not carry the jump field's far end.** A jump would then need it home and every guest out, and if it were lost, 32,000 homes could not jump. That end goes into the bow's still ring (master plan 1.32). Nor does an engine ship belong to it: a jump pushes nothing, so it needs no push.
- **Is it real?** Film that leads light along a tube exists, in small. This length doesn't. It is stiff enough: held at one end it sways once in four minutes, far from the rings' turn of 97 seconds. *Judgement:* every weight in it.
- **The smallest first step** is the shining tube alone, without engines: today the game's daylight comes from nowhere anybody can see. The same tube could also roll back into the disc and never be a ship; that is cheaper, and has no observatory.

## Spiral roads

The operator, 2026-12-25: "would we also benefit from having spiral ramps? That way someone could drive up, create their own gravity, and then make it to the static station maybe?", and "would we want counter rotating spiral roads?" Yes to both. `node spiral.js` works it out; somebody else worked it out anew.

- **Two roads fixed to each ring, one up and one down,** wound opposite ways, so that you always drive with the turn and your speed gives you back the weight the climb takes. They run from the homes to 350 m from the middle, outside the sunlight's beam. They stand beside the eight still towers with their lifts and do not replace them.
- **How fast you drive for your full weight:** 39 mph a quarter of the way up, 70 half way, 84 at most, 80 at the top. For one and a half times your weight 127 at most. "So, this kind of justifies having a really fast sports car."
- **How long it is:** 19.3 km (12 miles) and 2.4 turns round, 17 minutes. It feels like a slope of 6% all the way, if you keep your full weight. It is as much climbing as a hill of 1,135 m on Earth: 5.4 kWh for a car of 1.5 t.
- **Brakes are not enough.** A tire holds only as well as the car weighs. A car that lost its brakes at the top would reach the homes at 343 mph and four times its weight. So a rail in the road holds every car by magnets, and can stop it anywhere. The road's roof is clear glass, for in a closed tube you would see too little ahead.
- **At the top** you weigh 0.15 of yourself if you stop. A carriage takes the car over to the still station in 23 seconds, and there nothing weighs anything.
- **What holds it.** Sixteen ribs and a hoop round the spine, all turning with the ring: 0.96 million t with the roads, 0.22% of a ring. The steel works at up to 282 of 355 MPa. The road's belt is many cables side by side, so that one break never lets the road go. About 12,000 t of water keep the ring in balance against it.
- **Its shadow.** It stands at the ring's end, over the first rows of streets, where few homes are. 15 m from it the light leaning least loses half on average, and one place that it always shades loses 87%; from 150 m on nobody notices.
- **For cars, not for goods.** The still lifts carry those better.

**In the ship with rings within rings** a road can climb from floor to floor: 8.5, 8.1 and 7.3 km, 8 to 10 minutes each, and one more of 3 km to the still middle, 32 minutes in all. The best thing about it: every floor moves at the square root of its weight times its distance from the middle (a floor at 581 m moves half as fast as one at 2,322), and a driver who keeps
full weight does the same. So a car arrives at the next floor **at that floor's own speed**, 39, 44 and 49 mph faster than the ring it came from. A carriage on the next ring's edge takes 18 to 22 seconds to draw level and lock. The one hitch is the place, not the speed: the inner ring ends 666 m short of the outer one, so a bridge has to
reach along the ship, and it must give, for two rings can wander 28 to 37 m toward each other at the very worst and do about 0.7 m every turn. A still stop at every level, for the lifts and the road, works as well: 49 seconds from one to the next.

**At which end, and how one gets out (2027-01-01).** The sums above put the roads at the bow, beside the daylight's beam. With the middle open and the daylight in a film tube of 150 m (below, "The open middle") they stand at the stern ring's end, before the disc, where no ship comes in; their hoop, 342 m out, goes round the tube with 192 m to spare. The 16 ribs cross each road 39 times,
906 m apart at the homes and 148 at the top: there a small lift runs down each rib, and a pair of doors stands ready. The longest piece holds 40,770 m3 of air, and through a hole of 1 m2 two thirds of it is gone after 205 seconds (air leaves at 199 m/s). Folding towers are not needed: master plan 1.32.

**Not worked out:** how the ship shakes under many cars, how the thin parts age, and how a rib carries its lift.

## Two halls where the cargo moves

The operator, 2026-12-24, on the port's hall: "I feel like this industrial place would be perfect for livestreaming. Especially if the cargo actually gets moved around a lot. Idon't know how we'd justify moving a large amount of cargo but, it'd be great." `node traffic.js` counts the reasons, `node cargo-halls.js <town|dock> 2560 24 out.png` draws a hall of each kind.

| | Behind the docks, in the disc | Under a town centre, in the ring |
|---|---|---|
| Weight | none: boxes glide in trains of up to a dozen behind a small tug | yours: cranes, lifters and carts |
| Size | 50 m deep, all the way round | 220 by 142 m, 13 m high |
| Room for | about 238,000 forty-foot boxes | about 680, three high |
| What moves there | the next ring's parts: 2,259 boxes in and as many out a day, one every 19 seconds together | what homes send for and give back: a crate every 2.4 minutes in each town |

- **I would build the one behind the docks for the stream.** The large traffic really belongs there. A camera can hang still in it and always have something gliding past, and it costs the homes nothing.
- **The one under the town centre comes when homes get deliveries.** It is where a box's journey ends, a stair away from the town square, and every crate has somebody's name on it. All eight towns of a ring should have one, across from each other, so that their loads weigh against each other.
- **Where the traffic comes from.** The next ring weighs 445 million t. 239 of that is hull steel, which the yard lays straight from the melt, so nobody boxes it. The other 206, built in ten years, are 2,259 boxes of 25 t a day. The homes, with one crate out and one back each a week, make 9,623 crates a day, one every 9 seconds on the whole ship.
- **Every box stands for something in the game's books:** a part of the next ring, a harvester's load (100,000 t is 4,000 boxes), kilograms that somebody took from the stores or gave back, feedstock for the printers, soil, things to recycle. No box is there for show.
- **Goods are never moved to keep a turning ring in balance, only water is.** One box moves a ring's turning point by 0.13 mm. A thousand on one side would move it 130 mm, and the rollers are 150 away; 17,000 t of water pumped to the far side sets one full hall right. A loading list gives each new box the place that needs the least water.
- **A tug never blows gas.** It holds on to a rail and pushes against the ship. A train of ten boxes at walking pace takes 75 m to stop.

## Mars and the Moon, in our own ring

A floor joined to our ring turns with it, so nearer the middle you weigh less. The study asked whether one narrow floor of each kind could hang in
our ring without spoiling its sky.

| | Mars's weight | The Moon's weight |
|---|---|---|
| From the middle of the ship | 871 m | 384 m |
| Over the homes | 1,445 m | 1,934 m |
| Floor, 40 m wide | 5.5 km round, 22 ha | 2.4 km round, 10 ha |
| Weight, as a part of the ring's | 0.13% | 0.05% |
| Daylight taken from all the homes together | 0.1 to 1.1% | 0.2 to 1.1% |
| Daylight taken from the home right under it | 3 to 29% | 3 to 23% |
| Seen from the street | a line 0.9 to 1.6 degrees wide, about two to three full Moons | 0.8 to 1.2 degrees |
| The lift from the roof | 4.6 minutes, leaning you 10 degrees | 6.2 minutes, leaning you 22 degrees |
| A jump that rises 40 cm at home | 1.1 m | 2.4 m |

- **Yes, they fit.** All the homes together lose about a hundredth of their light at most. The homes in the floor's narrow shadow can lose a quarter if the light comes
  straight down, and about 7% if it leans 20 degrees along the ship. How the light will spread is not settled, so both are given.
- **Where they hang.** The Mars floor goes by the spokes, at the ring's inner end, where it shades least. If the spokes go (next section), it hangs on stays of its own. The Moon floor goes at the bow's open end, because anywhere else it would stand in the
  daylight on its way to the second ring.
- **What they are for:** training for Mars and the Moon, and sport and play at low weight. Light weight does not keep a body strong, so nobody should live there (S14).
- **What feels odd.** Jogging one way round makes you 10% heavier on the Mars floor and 24% on the Moon's; the other way, as much lighter. Something you drop lands 9 to 14 cm aside.

## One way to hold every ring

The operator: "Couldn't we also like standardized the distances between rings. Use giant magnetic gears/docking clamps to keep everything perfectly separated and
stable during maneuvers." And, on the pictures: "is there some way of getting rid of the cables connecting things? Other tech?" `node link.js` answers both with one
joint, the same for every ring of every ship.

**Yes, the cables go.** Between the two rings of a pair stands a hoop that does not turn, joined to the spine by eight still towers. Both rings float on it. Each ring's 112
spokes and 37 lift shafts go, and the flower needs no lines, because its keels hold themselves (below). Bare spokes and shafts would have stopped 48% of the daylight on its way to the
second ring; the towers stop 6%.

**The joint, part by part:**

| Part | What it does | What it is |
|---|---|---|
| Magnets | carry the ring and hold the gap | An upright plate on the ring's end wall stands in a slot of the hoop, with permanent magnets on both faces. Superconductors face half of them, 30 cm away. A superconductor holds a magnet where it is with nothing steering it (S27) |
| Loops of copper | hold the ring if the superconductors warm up | They face the other half of the magnets, which change along the way. The ring's own movement makes them push back, with no power, as in Japan's maglev (S31) |
| Rollers | catch it if the loops fail too | 15 cm from the plate, half of the magnets' gap, as in real magnetic bearings (S35) |
| 16 great wheels | tie the two rings' speeds together | 78 m across, magnets for teeth, lying flat between the two walls and touching neither |
| Clamps | lock a ring that stands still | For building, for repairs and after damage, and for the cars that change rings. Never on a turning ring: ours holds 1.4 TWh of motion |

- **What it holds.** When the whole ship turns once a day, each ring pushes on the hoop with up to 666 kN a metre, along the ship. The superconductors hold 1,807 before the plate meets a roller,
  so 2.7 times that; the loops hold 1.4 times. Twenty of the 64 stretches side by side may be dead. The rollers can carry a ring only while the ship follows its star.
- **Why at the rim and not at the spine.** Held on a 60 m bearing at the hub, the same push would be 19.3 million tonnes-force. At the rim the lever is as long as the ring is wide.
- **The magnets close centimetres, not hundreds of metres.** The hoop brings the two rings within reach of each other. Inside a nest it stands on still arms from the hub.
- **What the wheels cannot do.** A wheel rolls between two walls, so it passes a push on one ring to its twin, and both slow or speed up together. A push from outside on one ring only
  would set the still parts turning. Undoing a pair left 1% uneven would take jets 22,000 t and as much energy as eight jumps, so a pair is only ever spun up and braked against itself.

**One rule for sizes.** Each ring is made of whole pieces of eight blocks, and every pair has the same 80 m gap, the same slot and the same standard turn.

| Blocks round | Passes the hoop at | Asks, of the 1,807 kN a metre it holds | Floors sway during a turn by |
|---|---|---|---|
| 8 | 57 m/s | 10 | 0.08% of your weight |
| 24 | 95 | 83 | 0.14% |
| 40 | 121 | 191 | 0.18% |
| 64 | 152 | 666 | 0.22% |

- **A gear of 5 to 4** wants each ring to be 0.64 of the one outside it: 41.0 and 26.2 blocks inside our 64. That breaks the pieces of eight, and each piece is one town centre with its homes.
- **So keep 64, 40 and 24.** Even with 5 to 4 the 40-block floor weighs 0.98 g and the 24-block 0.92. With 19 to 15 and 13 to 8 both are within 1% of 1 g. A magnetic gear's teeth are only how many
  magnets stand round each rim, so 19 to 15 is as easy to build as 5 to 4.
- **Rings of different sizes need no gear for balance,** because each has its own twin. A gear between them would only keep their timing for cars and shows.

**Turning the ship with no fuel.** The two rings are giant gyroscopes that cancel. Leaned a little, opposite ways like scissors, they no longer cancel, and the whole ship turns to make up for it.
The space station steers with gyroscopes too, four of them (S32).

| Turn | Each rim leans by | Floors sway by | The hoop carries |
|---|---|---|---|
| Following its star, once a year | 7 mm | 0.0006% of your weight | 1.8 kN a metre |
| Half a turn in a day | 1.3 m | 0.11% | 333 |
| **One turn a day: the standard** | 2.7 m | 0.22% | 666 |
| Half a turn in an hour | 32 m | 2.7% | 7,986: far past the magnets |

- **So the ship has a standard turn: facing about takes 12 hours.** It is the same turn that the one-day orbit asks for (plan 1.19). Electric engines would throw away 5,155 t and use 644 GWh each time.
- **Which way it turns.** Leaning opens the gap on one side of the ship and closes it on the other by 5.4 m; a quarter of the way round it does not change. The wheels stand there, in two halls of eight, so the ship
  turns about the line square to the one through both halls. To turn about another line the wheels let go, the still parts are rolled round, and the wheels take hold again.
- **The other ships.** The growing ship's largest rim would lean 2.6 m for a turn a day and the port's 1.0. The factory's small rings are too light for its 60 million t (they would lean 8 m), so its engines turn it.
- **The 436,000 tonnes-force a bearing** in the plan is for that daily turn, on two bearings at the ends of each ring's hub. With the hoop there is no such bearing.

**A place to visit.** The gallery on the hoop is 70 m wide and nothing in it weighs anything. A ring's wall goes by on each side, one each way, at 548 km an hour: a block of homes every second and a
half, a town centre every 12 seconds. A car that changes rings lets go of one, brakes along the hoop for 152 seconds and speeds up again to meet the other: 5 minutes from rim to rim,
where the way over the hub takes about 16. Floor to hub takes 5.8 minutes, where a spoke lift took 8.2.

**As data, when it is built:** a ship is a list of pairs, each with its blocks round, its rows and the gap in front of it. The joint is one record for all of them (gap, slot, clearance, magnets,
rollers, clamps, wheels, standard turn). Everything else follows from the two.

**What it weighs.** The hoop with its wheels 5.6 million t, the two plates 8.4 and the wheels' teeth on the walls 2.6: 17 in all, 1.9% of the rings. The spine can lose about 18 of its steel, which was only there to
hold the rings against each other. So it comes out about even.

**What is not proved.** Superconductors carry flywheels today, and nothing near this size. The field has to be very even all the way round, or they warm up; no source gave a figure. How the hoop itself bends has not been worked out.

## The sail: an open flower of coloured film

The operator, shown the first drawing of a flower with depth: "I really like this as an even larger one. However, all of these seem flat. Could we add some 3D dimensional shape them? What's our justification for them? Their structure? What about harder armored sections for the static ship on the front?"; "A large shape will make it more
easily visible in space from all directions. More chances to catch light and flicker showing a glint in the distance."; "Can we make the petals look like stained glass?"; "Like if they were small replaceable sections if they got damaged?"; "We need to look at this from a peace time to war time. To stationary to flying forwards where the disc is."
`node flower.js` sizes it, `flower-draw.js` draws it. An idea, not decided.

- **What it is.** 39 leaves of coloured film, 28 km across, in three crowns of 13: gold, violet and rose. They grow from the still collar behind the disc's lotus and sweep back toward the star, each along an arc of a circle, 14.3, 11.0, 8.3 km long. 568 square km of film; the star sees 312. Nothing in them turns.
- **Why there, and not round the rings or ahead of the bow.** A craft let go from a home flies straight out at 152 m a second. With leaves round the rings it would be among them after 35 to 74 seconds; ahead of the bow they would stand in the daylight's way and need a mast 2 km longer. Behind the disc they stand
  387 m behind the last door, so a craft let go never meets one, whether it can steer or not. It would have to drift 50 m a second toward the stern; the lotus's own towers come sooner, at 3.5. `flower-elsewhere.js` keeps the sums of the two places that lost.
- **The way to the docks** goes out for 80 seconds and in between the ends of the gold leaves, 4.8 km apart, marked with green lamps.
- **No still ring of its own.** The disc does not turn, so its collar is that ring; it only has to reach back 140 m farther. When the disc leaves alone the folded leaves go with it. The rings keep their own reactors, and nobody aboard lives on the leaves' power.
- **An arc, and no dish.** A dish would gather the light in the lane that ships take to the docks. An arc, rounded across as well, spreads it: next to nothing there with the star on the axis, up to 16% of sunlight with it 10 or 23.4 degrees off, where leaves flat across would send 1.6 times. An arc is also the one bent line that can slide into itself like a telescope.

**What it gives: as much as the yard needs, and no more.** Cells stand only on the inner part of each leaf, out to 7.8 km and only where no other leaf shades them, because a cable's weight grows with the square of its length. With a cell that lets a quarter of the light through and has already been made (10%, S42) they bring the ship 11 GW as far out as the Earth. The next ring's steel wants 10.3 for ten years. The rest of the leaf is
plain coloured film. (Cells on all of it would give 33 to 50 GW, for far heavier cables.) The panes of a row stand one after another, like a battery's cells, out to the edge and back, so the film needs no wires (checked again 2026-12-26: the ten wide cells this counts on cannot carry their current; [master plan 1.33](../../../design/mothership-master-plan.md) has the narrow ones that can, and what is still to be worked out here); boxes in the keel lift what they bring to 20,000 volts, and closed flat cables of up to 320 t a leaf take it to the ship. The leaves' stems shade 11% of the lotus's own cells, and the ship can spare that: it needs 3.6 GW near a star and the lotus still gives 6.4.

**A pane is 3 by 3 m and one person can change it.** "And they'll get smaller from there. So it seems like 1 person with proper equipment could fix it." Film, a hem of tape as thin as foil, and four flat clips at its corners: 200 g, about as much as a telephone. Panes hang in a net of tapes with a stronger one every 12 m, which holds 3,000 N, so a tear ends at the next tape. 63 million panes. If each lasts 30 years (judged, not known), one wears
out every 15 seconds, 1.2 t a day, so drones do most of them. A drone is a bar as wide as a pane with two rolls: it creeps down, winds the old film up ahead of it and lays the new one behind it.

- **A pane with cells cannot be switched off,** for it makes 1.0 kW as long as light falls on it, at a harmless 10 V. So its row is short-circuited at the keel first, which leaves no voltage between its ends; a dark foil goes over the pane; and only then are the clips opened. In 2007 Scott Parazynski mended a tear of 80 cm in an array of the Space Station by hand, in a spacewalk of 7 hours and 19 minutes, while the array was making power (S44).
- **Nothing in the film may be thick,** for in the folded pile it lies on itself thousands of times. Frames a centimetre thick would fill thousands of containers. With tapes like foil, clips of half a millimetre, the boxes in the keel, and a fold every 2.35 m so that no clip lies on the last one, a leaf's film takes 33, 19, 9 forty-foot containers by its size, in a row at the leaf's foot; 793 for the whole flower.
- **The keel** is a truss of carbon tubes, 150 m deep at the foot and 25 at the end, 3,300 t for the longest leaf with all it carries. It slides into itself in 15, 12, 9 pieces, down to a sleeve 1,050 m long, in 2.5 hours at walking pace, and the ship begins no turn meanwhile. Ribs of thin carbon tube hold the film out sideways; they press flat and wind on reels. NASA has flown such booms 7 m long (S45).
- **How much it moves:** the longest leaf's end sways once in 14 minutes, and light, tide, warmth and the start of a turn shift it by up to 24 m, or 41 sideways. Every leaf's foot stands on a soft slide with dampers, or the turning rings could shake its end by metres.
- **What it all weighs:** 89,000 t of leaves, 104,000 t of sleeves and 1.0 million t of longer collar: 1.2 million t, 0.1% of the ship.

**What the homes notice.** Inside, nothing: the disc stands between. Outside, the coloured light runs past the ship from 5.3 km out, so a craft that has just been let go flies into it after half a minute and is bathed in one colour after another. The dark hulls get only what the film scatters, 100 to 220 lux, about as much as a living room in the evening. With the star
off the axis some of the coloured light itself slides over them. The warm leaves hide 5 to 10% of what a hull sees, and the cooling the ship has to spare falls from 18 GW to about 15.

**The armour at the bow.** 12 flat petals of steel on a still ring of their own: 30 million t, 3.1% of the ship. The ring does not touch the turning one; 8 still arms from the spine's end hold it, each a wedge of two lattice booms, because the petals pull it ahead with 39 MN while they swing. The arms take 2% of the homes' daylight. Open, the petals stand between the daylight's beam and the first doors and touch neither. They shut in 45 minutes to a low cone over the mast; then the homes live by lamps.

- **What 10 cm of steel stop:** a stone of about 3 cm at 20 km a second. In two layers with a gap, as drawn, they stop more for the same weight (S24). A heavy gun they do not stop.
- **How craft leave while it is shut:** as always. The petals cover no lock in the rings' floors, and the turning throws the craft off: 72 a minute from both rings. Large ones leave from the docks behind the disc. For what is parked in the middle each petal has a gate of 60 by 40 m.

**Four states of the ship:**

| | Standing at a star | Under way |
|---|---|---|
| **Peace** | flower open, bow open, daylight in the homes | flower away (2.5 hours) before a jump or a quick turn; bow open. Between the stars there is no light for it, so it stays away |
| **Danger** | bow shut in 45 minutes; the flower goes away if there is time. If not, it is let go, as below; that costs the yard its power and no home anything | bow shut, flower away, and the disc, 60 m deep, turned toward the danger |

**Letting the flower go.** In a surprise attack there is no time to put it away. The drives in the sleeves then push each keel out over its foot, no faster than the thin ribs bear: 0.28 mm a second more each second. After 46 minutes all 39 leaves are loose, as the bow falls shut, and drift off at 0.76 m a second, 7 km in three hours. None meets another: `node flower-draw.js` looks. From behind, bright and slowly rolling, they hide the ship; from ahead they hide nothing. After the fight tugs can fetch back the whole ones: after a day they are 65 km away. New film is needed only for what is torn.

**Which end goes first.** The ship crosses between the stars by jumps, which push nothing, so it may face as it likes, and the disc may lead. Its engines are weak for its size: with every reactor they push with 820 kN, 27 m a second in a year for 860,000 t of propellant, and the spine does not care whether it is pushed or pulled. They stay on the disc's back, where their jets
blow away from every home: the ship speeds up bow first, turns round in 12 hours by leaning its rings, and brakes with the disc ahead. Their jets may spread by up to 47 degrees before they touch a leaf, and the way to the docks is shut while they burn. Engines on the disc's rim could pull like a locomotive, if they are turned outward by as much as their jets spread: 3 degrees for the finest engine tried, 70 for a common
kind (S43). But then the jets run past every door, and about half of all craft let go would cross one.

**From afar** it is as bright as a star of 0.6 from a million km, seen from the star's side, and the eye finds it out to 12 million. **Still leaves do not flicker.** A flat mirror of 300 by 300 m at a leaf's end, slowly turning, does: its flash is about as bright as Venus from a million km, each time its beam sweeps past.

**The first rung, if it is built:** one rose leaf, 8 km long, before the other 38.

**What was drawn before it:** a bell of ribbons from the mast to the disc's rim that made power at 100,000 volts, where the highest flown near the Earth by 2003 was 160 (S36). Dropped: its live ribbons hung where craft fly, and its 228,000 amperes had to cross three turning joints (smelters run on more, S37, but not through such joints). Then three open wheels of blades ahead of the bow, as in NASA's studies of the 1970s (S26). Dropped: they were flat and
showed nothing from the side. **Gold metal is not the best choice** for any of them: it swallows blue light and weighs seven times as much as aluminium, and the film itself is amber (S25).

**He was right about the size a sail needs to move the ship.** To gain 1 km a second in a year:

| | Sail across |
|---|---|
| The nested ship | 2,748 km |
| Our whole ship | 2,188 km |
| Our disc alone, made beefier | 754 km |
| A freighter of 200,000 t | 32 km |
| A yacht of 2 t | 100 m |

The Moon is 3,475 km across. A sail that size would give our ship 2.6 km a second in a year. The flower gives it about 6 cm.

## The lotus round the disc

The operator, 2026-12-24: "steel skyscrapers in petals around the disc? Like a lotus flower. Could even be layered.", and "What are we doing about gravity on the disc?" Shown it with a flower of life on its face: "I prefer this one". `node lotus.js` sizes it.

- **Two crowns that turn give the disc weight.** Each is a hoop round the rim with 8 petals of 21 towers, 276 to 987 m long, that hang outward, so "down" is away from the ship. One turn in 110 seconds: 81% of Earth's weight at the top, 114% at the lowest floor. Together 24.7 square km of floor.
- **Two, because one alone would hold the ship like a gyroscope.** Equal and turning opposite ways, their spins cancel, and the disc can still turn, jump and leave the rings.
- **About 1 km is as long as a turning tower should be.** Longer ones weigh too heavily at their lowest floor, and the hoop above them fills up with steel.
- **The long petals stand still behind the crowns,** two layers, up to 2,800 m long. Nothing in them weighs anything, so they can be thin. Near a star their backs carry solar cells: 7.1 GW, by fixed wires. With real sunlight in the homes the ship needs at most 3.6, so every reactor can rest.
  Between the stars the same petals shed 35 GW of heat, where all 68 reactors have 20.
- **What a tower without weight is good for,** besides cells and cooling: docks' arms, telescopes, aerials, workshops for very long things, and halls for flying.
- **The disc's back has a flower of its own:** the still petals' cells in coloured coats, from pink to violet, which costs a twentieth of their power (S30), round the harbour with its 8 piers.
- **What it weighs:** 42.2 million t, 4.4% of the ship. Each jump costs that much more.
- **If something breaks:** a hoop is 16 strands, and with one gone the rest carry 421 MPa in a steel that stretches at 690. A tower hangs on four hangers, any two of which hold it. A tower must never come off: nobody has shown that the magnets would hold a crown that is out of balance by one.

**The face,** toward the homes: a flower of life so large that only six of its dots are in view, because a finer one was "a lot of detail in a small spot". Thin gold lines on deep blue, and the six dots are stars. By day the gardens light it, at 38% of their own brightness, for no power. At night it glows by itself, for 307 kW:
"It won't always face a star." From the last street it fills 47% of the sky. Smaller patterns inside the fields are for those who come close, in nearly the same colour as the field, so that from afar it stays calm.

**The ship's name,** UHS KINTSUGI:

| Where | Letters | A good eye reads it from | Anyone, easily, from |
|---|---|---|---|
| Round the disc's rim, 4 times | 180 m | 124 km | 41 km |
| Along each ring's hull, 4 times round; it faces you again every 24 seconds, and every second one stands upright for you, whichever side you look from | 280 m | 193 km | 64 km |

A good eye reads a letter 5 arcminutes tall (S41); 15 for easy reading is judged. Both lie in the disc's shadow, so their letters shine by themselves. The name was on the sail's blades too; on the flower's leaves it would be cut off or stand on its head, so it is not there.

## Lamps on the outside

The whole ship should be easy to find your way round "in pitch black with no sun". `node outside-lamps.js` places every lamp. Steady, never flashing, one every 50 m along cords and edges and a brighter one on every tip.

| Colour | Means | Pattern, for those who cannot tell the colours apart |
|---|---|---|
| White | the shape of the ship: what stands still | one by one |
| Amber | it moves or turns | two by two |
| Green | an open dock or door; dark when it is taken | two rows that run in toward it |
| Red | keep away: engines, thrusters, mirrors | four in a square |

6,435 lamps take 11 kW, 78 of them on the tips of leaves and petals (with the towers on the rim, before 2026-12-26, it was 7,481 and 29 kW). By the rule for ships' lights at sea (S40) one lamp is seen from 7 km and a tip's from 32. All together the ship is a glow wider than a full Moon out to about 763 km, and from ahead its face is a star from about 6,700. The pictures draw the lamps larger than an eye would see them.

## Facing the star, and the opening shot

The ship stands with its disc to its star and its open bow away from it. `node facing.js` works out what that asks.

- **Pointed exactly at the star, over the equator, it would cost fuel.** The Earth's tide twists the ship the same way all year; leaning the rings takes that up for 17 days, and then engines would throw away 147,000 t a year.
- **The cure is free:** keep the ship's axis in the plane of its orbit, as near the star as that allows. Then the twist only swings to and fro, and the rings lean 9 cm to take it up.
- **Over the equator** the star then stands up to 23.4 degrees off in June and December, and the Earth's shadow comes on 94 days a year, for 72 minutes at the most (S39).
- **In a one-day orbit that leans 23.4 degrees,** into the plane in which the Earth goes round the Sun, the star stands right behind the disc all year, and there is a sunrise over the Earth every day. Seen from the ground the ship draws a figure of eight over its place. This one is recommended, and not decided. The
  plane drifts by nearly 2 degrees a year, so the ship takes its place afresh each time it comes back from a jump.

The five stills of the opening shot (`opening-1-moon` to `opening-5-day` in `shots.js`): the ship black before the full Moon with only its lamps showing, the Earth's dark side, first light, the flower opening from a bud, day. The first is seen from the sunward side, because a full Moon stands opposite the Sun, through a long lens from
about 1,900 km. The stars, the Moon's face and the Earth's ground are the game's own data. The city lights are drawn where the cities are, and the clouds are made up.

## The arrival, one film with two ends

The operator, 2026-12-25: "a 3 second fly in from a far distance to the front of the undeployed solar sail mothership. Sit there for 3 seconds in the front slowly flying across. See ships flying in/out. The rings rotating. Then 3 seconds, probably more (figure out the best pacing for everything) flying around the ship quite close as the solar sails are deploying way faster than the hours it takes. We could say it is a time lapse. ... By the time we finish the full loop we get clearance to dock and fly in." And, the same evening: "We have the fly around back to the front and then it zooms in on the player home into the player body. We could introduce the astral ghost this way too."
`arrive.js` is the whole film as lists: the camera's path, the craft, those that wait for a berth behind the disc, the hangar, the fall into the bed and the lines of text. `node arrive.js home` (or `dock`) prints how fast the camera turns and how near it comes to everything. Three scripts share the way home: `view.js` draws it up to the ring's open end, `home-dive.js` traces the street, the home, the sleeper and the waking, and `ghost.js` lays the hands, the sparkles, the mist and the eyelids over both. `node clip.js arrival <folder> 960 2 half` runs all three for every second picture, without `half` for all of them; `arrival-dock` is the end in the hangar.

- **The same 20 seconds, then two ends.** 3.5 s of flying in from 150 km, 4 s across the bow from 20 degrees above, 12.5 s once round while the leaves open. Home (28.5 s, 684 pictures): 2.6 s of diving at the bow, 3.2 s over the street and down through the glass roof, 2.7 s of sinking in, dark and waking. The hangar (31 s, 744 pictures): 2 s of the whole flower, 9 s along the ship, between two leaves and in.
- **The ring's turn is set back to front:** the home has to lie under the camera when it arrives, so the turn at the film's start follows from that (`START`).
- **The leaves open 732 times as fast as in truth, the rings and craft go 6 times as fast.** At the leaves' pace a ring would turn 7.6 times a second.
- **The path is one orbit round a middle that moves,** joined by a line whose speed and change of speed never jump. The horizon stays level, the camera turns at most 38 degrees a second on the way home and 35 to the hangar. It stays 21 m from the nearest craft, and it goes in 162 m from the bow's petals.
- **A craft that waits for a berth at the harbor stands where its number and the clock put it,** nothing else (`waiting`), and so does everybody in line for the shared world, a shuttle each, in the belt round the rings (`line` in `loop.js`; the film shows 1,356 of them). So every computer can work it out for itself, and nothing need be sent. That is meant for the game.
- **What is made up for the film:** the hangar in the disc's back, the kinds of craft and how many fly; the home with its bedroom under glass, the garden, the people in the street and the sleeper. The ring's own glass roof is left out over the home, because its shape isn't chosen. **What is missing:** people in the rings, who would be a tenth of a point wide on a 1080p picture, and windows in the hulls' sides, which the ship hasn't got. One looks in through the open bow.
- **A picture takes** 8 to 9 s and 0.65 GB at 960 x 540, 17 to 21 s and 0.83 GB at 1920 x 1080, on one core of an i7-8700K (`view.js`). A traced picture of the fall takes 57 to 215 s of one core at 960 x 540 and 0.44 GB, measured while a build ran beside it. The whole waking is one wide picture, because the eye only turns there; its 37 pictures are cut out of it.

**A shuttle for every player** (`shuttle.js`, its drawing `shuttle-sheet.js`; the plan is [vehicles-and-flight.md](../../../design/vehicles-and-flight.md) section 8). The craft is one list of numbers, and the film's traffic, the hangar and the line round the ship draw the same one. `node view.js in-line 1920 out.png` shows it from inside the line. Sources, read 2026-12-26:
- Heat shield: [NASA's poster on TUFROC](https://ntrs.nasa.gov/citations/20190030273) (2019-08-26): reusable at "2900+ °F" (about 1,590 °C), tested three times for eight minutes each; the X-37B's leading edges are made of it. The plan stays at 1,500 °C. The nose's heat by Sutton and Graves, as in [leaving-the-ship.md](../../../design/leaving-the-ship.md); the air above 86 km by a simple curve, so the number of passes is good to a third or so.
- Air and food: 0.84 kg of oxygen a person a day ([NASA, 2023](https://ntrs.nasa.gov/api/citations/20230013896/downloads/Logistics_BeyondLEO-ASCEND2023-Pres.pdf)) and 2.39 kg of packaged food ([ICES 2019](https://ntrs.nasa.gov/api/citations/20190027563/downloads/20190027563.pdf)), both as a search quoted them.
- The beam: the [Army's 50 kW class laser on a Stryker](https://www.army.mil/article/260538/directed_energy_weapon_system_points_toward_the_future_of_warfare). That a third of the power becomes light is judged; the sources don't say.
- The engines' 370 s and the speeds between Earth and the ship: leaving-the-ship.md 2.2 and 2.4. Every weight in the list (`KG`) is an area or a volume times what such a part weighs today, judged, with an eighth on top.

**The same ship as a loop for the website's front page** (`loop.js`): the camera stands still, the ship is on one side, and the other side stays dark for the page's words. An eighth of a ring's turn takes 12.1 s at its true speed. Every eighth is drawn like the next, a tram moves on by one block and a craft to the place of the one ahead, so the picture after 12.1 s is the first one again, point for point. `node clip.js loop <folder> 1920 2` draws it (`loop-tall` 720 for a phone held upright), and `node loop.js files <folder> <name> 4` makes the small files and measures the seam. A picture takes 18 s and 0.8 GB, the upright one 11 s and 0.7 GB.

What the game needs for the same shot, in rungs: [master plan 1.33](../../../design/mothership-master-plan.md).

## The residents' mining craft at an asteroid

`node asteroid.js` works out the second scene (`asteroid` in `shots.js`): the open bow toward the Sun, a very large rock ahead, the Earth behind.

- **The rock** is 4.0 by 2.8 by 2.4 km, 38 billion t, 40 times the ship. Nobody brings such a rock to the Earth: the ship goes to it and flies along.
- **The ship circles it,** at half a metre a second, once in 35 hours. It cannot hang still, for it would fall into it in 6 hours.
- **The ring throws the craft for nothing.** A door lets go at 152 m a second, and the 6.7 km to the rock take 44 seconds. One tug a home, 33,498 of them, out within an hour. Each comes back with 10 t in 20 minutes, on one tank of water (193 kg of 200).
- **One trip of them all** brings 334,980 t of rock, 90,947 t of it iron. The sums from rock to finished part are in [ore-to-parts.md](../../../design/ore-to-parts.md).

## The disc made beefier

The operator: "I almost want to make the disc beefier. Make it an instrument of war/exploration/recon/etc." And: "So that means that the drums would have to be able to stay linked in unison without the
main disc." They do: the hoop holds them whether the disc is there or not. `node vanguard.js` sizes the disc.

| | Today | Beefier |
|---|---|---|
| Across | 4,755 m | the same |
| Deep | 60 m all over | 620 m at the core, 260 at the shoulder, 80 at the skirt |
| Weight | 30 million t | 113 million t |
| Reactors | 3 | 8, 2.4 GW |
| Berths for ships of 400 m | 16, outside | 16, inside the shoulder |
| Small craft | | about 1,632 |
| Who lives there | crew in still homes | up to 1,357 people in two small rings at 1 g |
| A jump of the whole ship costs | 1 | 1.08 |

- **It is a scout and a fighter, not a shield.** The homes stand behind its thin skirt, which would stop nothing big. It keeps them safe by meeting a danger far away. *The first version claimed it could
  stand between danger and the homes; the check showed it cannot.*
- **Armour only where it matters:** 1.3 m of steel and 7 m of water round the crew. Everywhere else two thin plates break up small things and let big ones straight through (S23, S24).
- **Eyes.** 16 telescopes on its rim work as one 4.8 km wide. From the Earth, an egg on the Moon would be one dot to them.
- **Light as a tool and a weapon.** A 300 m mirror puts 1.2 GW into a spot 0.8 m wide at 100,000 km, and a centimetre of iron boils away in a third of a second. Against something that dodges at 1 g the light stays on one
  spot only within 19,000 km.
- **Its limits.** Facing about takes 52 minutes on rockets, burning 28,000 t of fuel that takes 3 days of all its power to make, or 9 hours on its reactors. Its water can take the heat of a fight for 87 hours, or a stopped jump's, but not both.
- **On its own** a hop of one light-year costs it 40 GWh against 359 for the whole ship: 17 hours of its reactors.
- **With it on,** the rings lean 3.0 m to turn the ship once a day, where they lean 2.7 with today's disc.
- **Rules that hold:** fleet weapons know a fleet badge and never fire at one, nobody holes a fleet ship, and on a Peaceful server nothing is damaged.

## What our ship weighs

The first version of this study said 0.92 billion tonnes. That left out the spine and the disc's tanks. Added up again on 2026-12-24:

| | Million tonnes | From |
|---|---|---|
| Two rings of 64 blocks | 890 | hull 474, floor, soil and what stands on them 310, roof 103, air 5: the generator, on the ring of 64 (branch `claude/ring-centres`); `ships.js` gives 890 for its 892 |
| The spine, its wall 0.46 m | 18 | below; the generator still draws 0.35 m, 14 |
| The disc | 30 | plan 1.24; the generator counts its bare frame, 27 |
| The disc's tanks, full | 12 | 8.9 of water and 3.2 of liquid air |
| **All of it** | **951** | 0.95 billion tonnes |

A hop of one light-year at 0.35 kWh a tonne (plan 3.22.7) then takes 333 GWh, and a stopped one warms the tanks' water by 32 degrees, not 30. The ship in the game weighs
**0.91**: rings of 63 blocks, a thinner spine and empty docks. Not counted in either: the mast (0.004%), the ships at the docks and the people.

## Two corrections to the plan for our own ship

- **The spine's wall is 0.46 m of steel, not 0.35.** The 0.35 (plan 1.19) carried rings of 350 million t. Ours weigh 446. Steel in the spine goes from
  14 to 18 million t; its width stays.
- **The film beside our bow must stand 5 degrees ahead of the mirror, not level with it.** The squeezed light leans 5 degrees on its way in as well.
  From straight abeam, some of it would land on the first 100 m of the spinning bow ring.

## Not settled

- Whether 60 m of wall and 1,000 m of works are right for the factory: no furnace or tank has been sized.
- How the thin spines sway. The structural pass (plan 1.26) has still to do this for our own.
- How fast a person goes hand over hand in a spacesuit.
- **The crowns:** how magnets hold one toward the middle when its load is uneven, how much the still petals sway (about 12 m by our sum, where 45 are free), and steel towers of 1 km with air inside.
- **The flower:** how film this thin folds, unrolls and charges up in space (the largest sail flown that we know of, Japan's IKAROS, was 14 m square, S17), how long it lasts when small stones go through it, trusses of 14 km (the longest stiff mast flown was 60 m, S45), and closed cables at 20,000 volts (160 is the highest flown near the Earth by 2003, S36).
- Who lives in the smallest ring for years, and how they feel: no one has tried 1.8 turns a minute for long.

## What the check found

Every figure above is after the corrections. The first version had the spine sized for a lighter ring; a mirror lit from one side with
the body in its light; gaps too narrow for the leaning beam; the small rings' building times worked out with a full rim of heads; no source for the
factory's power; hatches checked only part of the way to the rim, four of them under homes; cranes that reached the ship but not across it; the weight you gain
by walking called a push to the side; a floor's lean taken along the ship, where it is straight; no repair bay and no engines on the disc; and lengths that
left out the blades and dishes.

**The nested ship, the joint, the sail and the beefier disc were checked twice more.** The first of those checks refuted a sail made as a mirror for the bow, wheels that would have put an uneven pair right by themselves, the disc
as a shield, and magnets that held only toward and away from the middle, where the pull is along the ship. The second found magnets with poles too far apart to hold (6 m; they are 2 now), copper loops facing a field that
never changed, so they would have pushed nothing, rollers so close that every daily turn would have touched them, the disc left out of the sum for leaning, half the joint's weight not counted, a sail said to come out in 6 hours
where it takes about 18, and wires that would have melted. That the ship can be turned by leaning its rings stood up to both.

**The lotus, the new sail and the way the ship faces were checked on 2026-12-24.** The check found wheels turning opposite ways that would have met, an orbit said to stay in its plane that drifts, a tide's twist that left out the spine and the tanks, a lost tower the
magnets were wrongly said to hold, a hoop of four strands that would have stretched with one gone, the mirror's beam drawn in the wrong place, a time to come out that forgot the letting out, a cut blade's path worked out without its ties, and reactors said to rest
farther from a star than the petals' power allows. All are mended above. The spins that cancel, the full weight in the towers and the letters' distances stood up to it.

**The flower and the bow's petals were checked on 2026-12-25.** The geometry held: no leaf meets another, the lotus, the daylight or a craft let go from a home. The check found cells on every square metre, whose cables would have weighed more than the leaves (so cells stand only on their inner part now); a leaf's rounding
left out of its film and its ribs; clips that would have lain on each other in the folded pile, 575 containers for one leaf; cells behind other leaves; a still ring at the bow with nothing to hold it still, then with arms too weak along the ship; petals 29 m too narrow at the foot; leaves that sway in time with the turning rings; and a longer collar and sleeves nobody had weighed. All are mended above.

## Sources

Read through a web search on 2026-12-23, its summary and not the whole page, except S1.

- S1: Globus and Hall (2017), as read for [the mothership plan](../../../design/mothership-master-plan.md), section 3.17.
- S2: MSC Irina, 399.9 by 61.3 m: [Adani](https://www.adani.com/newsroom/media-releases/worlds-largest-container-ship-msc-irina-makes-historic-debut-at-vizhinjam-international-seaport), [Maritime Executive](https://maritime-executive.com/article/msc-receives-second-ultra-large-and-this-one-is-the-world-s-largest).
- S3: Tuas, 66 berths over 26 km when finished in the 2040s: [Maritime and Port Authority of Singapore](https://mpa.gov.sg/maritime-singapore/port-of-the-future).
- S4: Qingdao's tank, 270,000 m3, 100.6 m across and 55 tall: [LNG Industry](https://www.lngindustry.com/liquid-natural-gas/13112023/sinopec-puts-worlds-largest-lng-storage-tank-into-service).
- S5: the 70 m dishes, at three places about 120 degrees apart: [NASA, archived](https://webarchive.library.unt.edu/eot2008/20090825033337/http:/deepspace.jpl.nasa.gov/dsn/antennas/70m.html).
- S6: a spacesuit's spare oxygen, 30 minutes at least: [NASA](https://www.nasa.gov/wp-content/uploads/2009/07/188963main_extravehicular_mobility_unit.pdf).
- S7: the station's arm, 17.6 m, 116,000 kg, on a rail car: [NASA](https://www.nasa.gov/international-space-station/mobile-servicing-system/), [Canadian Space Agency](https://asc-csa.gc.ca/eng/iss/mobile-base).
- S8: Samson and Goliath, 140 m between the legs, 840 t: [theyard.info](https://theyard.info/cranes/specification.asp).
- S9: liquid air, 870 to 880 kg a m3: [Wikipedia](https://www.wikipedia.org/wiki/Liquid_air), [Engineering ToolBox](https://engineeringtoolbox.com/amp/air-properties-d_156.html).
- S10: 30 feet of reading distance for each inch of letter: [Federal Highway Administration](https://www.fhwa.dot.gov/publications/research/safety/15027/004.cfm).
- S11: the flag, 209 by 110 feet: [NASA](https://www.nasa.gov/wp-content/uploads/2021/04/vab_fact_sheet_october_2019.pdf).
- S12: a 10 m capture bag, after a 1 m one was tried on the space station in October 2025: [SpaceNews](https://spacenews.com/?p=177452), [Gizmodo](https://gizmodo.com/nasa-backed-startup-to-try-ingenious-asteroid-mining-idea-just-bag-it-2000735650).

Read the same way on 2026-12-23 and 24:

- S13: the Moon's and Mars's weight: [NASA, the Moon](https://nssdc.gsfc.nasa.gov/planetary/factsheet/moonfact.html), [NASA, Mars](https://nssdc.gsfc.nasa.gov/planetary/factsheet/marsfact.html?embed=true). The plan's Mars weight, 0.38 g, is within 0.2% of it.
- S14: what partial weight does to a body: [Communications Biology 2023](https://www.nature.com/articles/s42003-023-04769-3.pdf), [Scientific Reports 2024](https://doaj.org/article/795db43ac3284010b1ff4f4d92b949ff), [University of Kentucky](https://scholars.uky.edu/en/publications/partial-weight-bearing-does-not-prevent-musculoskeletal-losses-as/).
- S15: Mars's and the Moon's weight for half a minute at a time today: [NASA's parabolic flights](https://www.nasa.gov/mission/parabolic-flight).
- S16: the longest anyone has lived at the Moon's weight, Apollo 17: [NASA](https://www.nasa.gov/wp-content/uploads/static/history/SP-4012/vol3/table2.45.htm), [Guinness](https://www.guinnessworldrecords.com/world-records/66091-longest-manned-moon-mission).
- S17: IKAROS, 2010, spun its sail out, made power on it and steered by light: [JAXA](https://global.jaxa.jp/projects/sas/ikaros/index.html), [the steering](https://global.jaxa.jp/press/2010/07/20100723_ikaros_e.html), [ISAS](https://www.isas.jaxa.jp/e/forefront/2011/tsuda/02.shtml).
- S18: sail film of 2.5 microns: [NASA's Solar Cruiser](https://science.nasa.gov/science-research/technology-highlights/solar-sail-propulsion-enabling-new-destinations-for-science-missions/), [its maker](https://www.citytech.cuny.edu/isss2023/docs/proceedings/19%20-%20Development%20of%20a%20Flight-Like%20Solar%20Sail%20Quadrant%20for%20NASA's%20Solar%20Cruiser%20-%20Maddox%20Kirk%20Maddox.pdf).
- S19: sunlight at the Earth and at Jupiter: [NASA](https://nssdc.gsfc.nasa.gov/planetary/factsheet/jupiterfact.html). S20: its push: [Wikipedia](https://en.wikipedia.org/wiki/Solar_sail).
- S21: the fastest maglev, 603 km an hour: [Guinness](https://www.guinnessworldrecords.com/world-records/fastest-maglev-train/), [Railway Gazette](https://www.railwaygazette.com/high-speed/japanese-maglev-testing-tops-600-km/h/40789.article).
- S22: magnetic gears: [NASA's overview](https://ntrs.nasa.gov/api/citations/20180004692/downloads/20180004692.pdf), [its second prototype](https://ntrs.nasa.gov/api/citations/20190025348/downloads/20190025348.pdf).
- S23: armour only where it matters, and the USS Nevada's belt: [Wikipedia](https://en.wikipedia.org/wiki/All_or_nothing_(armor)), [historyofwar.org](https://www.historyofwar.org/articles/weapons_nevada_class_battleships.html). S24: two thin plates with a gap: [NASA](https://hvit.jsc.nasa.gov/shield-development/), [ESA](https://www.esa.int/articles/hypervelocity-impacts-and-protecting-spacecraft).
- S25: gold and aluminium as mirrors, and the amber film that looks like gold: [US 7871664](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/7871664), [NOAA](https://www.nesdis.noaa.gov/news/good-gold-are-satellites-covered-gold-foil), [NASA, Cassini](https://science.nasa.gov/mission/cassini/thermal-blankets/), [ESA](https://www.esa.int/ESA_Multimedia/Images/2016/08/Multi-layer_insulation_blankets).
- S26: a sail of long turning blades, and films that bend light: [Planetary Society](https://www.planetary.org/sci-tech/the-story-of-lightsail-part-1), [NASA's heliogyro study](https://ntrs.nasa.gov/citations/19780038658), [NASA, diffractive film](https://www.nasa.gov/news-release/nasa-supported-solar-sail-could-take-science-to-new-heights/).
- S27: superconductors that hold a magnet with nothing steering them: [flywheels, 2002](https://www.sandia.gov/files/ess/EESAT/2002_papers/00019.pdf), [US6153958](https://patents.google.com/patent/US6153958), [Argonne](https://typeset.io/pdf/low-rotational-drag-in-high-temperature-superconducting-2ucj1lcotx.pdf). Structures stiffened by magnets alone were looked at and left: [NASA's MAGESTIC](https://www.nasa.gov/directorates/stmd/niac/niac-studies/magestic-magnetically-enabled-structures-using-interacting-coils/).
- S28: the amber film: [DuPont](https://www.dupont.com/products/kapton-hn.html), [the Webb telescope's sunshield](https://science.nasa.gov/mission/webb/webbs-sunshield).
- S29: thin cells: [3 microns, 2015](https://www.pubmed.gov/26301766/), [20.1% and 44 W a gram, 2024](https://www.nature.com/articles/s41560-024-01500-2), [22.2% on film](https://www.empa.ch/web/s604/solarzellen-rekord). S30: coloured coats that cost a twentieth to a tenth: [Fraunhofer](https://fraunhofer.de/en/press/research-news/2024/june-2024/solar-energy-high-efficiency-colored-solar-panels-for-buildings.html), [EPFL](https://infoscience.epfl.ch/handle/20.500.14299/243751).
- S31: lift by movement alone (Halbach arrays and Inductrack), its sum for the field, and loops that push only when off the middle: [US6633217](https://patents.google.com/patent/US6633217), [OSTI](https://www.osti.gov/biblio/791522), [Wikipedia](https://en.wikipedia.org/wiki/Inductrack), [US5275112](https://patents.google.com/patent/US5275112).
- S32: steering by gyroscopes, four on the space station: [NASA](https://ntrs.nasa.gov/citations/20100021932).
- S33: the fastest wheels on rails, 574.8 km an hour: [Alstom](https://www.alstom.com/press-releases-news/2007/4/574-8-km-h-new-world-rail-speed-record-set-at-13h13-on-3-April-2007-20070403); 17 t an axle: [High-speed rail in France](https://wikipedia.com/wiki/High-speed_rail_in_France).
- S34: the Webb telescope's mirror, 6.6 m: [NASA](https://science.nasa.gov/mission/webb/fact-sheet); the heat it takes to boil iron: [WebElements](https://winter.group.shef.ac.uk/webelements/iron/thermochemistry.html).
- S35: catching bearings at about half the magnets' gap: [US9024494](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/9024494), [US9746027](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/9746027).
- S36: 160 volts, the highest flown near the Earth by 2003: [NASA](https://ntrs.nasa.gov/citations/20030000606). S37: smelters at 530,000 amperes and more: [Springer Professional](https://www.springerprofessional.de/industrial-running-of-the-530ka-potline-in-north-western-china/11955412), [ICSOBA 2025](https://icsoba.org/assets/files/publications/2025/Papers/KN11%20-%20Technical%20and%20Economic%20Advantages%20and%20Application%20Progress%20of%20NEUI600%20High-Amperage%20Aluminium%20Reduction%20Cells.pdf).
- S38: permanent magnets of 1.3 tesla and 7.5 t a m3: [K&J Magnetics](https://www.kjmagnetics.com/specs.asp), [their grades](https://kjmagnetics.com/blog/magnet-grade).
- S39: the Earth's shadow on a ship over the equator, 72 minutes at the most, round each equinox: [NOAA](https://www.nesdis.noaa.gov/our-satellites/currently-flying/goes-east-west/goes-eclipse-schedule), [Australia's Bureau of Meteorology](https://www.sws.bom.gov.au/Educational/5/4/3).
- S40: how many candela a ship's light needs to be seen how far: [33 CFR 84.14](https://www.law.cornell.edu/cfr/text/33/84.14). S41: the smallest letter a good eye reads: [EyeWiki](https://eyewiki.aao.org/Visual_Acuity_Testing_in_Adults).
- S42: a solar cell that lets a quarter of the light through and gives 10%: [Jung, Chueh and Jen, 2015](https://www.osti.gov/pages/biblio/1343569-high-performance-semitransparent-perovskite-solar-cells-power-conversion-efficiency-average-visible-transmittance-based-transparent-cuscn-hole-transporting-material).
- S43: how far a jet spreads: 3 degrees, ESA's test engine with four grids, 2006: [Wikipedia](https://en.wikipedia.org/wiki/Gridded_ion_thruster); 95% within 70 degrees, a Hall thruster, 1998: [Duke University](https://scholars.duke.edu/publication/1585175).
- S44: a torn solar array mended by hand in 2007: [ESA](https://www.esa.int/Our_Activities/Human_Spaceflight/Esperia/Fourth_spacewalk_to_repair_solar_array), [the US Army](https://www.army.mil/article/5932/astronauts_repair_panels_during_spacewalk), [STS-120](https://en.wikipedia.org/wiki/STS-120).
- S45: booms of thin carbon that roll up, 7 m long: [NASA, ACS3](https://www.nasa.gov/smallspacecraft/what-is-acs3/); the longest stiff mast flown, 60 m, on a shuttle in 2000: [SRTM](https://www.eoportal.org/satellite-missions/srtm); arrays that shook a telescope when the sun came and went: [NASA, Hubble](https://ntrs.nasa.gov/citations/19950021793).

## A new look, 2026-12-26: leaves on hinges, a lotus of armour at the bow, one still ring at every joint

**Chosen the same day** (the operator, of the flatter cup seen from the side: "This one right here"). `outside-spec-sheet.md` has the sizes, plan 1.31 the look, `data/ship/` the numbers for the game. The disc's towers and the twelve plates at the bow, described further up, are dropped.

`node cup.js` works it out, `cup-draw.js` draws it (`node view.js cup-main 1920 out.png`; also `cup-out`, `cup-deep`, `cup-side`, `cup-harbor`, `cup-shut`, `cup-yard`, `three-back`, `three-out`, `three-cup`, `parts`), `node still-ring.js` has the joint and the list a ship is made of. `node opening.js` works out how the leaves open: out of their sleeves straight back past the disc, then round to the front in one movement. It asks whether there is room at the feet (306 m free between two sleeves), whether the sleeves clear the disc (by 35 m, since the hinges stand 90 m farther out than first drawn), whether the way to the docks stays free (a tube 4.8 km across), whether a leaf meets another on the way to any position (none does), and how long it takes (6.8 hours).

The operator: "I feel like the smaller lotus panels in the back could be moved to the front where the armor plates are." "I guess technically they cold pivot to cover the drum or cover the disc." "I imagine cupped around the drum will be the standard when the game launches with players stuck inside the dyson sphere. First crash landing it's straight out for ease of docking and supplemental power." "I figure we can have those static rings between drums. They're like docking clamps for the drum and discs."

- **No stem.** The 39 leaves keep their shape and turn at their feet, on a still ring between the last drum and the disc: back, straight out, or cupped forward. Turned by the same angle all together, none touches another at any moment. From straight out to the cup takes 1.8 hours: the keels bear no more.
- **The cup is 31 km wide and reaches 4.8 km ahead of its feet;** a deeper one 8.2. With cells as far as 6.4 km along the leaves they give 18 GW cupped, 17 straight out and 12 back. The leaves' warmth takes at most 88 of the 361 W a square metre that the hulls shed.
- **The homes' craft** stop inside it after 2.4 km, from 67 of the 72 rows of doors, and leave through its mouth or between two leaves. The last five rows stay shut meanwhile. A craft that cannot steer goes through the film almost unslowed; only a keel would wreck it, and a lock that waits for a path clear of the keels waits 0.7 s at most.
- **It is a curtain, not armour.** The film stops no shot. Coloured glass does not hide; the cells' thin metal throws radar back, the plain film lets it through.
- **The bow:** three rows of 13 cupped petals, 2.5 cm of steel, 21.1 million t (the 12 spikes: 19.6), shut in 45 minutes. Two layers stop about what the old plate of 10 cm did. 95% of the opening has two or more, 5% only one. The daylight then has to come in from 36 degrees ahead of square, to a mirror 400 m ahead of the bow.
- **The rim's lotus goes.** With the armour and a true still ring at the stern the ship is 32.9 million t lighter.
- **One still ring for every joint,** with the section of the hoop between our two drums. A drum's side floats on magnets, a still neighbour's side is clamped. Four sizes: 16, 32, 48 and 64 blocks. A smaller pair stands inside a larger one, never behind it.

**The dark side** (`dark-side.json` has the colours, `dark-side.js` draws them; `node view.js dark-day 1920 out.png`, also `dark-night`, `dark-near`). The operator: "If we generally try to keep the mothership facing the sun, the backside of the ship could be lit up like the biolumin plants on the ring. The inverse of what's on the front glowing in the dark for safety hi viz. Like OSHA standards sort of thing."

- The disc faces the star, so the bow is dark. There edges, ribs and veins glow in the inverse of the sunlit colour: blue behind gold, lime behind violet, turquoise behind rose. Slow waves run outward through it, one in 16 seconds.
- The four lamp colours keep their meaning (`outside-lamps.js`), and no glow comes within 1,300 m of a hinge.
- **Floodlights on the hull** (`node floodlights.js`, 2027-01-01): 26 lamps on the still rings, low along the steel, at 180 kW together; what the steel throws back beside the windows; and what the open leaves throw on the hull. The plan is in master plan 1.36.
- Amber and black stripes on edges that move, white and black on the still rings, numbers up to 620 m tall, arrows toward the open bow. Dock mouths and stripes that throw a headlight back are not drawn yet.
- **What the glow takes** (`node dark-side.js`): of the leaves' 701 km2 the glowing net is 59 and the amber of the stripes 28. In the Earth's shadow 10 candela a square meter are plenty, and that is 20 MW, about a ninth of the ship's ordinary 176. **By day it is another matter:** glass with the Sun behind it shines with some 2,000 to 8,500 cd/m2, so a net at 10 would look black against it. At 500, as drawn, it took 1.0 GW, and in the game's code it still looked black; at 3,000 it is seen and takes 5.9 GW, a third of what the leaves make in the same light. So it is bright only while they are lit. The 100 lumens a watt are judged.

**Judged, not proved:** the hinge and its drive, the petals' shape and frames, how much radar the cells throw back, that a jet keeps clear of the film.
