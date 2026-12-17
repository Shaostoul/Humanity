# The departure: watching the strike from Mount Rainier, then the journey to the Kintsugi

<!-- planned files: data/intro/departure.ron data/intro/ascent.ron data/ship/arrivals.ron data/world/impacts.ron -->

**Status: a design, written 2026-12-08, reworked 2026-12-09 around the operator's answer on the
story, against main at 389c6cf3c, then corrected the same day after an independent review against
the impact paper's 2013 errata, then reworked again the same day around his answers on naming
Silverdale and on questions 1, 2 and 12 (1.1, section 8): the fragments are new (4.9), and the
collision effect comes first in the build (6.4). Nothing here is built.** Every strike number comes
from one committed script, [intro-departure/impact.js](intro-departure/impact.js), and its saved
output, [intro-departure/impact-output.txt](intro-departure/impact-output.txt). It extends
[game-setting-and-intro.md](game-setting-and-intro.md), which holds the agreed setting and the
arrival (its section 5). This design adds the operator's new opening: leaving Earth as an asteroid
strikes nearby, then the journey to the mothership. The operator decides. Every recommendation is
the author's (an agent's) unless it is marked as his own words. Section 8 holds the questions only
he can answer: his answers so far, and for the rest a recommendation that stands as a working
assumption, his answer pending.

**How claims are marked** (the setting document's convention):
- Repo facts cite a file, read at 389c6cf3c.
- World facts cite a source and the source's own date (Appendix B).
- "Computed" means arithmetic on cited figures or equations; Appendix A shows the working, and the
  script reproduces every strike figure.
- "Assumption" means a number of ours that data or a measurement should replace. Coordinates are
  rounded and approximate.
- Draft words (what a person would read) are marked as drafts. When built, every word comes from
  `data/i18n/en.json` by key. This design writes no UI and changes no player-facing page.

---

## 0. In short

- **The reading is decided** (the operator, 2026-12-09, section 1.1). A regional strike that Earth
  survives: a stone from space comes down on Silverdale, Washington, on Puget Sound's Kitsap
  Peninsula. It is big enough that the whole region is evacuated days ahead, and nobody is hurt
  (his "Agreed." to question 1). It is not world-ending. Earth stays healthy, and the region heals.
  Silverdale is named publicly, by his answer of the same day.
- **The first focus is the collision itself** (his answer to question 12, 2026-12-09): make the
  strike look as real as it can from the summit at 250 m. If it does not look great, the scene
  becomes a dream, free to use any size, still simulating the real physics: the wall of fire, the
  debris thrown up and raining down, the pressure wave, the sound. That is not decided; it waits on
  his look at the strike, and the build order puts the collision effect first (6.4).
- **The vantage (decided, his answer to question 2):** the evacuation's last transports lift off
  from a pad on the summit of Tolmie Peak, on Mount Rainier's northwest flank, 1.8 km up and 98 km
  from the strike (computed). The fleet offered a place to anyone in the evacuation who wanted to
  come. You are one of those volunteers. You watch the strike from the gantry's windows, looking
  down across the dark, empty lowland and the Sound. You board before the stones from the strike
  arrive, and the gantry's blast shutters close behind you. The boom reaches the mountain 4 minutes
  after the flash. Your transport lifts off 6 minutes after the strike, into the dawn, with the
  column still rising behind you and the last stray stones pinging off the hull. **Both of his
  images are kept:** the view from Rainier, and the takeoff as the asteroid crashes (2.3).
- **How long each thing takes to reach the summit** (his question of 2026-12-09; computed, 2.2):
  - the light: at once, brightest 0.18 s after the strike;
  - the heat: the fireball's glow, spread over the first 38 s;
  - the shaking: 20 s, through the rock;
  - the bulk of the stones: 2.4 minutes (143 s);
  - the boom: 4.0 minutes (237 s);
  - the last steep stones: 5.6 minutes for those thrown at 80 degrees (337 s), about 8 minutes for
    the very steepest (85 degrees, 478 s).

  **"Lifting off quickly"** cannot mean before the boom has passed: a craft that leaves in the first
  two minutes climbs slowly through the stones as they fall, and one that leaves in the next two
  meets the boom low and slow, near the hardest part of its climb. Quick and safe means right after
  the boom: the roof can open at about I+250 s, and the armoured hull takes the thin tail of steep
  stones. Liftoff stays at I+360 s, the time he accepted; it is a data
  value that can move as early as I+250 s.
- **One big body, smaller ones with it, and pieces breaking off on the way down** (his image,
  2026-12-09; 4.9). Five companions from 6 to 28 m travel on the same path, knocked loose by the
  same deflection, and burst high in the air between 23 s before the strike and 57 s after it. Each
  is a flash that lights the lowland: the largest is brighter than the Sun for an instant, and the
  first is about half as bright. The main body sheds dust from about 83 km up and breaks up at
  54.5 km, and pieces under 40 m leave it and flare out behind it. None of them reaches the ground
  as more than meteorites: anything under 82 m bursts in the air, so the strike still leaves one
  crater. Their booms come after the strike's own: the first companion's as a long rolling
  rumble 5.5 minutes after the strike, and the other four after liftoff, lost under the engines.
- **The size: 250 m of stony rock at 17.5 km/s** (the working assumption, his answer pending,
  question 3), about 900 megatons at entry. It is the largest round size that passes three tests
  (4.1):
  1. **Evacuation:** windows shatter within 135 km (the live program's 5 kPa line): from Victoria
     (British Columbia), Port Angeles and Bellingham in the north to Olympia and Centralia in the
     south. Wood-frame houses collapse within about 50 km.
  2. **A person on Rainier survives,** under cover:
     - The flash is hot on the face: outdoors, 4.1 kW/m2 for 38 s, two-fifths of the dose for a
       mild burn.
     - The ground shakes mildly (intensity IV to V) after 20 s.
     - A shower of stones, typically 2.7 cm, falls after 2.4 minutes (shelter needed).
     - The boom arrives after 4.0 minutes at 7.9 kPa. That breaks windows, so everyone is aboard
       the transport behind shutters by then.
  3. **No years of global harm:** by a 2025 study's own rule, the dust is about 16 Tg and cools
     the world by about 0.5 °C at its peak. That is the size of Mount Pinatubo's cooling (about
     0.5 °C, 1991 through 1993), not the "impact winter" of more than 4 years that the study finds
     for 465 to 739 m bodies. The line falls at 256 m.

  300 m cools about 0.7 °C and 350 m about 0.9 °C. A 200 m body (0.3 °C) is the choice with room
  to spare. The biggest uncertainty is soot from the region's fires, which is why the strike is
  set in the wet season (4.2).
- **The speed matters:** below 15 km/s at the ground the program draws no fireball at all. At the
  program's typical 17 km/s a 200 m body arrives at 14.8 km/s, so the design uses 17.5 km/s, where
  every size from 200 m up keeps its fireball (4.1).
- **Water:** Silverdale sits at the head of Dyes Inlet. The strike is set on land at the shore, not
  mid-Sound, and for a land strike the program computes no wave at all. As an upper bound, a strike
  in the inlet itself (10 to 20 m deep, unchecked) would raise waves of about 4 to 9 m on the
  Bremerton waterfront and 1.5 to 3 m at Seattle. A strike in the deep main basin would send waves
  of about 10 to 23 m to Seattle, which is why the site is not there (4.7).
- **Where the Kintsugi is:** between the stars, reached through the Earth gate in low orbit. After
  the gate, section 5 of the setting plays exactly as agreed (2.4).
- **The beats:** about 9 minutes from black to stepping off in Hangar Bay 1, with declared
  time-lapses; a short version of about 3 minutes. You look around freely throughout, walk the
  gantry and stay seated once you sit (section 3).
- **Accessibility:** a flash warning before the first play, and a reduced-flash setting (in the
  story, the windows darkening by themselves). Nothing is ever more than three flashes in any
  second (WCAG 2.3.1), the time-lapses included, which would speed up any blinking light. Also:
  subtitles and captions, a camera-shake setting, a short version, and a skip (section 5).
- **Building it:** the planet, atmosphere, clouds, stars, seats, the Silverdale and Seattle map
  packs and the Clip Maker exist. New are:
  - the departure timeline;
  - the transport;
  - the pad and the gantry on the mountain;
  - impact physics as data;
  - the flash and its light;
  - the baked fireball and column;
  - the ring in the clouds;
  - the debris;
  - the companions and the pieces that break off;
  - the crater.

  It is built in fifteen rungs after his answers, each a real piece of the final sequence. The
  collision effect comes first (rungs 1 to 7), and ends in his look at it from the summit (rung 8),
  which settles question 12. The new pieces add at most 3.5 ms of GPU and 1.0 ms of main-thread
  CPU, and are drawn on each machine, never networked. The impact site and the pad are data values,
  so either can move later (section 6). The website trailer is captured from the same sequence
  (6.5). The committed script is the test oracle for the engine's impact physics (rung 1).
- **Multiplayer:** a dozen friends stand at the gantry windows together and sit on one transport.
  The trip's docking time anchors everything, and nothing streams during it (section 7).
- **Fourteen questions for the operator** (section 8). Answered on 2026-12-09: the name
  (Silverdale, publicly), question 1 (nobody hurt) and question 2 (the gantry, liftoff at I+360 s).
  Question 12 (a dream or not) waits on the look of the collision. Questions 3 to 11, 13 and 14
  keep their recommendations as working assumptions, his answer pending.

---

## 1. His words, and what this does to the agreed intro

### 1.1 The operator's words (quoted exactly)

2026-12-08, the opening:

> I feel like a cool intro video for the game would be the player taking off in a large human transport spaceship as an asteroid crashes into the Earth nearby. Thus beginning the journey to the giant mother colony ship headed for interstellar space.

2026-12-09, the story reading, the place and the size:

> Players could be up on mount rainier looking down at the asteroid strike Silverdale. Large enough to demand large scale evacuation but, not world ending. We want as big as we can without causing many years of atmospheric poisoning.

2026-12-09, his answers to the first questions of section 8 (relayed by the session that
dispatched this design). On naming Silverdale:

> Yes, name Silverdale publicly. We'll be going through a lot of iterations until the visual effect looks real in-game.

On question 1 (nobody hurt):

> Agreed.

On question 2 (the gantry, liftoff at I+360 s):

> Yes, sounds good. If the explosion is big enough we can justify lifting off quickly. I don't know how long it'd take the impact to reach the summit. I'm thinking one big asteroid and then various smaller ones with some breaking off on the descent.

On question 12 (retire The Dream):

> Before we decide on whether it is a dream or not our first focus in getting the collision effect working as close to realistic as we can. If 250m doesn't look great from the summit then we can say it's a dream and do any size asteroid to see how big of an explosion we could make and simulate the actual physics of it with the flame wall, debris flown up into the air and raining down, the pressure wave, the sound.

His first intro, "The Dream" ([docs/game/intro_sequence.md](../game/intro_sequence.md)), was never
built. It already had an asteroid: an extinction-class strike that turned out to be a dream, with
the screen reading "Earth Status" healthy. Its best image comes back here. A new star stands high in
the northwestern sky, brighter than the others, as his Act 2 put it: "A new "star" appears,
brighter than the others, not moving with the shower". Here it is real, it is regional, nobody is
hurt, and Earth stays healthy. Whether it stays real is open: if the strike at 250 m does not look
great from the summit, his answer to question 12 lets the scene become a dream after all, at any
size (section 8).

### 1.2 What stays from section 5 of the setting, and what changes

| Piece of the agreed intro ([game-setting-and-intro.md](game-setting-and-intro.md) sections 5, 6, 10.3) | Here |
|---|---|
| When it plays: a new character's first arrival on a world (5.0) | Kept. The departure plays first, then the arrival |
| Beat 1, out of the jump at the mothership's gateway | Kept. It is now the far side of the Earth gate (2.4) |
| Beat 2, the window seat, 60 to 120 s covering the loading | The same seat, taken at boarding and kept the whole way. It shortens to the approach, because the departure has covered the loading for minutes |
| Beats 3 and 4, the approach and docking | Kept unchanged |
| Beat 5, stepping off into the hangar as the cargo comes out; the Welcomer at the bottom of the ramp (10.3) | Kept unchanged, with the Welcomer's draft line "Welcome aboard the Kintsugi. Project Universe is lucky to have another volunteer." |
| Beats 6 to 8: the Arrivals desk, the way home, your door | Kept unchanged |
| The Captain, once, over the transport's address system (10.3, "Agreed.") | Kept, and still once. The address moves to the gantry before the strike (3.4); the pilot gives short callouts after it |
| The pilot's lines naming the mothership (5.2) | Kept, at the gateway |
| The craft: "A small transport with a dozen seats or more" (5.2) | Changed to his "large human transport". Recommended: an M-class ferry (72 seats, the class decided 2026-11-13 in [mothership-master-plan.md](mothership-master-plan.md) 1.5) built to fly from the ground on a reusable booster (question 9) |
| Fellow passengers are new volunteers of Project Universe (10.3) | Kept. They are evacuees who chose the fleet (2.2) |
| The UHS Kintsugi and its motto Ne Obliviscaris (10.3) | Kept. The motto, "forget not", now has a morning to remember |
| Loading hidden, no loading bar (5.2) | Kept, with far more room |
| Skipping after the first time (5.7) | Kept, with a short version and a skip in the pause menu (question 10) |
| Multiplayer (6): a seat on a trip, nothing streamed | Kept. The departure keys to the same docking time (section 7) |
| Budgets (8): the ride, GPU 4 ms and CPU 3 ms | Kept for the cabin. The strike's pieces get budgets of their own (6.2) |

---

## 2. The story reading (decided 2026-12-09)

### 2.1 The tension it resolves

The setting the operator accepted says "Earth is healthy. Nobody had to leave. We left anyway"
([game-setting-and-intro.md](game-setting-and-intro.md) 1.1; the Library's
[The Fleet](../user/story/the_fleet.md)). Its tie to real life is that the best homestead designs
go "back home to Earth, where people build the same designs on the same kind of land". A strike
that wrecks Earth would break both. His answer keeps both: large enough for a large-scale
evacuation, not world-ending, and no years of global harm.

### 2.2 The story

- **What falls.** A stony fragment about 250 m across (the size is in 4.1). Its parent, a larger
  near-Earth asteroid, was turned aside by planetary defense, but a piece broke away on a path that
  still met Earth. Kinetic deflection is real: NASA's DART spacecraft shortened the orbit of the
  moonlet Dimorphos by about 33 minutes in 2022 (Thomas and others, 2023). The leftover piece is a
  choice of ours (assumption), and it is the honest form of "could not fully deflect".
- **It does not come alone** (his "one big asteroid and then various smaller ones"; 4.9). The
  deflection also knocked boulders loose, as DART did: Hubble found "an extensive population of
  co-moving boulders" around Dimorphos, drifting apart at about 0.3 m/s (Jewitt and others, 2023).
  At that pace a string of pieces 1,400 km long opens in under two months (computed), so five
  smaller companions, 6 to 28 m across, reach Earth on the same path in the minute and a half
  around the strike. Each bursts high in the air 17 to 34 km northwest of the strike, between Hood
  Canal and the Olympic foothills, inside the evacuated region.
- **Where and when it falls is known days ahead.** Real tracking already predicts strikes: asteroid
  2008 TC3 was found about 20 hours before it hit the Nubian Desert, the first predicted impact
  (Jenniskens and others, 2009; NASA CNEOS). Centuries on, the fragment's path is known days ahead
  and its target is the Kitsap shore at Silverdale.
- **The evacuation.** Windows shatter within 135 km (the live program's 5 kPa line), so everyone
  within it moves out. That covers the whole Puget Sound region and both sides of the border: from
  Victoria (British Columbia), Port Angeles and Bellingham in the north to Olympia and Centralia in
  the south, and Aberdeen on the coast. Most people go east over the mountains by road and rail.
  **Nobody is hurt.** A humanity at peace that plans together is the point of the scene, not a body
  count.
- **Why transports lift off that day.** The fleet offered a place to anyone in the evacuation who
  wanted to come, and many chose it. They are Project Universe's newest volunteers, and the player
  is one of them. The airlift flies from a pad on Mount Rainier's northwest flank:
  - It is high ground outside the zone of real damage. At 98 km the blast breaks glass but brings
    nothing down (wood-frame houses fall within about 50 km), and the pad is built for it: blast
    shutters on the gantry, a roof over the craft that rolls back for launch, and the craft's
    armoured hull for the last steep stones, which still fall for about 90 s after the roof opens.
  - It has a clear launch path east, away from the strike.
  - It is a few hours' travel from the lowland.

  The last transport waits on the pad through the strike for two reasons. The gate's launch
  window opens a few minutes after it, and that window cannot slide (4.8). The dust cloud, carried
  east by the winds aloft, reaches the mountain within the hour (4.5). So the passengers watch from the
  gantry, board before the stones and the boom, wait out the heaviest fall and the boom under the
  pad's roof, and go, the armoured hull taking the last stray stones once the roof is open.
- **How long each thing takes to reach the summit, and what "lifting off quickly" means** (his
  question of 2026-12-09, "I don't know how long it'd take the impact to reach the summit";
  computed, section 4 and the script's sections 10 and 11). Each travels its own way over the 98 km:

  | What | Reaches the summit | How it travels |
  |---|---|---|
  | The light | at once; brightest 0.18 s after the strike | at the speed of light |
  | The heat | over the first 38 s, while the fireball glows | with the light |
  | The shaking | 20 s | through the rock, at about 5 km/s |
  | The bulk of the stones | 2.4 minutes (143 s) | on ballistic arcs, thrown at about 45 degrees |
  | The boom | 4.0 minutes (237 s) | through the air: far faster than sound near the strike, slowing to 330 m/s |
  | The steep stones | 3.1 minutes (186 s) for 60 degrees, 4.6 (273 s) for 75, 5.6 (337 s) for 80, about 8 (478 s) for 85 | thrown higher, so they fall later |
  | The companions' booms | 5.5 minutes (329 s) for the first, then 6.2 to 7.4 minutes (373 to 443 s) | from bursts 116 to 137 km away (4.9) |
  | The dust cloud | 33 to 82 minutes | on the winds aloft (assumption: 20 to 50 m/s) |

  A bigger strike makes the stones and the boom stronger, but not much earlier: the stones' arrival
  does not depend on the size at all, and the boom comes 4.4 minutes after a 150 m strike and 3.6
  minutes after a 350 m one (the script's section 10). So "the explosion is big enough to justify
  lifting off quickly" works in the story, as his reason to go the moment it is safe, not before:
  - **Before the strike** (the climb variant of 2.3, liftoff at I-70 s): ahead of everything, but
    the gantry view is lost.
  - **In the first two minutes after it:** the craft climbs slowly through the bulk of the stones as
    they come down around it and ahead of it (at the pad at I+143 s, farther east later).
  - **In the next two minutes:** the stones are still falling to the east, and the boom (at the pad
    at I+237 s) catches the craft low and slow, during the minute of hardest shaking after liftoff
    (4.5). Together these first four minutes are the window to avoid.
  - **Right after the boom:** the roof can open at about I+250 s; the craft can lift off then, with
    its armoured hull taking the thin tail of steep stones. That is "quickly" done safely.
  - **I+360 s**, the time he accepted, waits out stones thrown as steeply as 80 degrees first. It
    stays the design's time; the earlier one is a data value.
- **What it means.** The setting's line "We left anyway, the way people always have: to see what
  is out there, and to learn to live well anywhere" gains a third reason it never had to argue for:
  so that one bad day can never end us all. Earth stays healthy, and the region heals, the way
  people heal land. That is the ship's name: kintsugi mends a broken bowl with gold, so the repair
  becomes the most beautiful part (10.3). The motto, "forget not ... why we left", stops being
  abstract. The crater becomes a round bay where the shore was, and the region's people rebuild
  around it.
- **It is made up, and the game says so.** The strike is not a real asteroid. What it does follows
  published science (section 4), and the Library page on what is made up says both (2.6).

### 2.3 The vantage and the takeoff (decided 2026-12-09)

| Version | What you see | For it | Against it |
|---|---|---|---|
| **Watch from the gantry, lift off after the boom** (decided: his "Yes, sounds good.") | You stand at the gantry's windows on the mountain, 1.8 km up, looking northwest down across the lowland at the strike 98 km away. You board before the stones arrive, the boom comes 4.0 minutes after the flash, and liftoff follows 6 minutes after the strike, into the still-rising column's dawn | His 2026-12-09 image exactly ("up on mount rainier looking down"), standing and free to look, the way a Half-Life opening works. The real sequence a distant strike brings (a silent flash, the shaking, the stones, the boom) teaches how fast light, rock and sound travel. The takeoff is still "as an asteroid crashes": the column is rising and the last stones are still falling | The craft lifts after the strike rather than at the instant of it |
| Lift off 70 s before the strike, see it from the climb | The craft is 15.6 km up over the mountain's flank at the strike, 108 km away; the strike is 8.7 degrees below level (computed), truly looking down | His 2026-12-08 image exactly (taking off as it crashes); no hold on the pad | "On Mount Rainier" becomes "above it"; the ground sequence (shaking, stones, boom) is lost; the view is a seated one through a window; the climb crosses the falling debris |

**Decided: watch from the gantry, then lift off** (his answer to question 2, 2026-12-09). It keeps
his newest and most specific image, and it keeps his first, because the takeoff happens with the
strike minutes old and still rising. The other version stays a timeline variant, a few rows of
data. What "lifting off quickly" can mean against the arrival times is in 2.2.

Honest geometry (computed, 4.4): from the gantry the strike site is 1.5 degrees below level (1.4
with the air's normal refraction): Earth's curve over 98 km adds 0.76 km to the pad's 1.81 km.
"Looking down" is the view down the mountain and across the lowland. The fireball's dome, 3.4
degrees wide, stands low in the northwest, its top just above eye level and about 1.1 degrees above
the skyline behind it, the Olympic Mountains' lower eastern front; the column climbs far above.
From Rainier's summit (4.39 km) the site is 2.7 degrees below level, and from the climbing craft
8.7 degrees.

### 2.4 Where the Kintsugi is when you board

| Option | What you fly to | For it | Against it |
|---|---|---|---|
| **Between the stars, reached through the Earth gate** (recommended) | Orbit, then the Earth gate in low orbit (4.8), through it to the Kintsugi's gateway light-years away | Matches his 2026-11-02 brief ("Flying in from space on a transport spacecraft"), his 2026-11-12 thoughts ("teleportation between Earth and the fleet is like a stargate"; "design the mothership to have a gate AND produce more gates onboard", quoted in the setting's 10.4), the setting's question 12 gateway, the lived-in city of [the-mothership.md](the-mothership.md) ("a giant flying lived in city"), new volunteers arriving for years, and the setting's recommended present (question 2). Section 5 follows unchanged. The Earth gate also makes the setting's question 3 (does the link reach Earth?) literal: designs go home through it | The strike becomes everyone's departure morning (2.5) |
| Departing the solar system at the fleet's founding | Orbit, then the Kintsugi itself in high orbit (today's code hangs it in a geostationary orbit, data/stations/home.ron); it leaves after the last transports dock | The most literal reading of "headed for interstellar space"; today's code is already "At Earth" | Every world's present starts at Earth, not between the stars; the ship is newly crewed, not lived in; later arrivals on a long-running world need the gate anyway |
| A world set "At Earth" (the setting's question 2 row) | The same departure; after orbit, a transfer to the Kintsugi in its high orbit instead of the gate | Already what the code shows | Not an alternative to the first option but a row beside it: the departure is the same up to orbit, and the world's row picks the second half |

**Recommended: between the stars, through the Earth gate**, with "At Earth" kept as the world row
that swaps the gate for a transfer (the doze covers its hours, 4.8). The setting's question 1 had
small craft making their own jumps. The gate-layer proposal of its 10.4 has them pass through gates
the ship carried. Either way the passenger's beat is the same: black, then sound, at the Kintsugi's
gateway.

### 2.5 When the strike happens for each new player

A strike of this size comes about once in 63,000 years (the program's estimate, 4.1), so it cannot
be every transport's morning in the world's history. Two honest ways:

1. **Everyone's opening (recommended).** Every new character plays the strike as their own
   departure, the way every player of a story game plays its opening. The scene runs on each
   machine (section 7), so no shared record says thousands left on one morning. Lines in the shared
   world say "the strike" and never give a date. Kept simple, and his intro reaches everyone.
2. **A world's first week only.** Arrivals in a world's first week (assumption) see the strike.
   Later arrivals take a calm departure from the same pad, see the round bay from orbit, and hear
   the Captain tell it. This is consistent as history, but two openings must be built and tested,
   and most players on a long-running server never see the scene he described.

### 2.6 The lines that would change on the story pages (listed, not edited)

The pages are the setting page draft (game-setting-and-intro.md 1.1) and the Library shelf "The
Game's Story" (docs/user/story/). This design edits none of them. Once he says yes, they are
edited and the Library copy resynced with `node scripts/build-library.js` where a page has one.
Proposed words are drafts. The place name in them comes from the impact's data row (6.2).

| Page | Current words (exact) | Proposed (draft) |
|---|---|---|
| Setting 1.1 and [the_fleet.md](../user/story/the_fleet.md) | "Earth is healthy. Nobody had to leave. We left anyway, the way people always have: to see what is out there, and to learn to live well anywhere." | "Earth is healthy. Nobody had to leave. We left anyway, the way people always have: to see what is out there, to learn to live well anywhere, and so that one bad day could never end us all. On the morning you left, Earth showed why. A stone from space came down on the shore of Puget Sound, where everyone had known for days it would. The whole region had moved out of its way, and nobody was hurt. The land is healing, the way people heal it." |
| Setting 1.1 | "Today you arrive. A transport is bringing you in with a dozen other new crew and a hold full of cargo. Welcome aboard." | "Today you leave Earth. You were one of the people who moved out of the stone's way, and you chose the fleet. A transport is taking you up from the mountain with other new crew and a hold full of cargo: to orbit, through the gate, and out to the Kintsugi between the stars. Welcome aboard." |
| the_fleet.md, heading and paragraph | "## Today you arrive" and "A transport is bringing you in with a dozen other new crew and a hold full of cargo. Welcome aboard." | "## Today you leave Earth" and the paragraph above |
| the_fleet.md | "Remember Earth, the people who came before us, and why we left." | Unchanged. The departure gives it its weight |
| the_fleet.md, "Where the game is today" | "The trip out between the stars, the lifeline's edge and the arrival on a transport are still being built." | "The departure from Earth, the trip out between the stars, the lifeline's edge and the arrival on a transport are still being built." |
| [what_is_made_up_in_this_game.md](../user/story/what_is_made_up_in_this_game.md), item 3 | "Craft and motherships in the game cross from one place to another without travelling the space between." | "Craft and motherships in the game cross from one place to another without travelling the space between, by a jump or through a gate." |
| what_is_made_up_in_this_game.md, "Made up for the story" | (four items) | A new item 5, and "Made up in play" renumbers to 6 and 7: "**The stone that falls on the morning you leave.** It is not a real asteroid, and the game gives it no date. What it does is real: its flash, its heat, the shaking, the falling stones and the boom come when and where the published equations of the Earth Impact Effects Program say they would. Real asteroids that could come near Earth are tracked in public by NASA's Sentry system." |
| what_is_made_up_in_this_game.md, "Everything else is as real as we can make it" | "...the distances between the stars, and the grain of dust that hits like a bomb at a starship's speed..." | add "what a stone from space does when it strikes," to that list |
| [coming_back_as_yourself.md](../user/story/coming_back_as_yourself.md) | | No change |

New glossary terms, when built: "gate" (one card for the Earth gate and the Kintsugi's gateway,
question 13) and "planetary defense".

---

## 3. The beats

### 3.0 When it plays

Exactly when the arrival plays (setting 5.0): a new character's first arrival on a world, and again
after a Hardcore character ends. Never for a returning character. Characters (Play) stays the place
to choose; the departure begins after its Enter for a new pairing.

### 3.1 The full version, beat by beat

In the table:
- **Clock** is wall time from the start.
- **I** is time from the strike.
- **T** is mission time from liftoff; liftoff is at I+360 s.
- A rate such as "x6" is a declared time-lapse, shown on the screens; every rate obeys the flash
  rules of 5.1.

Every time is a row in data (6.2), so all of it can be tuned.

| # | Beat | Clock | Time | Length | What you see and hear | Your control | Underneath |
|---|---|---|---|---|---|---|---|
| D0 | Black, then sound | 0:00 | I-110 s | 5 s | The pad's address system: "Final boarding for the last flight. The strike is due in under two minutes." (draft). Wind on the peak; the transport venting | none | the departure scene loads first; the world loads behind it from here on |
| D1 | The gantry | 0:05 | I-105 s | 30 s | An enclosed walkway along the transport's flank, high on Tolmie Peak on Mount Rainier's northwest flank before dawn, with tall windows on its northwest side. Below: the mountain falling away, then the whole lowland dark, its cities unlit and empty, fog lying in the valleys and over the water (4.6). High in the northwest, about 40 degrees up, a new star brighter than the rest, and on a short line through it a few fainter points that keep pace with it (the companions, 4.9). Other volunteers at the windows with their bags. A crew member: "Stay at the windows. We board after it lands." (draft) | walk at a walking pace (no running, jumping or inventory), look anywhere | the volunteers are local figures; in a shared trip, friends stand at the same windows (7) |
| D2 | The Captain's address | 0:35 | I-75 s | 45 s | The Captain's one address over the gantry's speakers (3.4). The gantry's screens count down to the strike, then to the shaking, the stones and the boom (3.5) | walk and look | loading continues |
| D3 | The last seconds | 1:20 | I-30 s | 30 s | The star brightens past Venus. At I-30 s the lowest of the faint points becomes a streak sliding down the northwest sky, and at I-23 s it bursts 21 km up: a flash about half as bright as the Sun for an instant, the glass darkening by itself, the lowland and the Olympics lit as if by day with shadows swinging across the gantry, a smoke trail left hanging. Two smaller flares follow (I-16 s and I-11 s). At I-8 s the star itself becomes a streak trailing dust; from I-4.8 s it breaks up, sparks fall away behind it and flare out, and its own light floods the last 2 seconds as the glass darkens with it (3.2, 4.9) | look | the companions and the pieces that break off (6.2) |
| D4 | The strike | 1:50 | I+0 to I+46 s | 46 s | The flash. The glass darkens at once. A dome of fire stands low beyond the Sound, 3.4 degrees wide, orange, in front of the Olympics' snow, lighting the fog, the peaks and the mountain's snow for 38 s, hot on your face through the glass. It climbs into a column. **No sound yet.** At I+16 s a smaller flare bursts above the column and to its left (a companion). At I+20 s the gantry shakes and rattles for several seconds (3.2) | look anywhere; the glass's tint follows the flash | the flash, the second sun, the baked fireball, the ring (6.2) |
| D5 | Boarding | 2:36 | I+46 to I+90 s | 44 s | "Board now, please. Stones from the strike reach us in about a minute and a half, and the boom a little after. They cannot hurt the ship." (draft). You walk to the hatch. At I+57 s the last and largest companion bursts low and left of the column, brighter than the Sun for an instant, and the glass darkens once more. The gantry's blast shutters roll down behind you. You sit by a window that looks back northwest; the harness comes down; the seats recline | walk to your seat; press E at it (the sit interaction that exists) | |
| D6 | The stones | 3:20 | I+90 to I+185 s | 53 s (50 s of it at x6, then real time) | A small "x6" on the seatback screen and a soft tick while the column grows. Real time again just before I+143 s: a patter on the pad's roof above the craft, rising to a roar of stones for half a minute, then fading | look around within the harness | the debris (6.2); sound |
| D7 | The boom | 4:13 | I+185 to I+250 s | 26 s (x8, then real time from I+230 s) | The column spreads into an umbrella. At I+237 s the boom: one deep bang and a long rumble; the craft sways in an 18 m/s gust; somewhere outside, glass breaks in the empty gantry. The pilot: "That's the boom. Everyone all right?" (draft) | look | |
| D8 | The roof opens, and the countdown | 4:39 | I+250 s to T+0 | 25 s (x10, real time for 5 s around I+329 s, then real time from T-10) | The pad's roof rolls back, and for about 90 s the craft stands open to the last stones from steep launches: they ping off the armoured hull, and grit hazes the floodlights. At I+329 s a second, long rolling rumble, far weaker than the first: the first companion's boom. "The boom has passed. We go before the dust does. Ten seconds." (draft) | look | the pad's lights stay steady during the x10 (5.1) |
| D9 | Liftoff and the climb | 5:04 | T+0 to T+60 s | 60 s | The roar and the shaking grow; the peak drops away; up through the haze. Out of the west-facing windows: the lowland, the column standing over the Sound, the dust starting east | look; the push and shaking move the view (5.2) | the ascent profile in data (4.5); the craft frame in f64 planet coordinates |
| D10 | Through the hardest shaking | 6:04 | T+60 to T+122 s | 16 s (x4) | High dynamic pressure, then a thud: the booster falls away, flips and lights its engines for home | look | |
| D11 | Near space | 6:20 | T+122 to T+482 s | 36 s (x10) | The sky turns black above; the Earth curves. The Sun rises ahead at about T+170 s while the ground below is still in night (4.6). Behind and below: the column and its umbrella from above, the round scar where Silverdale stood, the dust streaming east over the Cascades. The push builds to 3 g in the last minute (the limit the Shuttle held, 4.5) | look | every effect is a function of time, so a time-lapse is exact |
| D12 | Engine cutoff, and orbit | 6:56 | T+482 to T+532 s | 50 s | Real time again. Cutoff at T+512 s: silence, then weightlessness; a pen floats up from someone's pocket. Earth fills the window. The pilot: "Engine cutoff. Welcome to orbit." (draft) | look; you stay strapped in | the planet from orbit: what the engine already draws |
| D13 | The coast to the gate (a doze) | 7:46 | T+9 min to T+1 h 28 min | 5 s | Cabin lights low: "Rest if you can. About an hour to the gate." (draft). The view dims, the edge-of-sleep look the lifeline already uses (setting 2.1), and brightens with the seatback clock an hour on | none during the dim | the dim post-process (setting 8: 0.3 ms) |
| D14 | The Earth gate | 7:51 | | 30 s | A ring station in orbit grows ahead, Earth beneath it. "Gate in two minutes." (draft). The transport lines up and passes in | look | the gate is a design file built with the construction tools |
| D15 | Through the gate | 8:21 | | 5 s | Black, then sound: the arrival's beat 1, "out of the jump", at the Kintsugi's gateway | none | |
| | The arrival: approach, docking, stepping off | 8:26 to about 9:05 | | about 40 s, then yours | Setting section 5, beats 3 to 5: the mothership between the stars grows from a point of light; the transport passes into Hangar Bay 1; the door opens; the Welcomer at the bottom of the ramp | as section 5: full control from the moment you step off | as section 5 |

### 3.2 The strike, second by second, as seen from the gantry

| I (from the strike) | What happens (numbers from section 4) | Where it shows |
|---|---|---|
| minutes before | the fragment: a star of about magnitude +4 an hour out, 0 ten minutes out, -3.6 at two minutes and -6.6 at thirty seconds (zero phase angle; about 2 magnitudes dimmer lit from the side, 4.6), about 40 degrees up in the northwest; the brighter companions are fainter points on a short line through it | D1 to D3 |
| -29.6 to -23.2 s | companion C1 (20 m) meets the air and bursts 20.9 km up, 9 degrees above level and 116 km away: for an instant about 0.6 times as bright as the Sun, 1.1 kJ/m2 of light at the pad in all (4.9) | a streak, then a flash that lights the lowland as if by day; shadows swing; the glass darkens and clears; a smoke trail hangs |
| -22.1 to -16.4 s | C2 (10 m) bursts 30.2 km up, 12 degrees above level: 0.04 times the Sun at its peak | a smaller flash |
| -16.1 to -10.9 s | C3 (6 m) bursts 36.2 km up, 14 degrees above level: peak magnitude -21, still thousands of times the full Moon | a flare |
| -8.1 s | it meets the top of the air (100 km) at 17.5 km/s and starts to glow, 26 degrees above level; from about 83 km dust and grit stream off its surface, as at Chelyabinsk (4.9) | the streak begins, trailing dust |
| about -4.8 s | it breaks up near 54 km and spreads into a swarm about 620 m wide that still lands as one; pieces under 40 m leave it, fall behind (small pieces slow faster) and burst between 46 and 15 km up, from I-4.1 to I-1.6 s, within about 160 m of its path | the streak flares and widens; sparks fall behind it and flare out |
| -2 to 0 s | it gives the air 19 Mt above 10 km, most of it in the last 1.6 s: 1.5 to 75 kJ/m2 of light at the pad, a range set by how much of it radiates; the program counts none of it (4.9) | the streak floods the land with light; the glass darkens with it, before the strike |
| 0 | the strike on Silverdale, 98 km away | the flash; the glass darkens within one frame |
| +0.18 s | the fireball's strongest light | peak brightness |
| 0 to +38 s | the fireball glows, 2.95 km in radius: 3.4 degrees across from the gantry, its lowest 50 m hidden by the hills east of Dyes Inlet. Outdoors it would bring 4.1 kW/m2 to your face (about three times full sunlight above the air), 156 kJ/m2 in all | the second sun; snow, fog and faces lit from the northwest |
| +5 s onward | the blast front spreads across the lowland, many times faster than sound near the source and slowing toward it (the paper's eqs 62 and 63) | a ring of condensation in the moist air: about 13 km out at +10 s, 35 km at +60 s, 78 km at +3 min; Seattle's waterfront reached at +40 s |
| +15.9 s | C4 (14 m) bursts 25.8 km up, 10 degrees above level and 3 degrees left of the column: 0.13 times the Sun at its peak | a flare above the fireball |
| +20 s | the ground shaking reaches the mountain: magnitude 6.5 at the source, intensity IV to V at the pad ("Dishes, windows, doors disturbed" to "Some dishes, windows broken") | the gantry rattles; a few snow slides on the slopes above |
| +38 s | the glow ends as the fireball cools | the second sun fades to a red column |
| +46 to +90 s | everyone boards; the gantry's blast shutters close | D5 |
| +56.7 s | C5 (28 m), the largest companion, bursts 16.1 km up, 6 degrees above level and 7 degrees left of the column: 1.6 times the Sun at its peak, 2.8 kJ/m2 of light at the pad (as much as full sunlight for 2 s). Under it, 31.7 km west-northwest of the strike, 5.4 kPa breaks windows in the empty foothills | a second sun for an instant, through the gantry's windows as you walk to the hatch |
| about +143 s | the bulk of the debris arrives (stones thrown at the paper's 45 degrees): a layer averaging 1.4 mm, the typical stone 2.7 cm, falling at about 42 m/s | stones on the pad's roof (D6) |
| +237 s | the air blast reaches the mountain: 7.9 kPa and an 18 m/s gust. That is past the 5 kPa the live program labels "Glass windows shatter" and the paper's 6.9 kPa, so the empty gantry loses glass; the shutters and the craft hold | the boom (D7) |
| +240 to +360 s | stones thrown more steeply arrive later (75 degrees at +273 s, 80 degrees at +337 s): the roof opens at +250 s, so the craft stands open to them for about 90 s and its armoured hull takes them; fine grit settles for minutes | stray stones on the hull (D8) |
| about +329 s | C1's boom: 286 Pa at the pad (Collins and others' 2017 airburst fit, 4.9), a long rolling rumble rather than a crack, far weaker than the strike's 7.9 kPa | a second boom (D8) |
| +360 s | liftoff (T+0), east, away from the strike | D9 |
| +373 to +443 s | the booms of C2 to C5, 48 to 404 Pa at the pad | lost under the engines' roar |
| a few minutes after each burst | each companion's surviving stones, 0.03 to 0.05 per cent of its mass (up to 10 to 17 t for C5), land at their falling speed under and downwind of its burst: a 10 cm stone from 30 km takes about 2.5 minutes, a 1 cm stone about 8 | far from the pad; the aftermath's strewn fields |
| +33 to +82 min | the dust cloud, carried east by the winds aloft, reaches the mountain (assumption: winds of 20 to 50 m/s) | the craft is long gone |

### 3.3 The short version

About 3 minutes, for anyone who has seen the full one, and offered to everyone (question 10). It is
the same timeline played with cuts and larger rates:

| Part | Time | Rate | Clock |
|---|---|---|---|
| At the gantry window, the streak | I-15 to I+0 | 1x | 15 s |
| The strike | I+0 to I+30 | 1x | 30 s |
| A fade, then seated for the boom | I+230 to I+250 | 1x | 20 s |
| Countdown | T-10 to T+0 | 1x | 10 s |
| Liftoff | T+0 to T+30 | 1x | 30 s |
| The climb | T+30 to T+512 | x20 | 24 s |
| Orbit | | 1x | 10 s |
| The doze, the gate, through it | | | 3 + 10 + 5 s |
| The arrival's approach and docking | | | 20 s |

The Captain's address is cut to its last two sentences (3.4). Subtitles stay.

### 3.4 The words: the Captain's one address and the pilot's callouts (drafts)

The Captain speaks once, as agreed in 10.3, now over the gantry's speakers before the strike. This
draft runs about 45 seconds spoken. "{site}" is the place name from the impact's data row (6.2):

> Good morning, volunteers. This is your Captain. You can see the new star to the northwest. It is
> a stone from space, a piece left over from one the planetary defense teams turned aside. In about
> a minute it comes down on {site}, across the Sound, a hundred kilometres from this mountain.
> Everyone there has been out of its way for days. Smaller pieces travel with it, and they burst high
> in the air, the first of them before it lands. Watch from these windows; they will darken by
> themselves. You will feel the mountain shake, and then we board, before the stones reach us. The
> boom comes about four minutes after the flash. Then we go: the gate's window opens a few minutes
> after, and the dust reaches this mountain within the hour. Forget not this morning.

The short version keeps "Then we go ..." and the last sentence.

The pilot's callouts (drafts):
- "Board now, please."
- "Stones in about a minute and a half. They cannot hurt the ship."
- "That's the boom. Everyone all right?"
- "Roof opening."
- "Ten seconds."
- "Liftoff."
- "Booster away."
- "Engine cutoff. Welcome to orbit."
- "Rest if you can. About an hour to the gate."
- "Gate in two minutes."

At the gateway the arrival's own line follows, with the Kintsugi ahead (setting 5.2). Fellow
volunteers get a few written reactions of their own: a quiet "Oh." at the flash, someone naming the
town they left.

Written lines carry all of it. A computer voice reads them only when the person has chosen to
install one (CLAUDE.md, AI is optional; [embeddable-ai.md](embeddable-ai.md) holds the voice plan).

### 3.5 The screens: where the numbers are taught

The gantry's screens, and later the seatback screen, show in plain words, by key:
- mission time, and once aloft, height, speed and the push in g;
- the strike's facts: its distance, its size in megatons, and a countdown to when the shaking, the
  stones and the boom reach the mountain and the region's towns;
- a line naming the source ("numbers from the Earth Impact Effects Program").

The screens show the boom as a pressure in kilopascals and what it does ("breaks windows"), never as
decibels: the program's own "dB" figure is referenced to 1 pascal, not the 20 micropascals of
everyday decibels, so it reads about 94 dB too low (4.4).

This teaches real physics without a lesson. It gives deaf players everything the voices say, and it
puts the time-lapse rate where anyone can see it. The screens are drawn with the shared widgets and
theme tokens, like any in-world screen.

### 3.6 Sound: light first, then rock, then air

From the mountain the strike is silent for four minutes:
- **The flash** arrives at the speed of light.
- **The shaking** comes through the rock at about 5 km/s, 20 s later.
- **The stones** fly 98 km on ballistic arcs and arrive 2.4 minutes later.
- **The boom** comes through the air, fast near the strike and slowing to the speed of sound
  (330 m/s), 4.0 minutes later.
- **The companions' booms** come later still, from bursts 116 to 137 km away: the first as a long
  rolling rumble at 5.5 minutes, the rest after liftoff (4.9). Some at Chelyabinsk heard sounds at
  the very moment of the light ("Electrophonic sounds were heard", Popova and others, 2013), long
  before any boom could arrive. The design keeps them out of the default mix, as an optional faint
  hiss at each burst (a data row, off by default), because the silence is the scene's strength.

Being silent is true, and it is the scene's power: the player keeps their own eyes and ears, as in
a Half-Life-style opening. The live music (FEATURES, "Live music and the ship's hum") drops out at
the flash and returns after the boom.

---

## 4. The physics, with real numbers

All strike numbers come from the Earth Impact Effects Program's paper: the equations of Collins,
Melosh and Marcus (2005), with the authors' "Errata and Improvements" of 13 May 2013. The committed
script [intro-departure/impact.js](intro-departure/impact.js) implements them, written from the
paper rather than copied from the program's code, and its output is saved beside it
([impact-output.txt](intro-departure/impact-output.txt)). Where the program's live code
(ImperialCollegeLondon/impact, impact.py, read 2026-12-09) differs from the paper, the script
follows the paper and prints the code's value beside it; Appendix A lists the differences. The
program's airblast revision (Collins and others, 2017) changes only airbursts, not this ground
strike; 4.9 uses it for the companions, which do burst in the air.

Inputs:
- a stony body (3,000 kg/m3, the program's "dense rock");
- **17.5 km/s at the top of the air.** The program's "Typical asteroid impact velocity" is 17 km/s,
  but the paper estimates a fireball only when the speed at the ground exceeds 15 km/s, and the
  program draws none below it. At 17 km/s a 200 m body slows to 14.8 km/s: no fireball, so no heat
  pulse and no fires from heat. The smallest entry speed that keeps a fireball is 17.23 km/s for a
  200 m body, 16.23 km/s for 250 m and 20.3 km/s for 150 m (computed). 17.5 km/s keeps every size
  from 200 m up above the line;
- 45 degrees (its "most frequent" angle);
- sedimentary rock at the site.

### 4.1 The size: as big as it can be

His three tests, applied to five sizes. "At the pad" means the gantry on Tolmie Peak's summit, on
Rainier's northwest flank, 98.1 km from the strike and 1.81 km up, with all of the fireball in view
except its lowest 50 m (4.4); the heat is what a person outdoors would receive. The evacuation radii use the live
program's labels, 5 kPa for "Glass windows shatter" and 20 kPa for wood-frame buildings collapsing,
with the paper's Table 4 lines (6.9 and 26.8 kPa) in brackets.

| Diameter | Energy at entry, at the ground (speed at the ground) | Crater (final) | Once in (the program's estimate) | Evacuation: windows shatter within / wood-frame houses collapse within | At the pad: heat / shaking / stones / boom | Global: dust, peak cooling (4.2) | Verdict |
|---|---|---|---|---|---|---|---|
| 150 m | 194 Mt, 107 Mt (13.0 km/s) | 2.7 km | 18,000 years | 70 (56) km / 28 (24) km | none, no fireball / IV-V / none: under 200 Mt the program keeps the debris inside the fireball's reach / 3.2 kPa | 3.4 Tg, 0.17 °C | no fireball at this speed (it would need 20.3 km/s), and no debris beyond the crater's surroundings: a smaller, darker show |
| 200 m | 460 Mt, 348 Mt (15.2 km/s) | 3.3 km, 420 m deep | 41,000 years | 104 (83) km / 42 (35) km | 70 kJ/m2 (2.4 kW/m2 for 29 s) / IV-V / 2.1 cm / 5.4 kPa | 8 Tg, 0.31 °C | the cautious choice: 60 per cent of Pinatubo's cooling |
| **250 m** | **898 Mt, 767 Mt (16.2 km/s)** | **4.2 km, 450 m deep** | **63,000 years** | **135 (107) km / 54 (46) km** | **156 kJ/m2 (4.1 kW/m2 for 38 s) / IV-V / 2.7 cm / 7.9 kPa** | **16 Tg, 0.48 °C** | **recommended: the largest round size within Pinatubo's cooling** |
| 300 m | 1,551 Mt, 1,399 Mt (16.6 km/s) | 4.9 km | 77,000 years | 166 (131) km / 66 (56) km | 285 kJ/m2 (6.1 kW/m2 for 47 s, two-thirds of a burn dose) / VI-VII / 3.2 cm / 10.6 kPa | 27 Tg, 0.69 °C | 1.4 times Pinatubo |
| 350 m | 2,464 Mt, 2,289 Mt (16.9 km/s) | 5.7 km | 91,000 years | 195 (155) km / 78 (66) km | 468 kJ/m2 (8.5 kW/m2 for 55 s, 99 per cent of the first-degree burn dose) / VI-VII / 3.7 cm / 13.7 kPa | 43 Tg, 0.93 °C | nearly twice Pinatubo |

**Test 1, a large-scale evacuation**, is passed by every size. At 250 m it takes in the whole
Puget Sound region and the south of Vancouver Island (4.3).

**Test 2, a person on Rainier survives**, is passed by every size up to 300 m for people under
cover; at 350 m the heat outdoors comes within 1 per cent of the first-degree burn dose. At 250 m:
- The heat at the pad is two-fifths of the 393 kJ/m2 that gives a first-degree burn at this energy
  (the paper's Table 1 thresholds, scaled as its equation 39), and the watchers stand behind the
  gantry's darkening glass.
- The shaking is mild.
- The stones: a 2.7 cm stone falls at about 42 m/s (computed), so everyone is under a roof by
  I+143 s.
- The boom, 7.9 kPa, breaks windows (past both the program's 5 kPa and the paper's 6.9 kPa), so
  everyone is aboard the transport, behind the gantry's shutters, well before it arrives at I+237 s.
  Nothing at this pressure brings a building down: wood-frame houses fall at 20 to 26.8 kPa.

**Test 3, no years of global harm, decides it** (4.2). By the 2025 study's own dust rule,
Pinatubo's 0.5 °C falls at a 256 m body, so 250 m is the largest round size within it.

What the program says of the 250 m body on the way down: it breaks up near 54 km and spreads into a
swarm about 620 m wide. That is narrower than the crater, so one crater forms. It reaches the ground
at 16.2 km/s with 85 per cent of its energy. The rest goes into the air.

How far its effects reach (computed, the program's thresholds, on the ground):
- clothing ignites within 22 km;
- third-degree burns within 34 km, first-degree within 59 km;
- dry grass ignites within 36 km, deciduous trees within 44 km;
- wood-frame buildings collapse within 46 km (the paper's 26.8 kPa) to 54 km (the program's
  20 kPa);
- windows shatter within 107 km (the paper's 6.9 kPa) to 135 km (the program's 5 kPa), and windows
  are damaged (the program's 1 kPa) as far as 528 km, past Portland and Vancouver.

The paper's own caution on its inputs: the luminous efficiency (the share of energy radiated as
heat and light) is 3 x 10^-3 in the program, but it cites a range of 10^-4 to 10^-2. The seismic
efficiency is 10^-4, within a range of 10^-5 to 10^-3. The heat could therefore be three times
higher or thirty times lower than drawn here. Three times higher, the pad's dose outdoors would
pass the first-degree line, one more reason the watchers stand behind tinted glass. The program
also counts no light from the entry itself, the energy the body gives the air on the way down:
4.9 bounds it at 1.5 to 75 kJ/m2 at the pad in the last 2 seconds, so the glass darkens with the
streak, before the strike.

### 4.2 The global test: dust, soot, and where "years" begins

The program makes no global estimate. Its paper says such calculations "are well beyond the scope
of our simple program" and points to Toon and others (1997). The literature, with dates:

- **Toon, Zahnle, Morrison, Turco and Covey, 1997** (*Reviews of Geophysics* 35): impacts up to
  about 10^4 Mt are dominated by blast, earthquakes and fires over 10^4 to 10^5 km2. Between 10^4
  and 10^5 Mt, "water vapor injections and ozone loss become significant on the global scale". They
  put 10^5 Mt as the lower limit of damage beyond human experience. At 10^5 to 10^6 Mt, dust,
  sulfate and soot reach global optical depths of order 10. By this older measure, 900 Mt is
  firmly regional.
- **Dai and Timmermann, 2025** (*Science Advances* 11, eadq5399, 5 February 2025) is newer and far
  more cautious. It modelled Bennu-type "asteroids with diameters ranging from 465 to 739 m" as
  100, 200, 300 and 400 Tg of dust in a full Earth-system model. The results: peak global cooling
  of about 1.6, 2.7, 3.4 and 4.0 °C, ozone loss of up to about 32 per cent, and "Global mean surface
  cooling persists for more than 4 years". **This is the binding test**, because it is the one that
  finds years of harm at sizes near ours. Its dust follows a stated rule: "The upper limit of the
  estimated total dust amount from 1-km asteroid impacts on land is about 1000 Tg", from Toon and
  others (2016), and its four cases are the bodies that rule gives when the dust grows as the cube
  of the diameter (465, 586, 671 and 739 m).
- **A benchmark within history:** Mount Pinatubo, 1991, put about 20 million tons of sulfur dioxide
  into the stratosphere and lowered global temperatures by about 0.5 °C, temporarily, 1991 through
  1993 (USGS Fact Sheet 113-97, 1997). It is a cooling the world has lived through in modern
  times, so it is the line used here for "not many years of atmospheric poisoning".
- **Soot** is the other road to years of cooling. Robock and others (2007, *Atmospheric Chemistry
  and Physics* 7) took 1 to 5 Tg of black carbon from 100 burning cities and found "significant
  cooling and reductions of precipitation lasting years, which would impact the global food
  supply". Xia and others (2022, *Nature Food*) found that their smallest case, 5 Tg, cut crop
  calories by about 7 per cent in years 1 to 5. A wildfire benchmark: the 2017 fires of British
  Columbia and Washington lifted about 0.1 Tg of smoke into the stratosphere (Peterson and others,
  2018), and a later study put that smoke's lifetime at about five months (Christian and others,
  2019).

**Our sizes by the study's own rule** (computed):
- Dust = 1000 Tg x (diameter / 1 km)^3: 8 Tg at 200 m, 15.6 Tg at 250 m, 27 Tg at 300 m and
  43 Tg at 350 m.
- Peak cooling: a power law fitted to the study's four cases, 0.077 x Tg^0.663 °C, which matches
  each of them within about 0.1 °C (it misses by +0.04, -0.11, -0.01 and +0.10 °C). Carried down
  to our sizes it gives 0.31, 0.48, 0.69 and 0.93 °C (the "Global" column of 4.1). Pinatubo's 0.5 °C falls at 16.7 Tg, a 256 m body.
- How long: in all four of the study's cases the sunlight reaching the surface recovers within
  about 24 months, while the cooling lingers longer as the oceans give back the heat they lost.
  Amounts as small as ours were not run, so the length of the tail at our sizes is not known; a
  peak the size of Pinatubo's is the measure used.

**The uncertainty, stated plainly:**
- **The rule is an upper limit.** The study's 1000 Tg is the upper limit for a 1 km body on land.
- **The fit is stretched.** Our amounts are 3 to 12 times smaller than the study's smallest case.
  The power law gives about twice what a straight line through the study's 100 Tg case would (0.48
  against 0.25 °C at 250 m), which is the cautious side. The study itself notes that, relative to
  their forcing, small dust injections may have longer-lasting effects.
- **Vapour.** The study's dust is "recondensed from vaporized asteroid and target rocks". Our body
  strikes at 16.2 km/s, just above the 15 km/s where the paper's vapour plume begins, so it may
  make much less vapour, and so less dust, than the rule says. The rule also counts only the
  diameter, not the body's density or speed. Either way the dust could differ by a factor of a few
  (assumption).
- **Soot, the largest uncertainty in this design.** At 250 m:
  - Trees ignite within 44 km, a circle of about 6,100 km2, much of it water.
  - Clothing and furnishings ignite within 22 km. That takes in Bremerton, Port Orchard, Poulsbo
    and Bainbridge Island's Winslow.
  - Seattle's downtown, 27.5 km away, takes 70 kPa and 2.0 MJ/m2: buildings down, and its trees
    ignite.

  By Robock's scale (1 to 5 Tg from 100 burning city centres, 0.01 to 0.05 Tg each), the region's
  fires could loft roughly 0.1 to 1 Tg (assumption, an order of magnitude; a 200 m strike burns
  about half the area, 0.05 to 0.5 Tg). That is between the 2017 fires' 0.1 Tg, gone in months, and
  the 1 to 5 Tg that cools the world for years. Two choices keep it at the low end: **a wet-season
  strike** (question 5), with soaked forests, and the evacuation shutting off the region's gas. A
  real fire model, if one is ever built for the disaster system, replaces this estimate.

**So:** 250 m is the largest round size at Pinatubo's line by the study's own numbers. If he wants
room for the soot and the stretched fit, 200 m (0.31 °C) is the cautious choice; 300 m and up go
past Pinatubo (question 3).

### 4.3 Around the Sound (250 m)

| Place | Distance | Heat (the program's ground value) | Air blast, arrival | Shaking | Debris |
|---|---|---|---|---|---|
| Bremerton | 9.8 km | 16 MJ/m2 (everything that can burn ignites) | 609 kPa at 6 s | VII-VIII | a deep blanket of debris |
| Poulsbo | 10.8 km | 13 MJ/m2 | 495 kPa at 7 s | VII-VIII | the same |
| Port Orchard | 12.4 km | 9.9 MJ/m2 | 364 kPa at 9 s | VII-VIII | the same |
| Bainbridge Island (Winslow) | 13.2 km | 8.8 MJ/m2 | 320 kPa at 11 s | VII-VIII | the same |
| Seattle (downtown) | 27.5 km | 2.0 MJ/m2 | 70 kPa at 40 s | VI-VII | about 6.5 cm, with rocks near a metre |
| Gig Harbor | 36.1 km | 1.1 MJ/m2 | 42 kPa at 62 s | VI-VII | about 3 cm |
| Tacoma | 47.5 km | 0.63 MJ/m2 | 25 kPa at 92 s | VI-VII | about 1.3 cm |
| Everett | 52.3 km | 0.51 MJ/m2 | 21 kPa at 105 s | VI-VII | about 1 cm |
| Port Townsend | 52.7 km | 0.50 MJ/m2 | 21 kPa at 107 s | VI-VII | about 1 cm |
| Olympia | 69.2 km | 0.27 MJ/m2 | 13 kPa at 153 s | VI-VII | about 4 mm |
| Port Angeles | 76.0 km | 0.21 MJ/m2 | 11.5 kPa at 173 s | IV-V | about 3 mm |
| Victoria, British Columbia | 100.4 km | 0.10 MJ/m2 | 7.6 kPa at 244 s | IV-V | about 1.3 mm |
| Bellingham | 124.2 km | 0.05 MJ/m2 | 5.6 kPa at 314 s | IV-V | under 1 mm |
| The pad on Tolmie Peak | 98.1 km | 0.16 MJ/m2 (all but the lowest 50 m in view) | 7.9 kPa at 237 s | IV-V at 20 s | 1.4 mm, 2.7 cm stones |

The arrival times follow the paper's equations 62 and 63, which let the shock run faster than sound
where its pressure is high; the program's simpler distance over 330 m/s (its eq 64) would put
Seattle at 83 s and the pad at 297 s, 43 s and 60 s late. The shaking within 60 km follows the
paper's eq 41a, M - 0.0238 r; the live code drops a zero (0.00238), which shows VII-VIII as far as Port Townsend.

Near the crater the program's simple rules strain (its debris sizes there are rough), but the
picture is plain:
- The Kitsap towns are destroyed.
- Seattle is badly damaged: wood-frame houses and weaker buildings down, and fires.
- Tacoma, Everett and Port Townsend, at 21 to 25 kPa, sit at the wood-frame collapse line (the
  program's 20 kPa, the paper's 26.8 kPa): many houses down or wrecked.
- Olympia, Port Angeles and Victoria lose their windows, and light structures are damaged;
  Bellingham loses windows.
- The pad loses glass and nothing else.

Shown in the game, the region is empty when it happens (2.2).

### 4.4 The view from the mountain

- **The pad's place** (a data value, question 4): the summit of Tolmie Peak, on Rainier's
  northwest flank above Mowich Lake: 1,811 m at 46.9582 N, 121.8773 W (the USGS 10 m elevation
  model, NED). The strike lies on a bearing of 321 degrees, 98.1 km away (computed by haversine on
  a 6,371 km sphere; 98.2 km on the WGS84 ellipsoid), and 101 km from Mowich Lake.
- **The summit, not the ridge below it.** An earlier draft put the pad at 46.9531 N, 121.8766 W,
  0.56 km south-southeast of the summit, on ground about 1,589 m up. From there the peak's own
  ridge crosses the line to the strike 0.59 km out at 1,799 m, standing about 19 degrees above
  level, and hides the whole fireball (USGS NED 10 m samples). Any other pad point gets the same
  check before it is used (rung 11).
- **Looking down** (computed): the angle below level of a point at sea level a distance d away,
  seen from height h, is atan((h + d^2 / 2R) / d), because Earth's curve drops the point a further
  d^2 / 2R (0.76 km at 98 km). From the pad the site is 1.50 degrees below level (1.44 with the
  air's usual refraction, coefficient 0.13); from Mowich Lake 1.31; from Rainier's summit 2.74;
  from the climbing craft of the variant (15.6 km up, 108 km away) 8.69. The sea horizon from 1.81 km is
  152 km away and 1.37 degrees below level, so the site lies just short of where the Sound would
  meet the sky.
- **Behind the strike** stands the Olympic Mountains' eastern front, about 1.2 to 1.3 km high and
  136 km away (SRTM samples near 47.89 to 47.91 N, 123.00 to 123.04 W). On the two profiles
  sampled its skyline is 0.83 to 0.85 degrees below level (0.75 to 0.77 with refraction), and lower
  in places across the dome's width. The fireball's dome, 3.44 degrees wide (bearings 320 to 323),
  rises from 1.50 degrees below level to 0.22 degrees above it (0.28 with refraction), so its top
  stands about 1.1 degrees above the skyline behind it. The higher summits are off to the left: The
  Brothers (2.09 km, 122 km away) and Mount Constance (2.37 km, 131 km) stand at bearings 310 and
  314, 7 to 12 degrees left of the strike and clear of the dome.
- **The line of sight.** Elevation samples from the SRTM 30 m survey along the line from the summit
  (taken on 2026-12-09 by the agents that reviewed this design, through opentopodata.org) show:
  - Near the pad the ground falls away. The first 2.9 km stay below the sight line to the shore, by
    about 30 m or more at the closest, within 100 m of the summit. SRTM's 30 m cells smooth a summit
    by tens of metres, so this margin is the least certain figure here; rung 11 repeats it.
  - The line clears the lowland everywhere except at the last hills east of Dyes Inlet, near
    47.602 N, 122.644 W, about 6 km short of the site. Their 115 m hide the lowest 44 to 50 m at
    the site (computed, with and without refraction), so 98 per cent of the dome is in view (the
    paper's eq 36 applied to a hidden base).
  - The line from Paradise, on the south side, passes about 1.5 km below the mountain's own
    ridges: the south side has no view. Rainier's summit (4.39 km, 112.8 km away) sees the strike
    clearly but is no place for a pad.

  Rung 11 repeats every one of these checks in the engine's own terrain.
- **The heat:** 156 kJ/m2 over 38 s, or 4.1 kW/m2 on average, for a person outdoors. That is about
  three times the Sun's power above the air (1,360.8 W/m2) and two-fifths of the 393 kJ/m2 that
  gives a first-degree burn.
- **The boom** (computed): 7.9 kPa is a sound pressure level of about 172 dB referenced to 20
  micropascals (20 log10(7,850 / 0.00002)), one deep pressure pulse rather than a held tone. The
  program would print 78 "dB" for it, because it references 1 Pa; the screens give kilopascals only
  (3.5).
- **The mountain itself:** shaking of IV to V is mild. A few snow and rock slides on the steep
  slopes above are plausible and harmless to a pad on a summit, out of the valleys (assumption).

### 4.5 The climb: real ascent data, and why it is safe to go

The anchors are the Space Shuttle's, from NASA's *Wings in Orbit* (2011), chapter "The Space Shuttle
and Its Operations":
- booster separation at "approx. 0:02:02", at "Elevation 50 km" (the figure; its text says "about
  45 km (28 miles)");
- main engine cutoff at "approx. 0:08:32", at "Elevation 117 km";
- the engines throttled near shutdown "to preclude the vehicle from exceeding 3 gravitational force
  (3g) limits".

Between the anchors the height is interpolated (computed, an estimate):

| T | Height | Note |
|---|---|---|
| +60 s | about 12 km | the hardest shaking (high dynamic pressure); above most cloud (the engine's Earth cloud slab is 1 to 12 km, data/planets/earth.ron) |
| +122 s | 45 to 50 km | booster separation |
| about +170 s | about 62 km | the Sun rises for the craft, if it is 8 degrees below the ground's horizon at liftoff (computed; the hour before sunrise, question 5) |
| +512 s | 117 km, about 1,500 km downrange (estimate) | engine cutoff, 3 g in the last minute |

Why the Shuttle: it is the best-documented crewed ascent, and its orbiter (about 37.1 m long, Wings
in Orbit) is the size class of the recommended transport (question 9). At a passenger limit of 3 g,
time to orbit cannot shrink much however far ahead the craft is: 9.4 km/s at a steady 3 g takes
320 s, and at 2.5 g, 383 s (computed). The time-lapse shortens the climb, not the physics.

**Why liftoff at I+360 s is safe** (computed):
- The air blast has passed the pad (I+237 s).
- The debris: the bulk, thrown at the paper's 45 degrees, lands at the pad at I+143 s and
  everywhere within 500 km by I+334 s. Stones thrown more steeply land later: at the pad, those
  thrown at 75 degrees at I+273 s and at 80 degrees at I+337 s; 500 km out, a 60-degree stone takes
  about 420 s (flat ground and no air: t = sqrt(2 r tan a / g), not in the paper). Fine grit
  settles for minutes. So **the bulk has landed, not every stone**: the craft waits under the pad's
  roof until I+250 s, the roof rolls back, and for about 90 s the craft stands open to the 75- and
  80-degree stones before the climb goes east, away from the strike, through the thinning tail of
  the fall. The transport's hull is armoured, as a craft built to fly where orbital debris is the
  everyday hazard must be (assumption: its design file carries the armour), so the last stray
  stones ping off it.
- The dust cloud, carried east by winds aloft of 20 to 50 m/s (assumption), needs 33 to 82 minutes
  to cover the 98 km to the mountain. That is the story's reason to go soon after the boom.

### 4.6 What it looks like

- **The new star before the strike.** A 250 m body with a typical albedo of 0.15 has an absolute
  magnitude of about 20.7 (D = 1329 km / sqrt(albedo) x 10^(-H/5), Pravec and Harris 2007).
  Coming at 17.5 km/s, at zero phase angle (computed), it shines about:
  - +3.8 one hour out;
  - -0.1 ten minutes out;
  - -3.6 two minutes out;
  - -6.6 thirty seconds out.

  Lit from the side (an assumed 60-degree phase angle) it is about 2 magnitudes dimmer (the standard
  H-G phase law with G = 0.15, computed): a faint star ten minutes out, Venus-bright in the last
  minute. It comes from the northwest, out of the dark part of the dawn sky (a choice of ours,
  assumption). A path at 45 degrees from the northwest puts the star high in that sky, not low:
  about 46 degrees up an hour out, 41 degrees at ten and at two minutes, 37 at thirty seconds and 26
  as it meets the air, and then it slides down to the strike in the last 8 seconds (computed with
  Earth's pull and turning, the script's section 11). Earth's pull also brings it a little nearer
  than 17.5 km/s times the time, so it is 0.15 magnitudes brighter than the figures above at ten
  minutes and 0.4 at an hour. Its companions are fainter points on a short line through it (4.9).
- **The entry.** It crosses from 100 km to the ground in 8.1 s (computed). The Chelyabinsk fireball
  of 2013, from a body about 20 m across, peaked at magnitude -27.3 at 29.7 km up (Popova and
  others, 2013), and to nearby observers looked about 30 times brighter than the Sun (Brown and
  others, 2013). A body twelve times wider dwarfs it, and the glass's tint is not decoration.
- **The fireball.** The paper: "the fireball appears as a "second sun" in the sky". From the gantry
  it is 3.4 degrees across, against the Sun's 0.53, and orange-white at the program's 3,000 K. Its
  peak comes 0.18 s after contact. It stands low: its base 1.5 degrees below level and its top just
  above eye level, about 1.1 degrees above the Olympic Mountains' eastern front behind it, whose
  snow it lights (4.4).
- **The sky and the ring.** Weather is data. Recommended: a clear, humid winter morning after rain,
  with fog lying in the lowland's valleys and over the water. That gives soaked forests (4.2), the
  whole dome in view but its lowest 50 m, and air moist enough that the blast front raises a
  short-lived ring of condensation as it passes (the "Wilson cloud" of nuclear tests, Glasstone and
  Dolan 1977, cited by the paper). A low cloud deck over the lowland is a weather row of its own
  (question 5): it would hide the dome's lower part and glow from beneath around it, and the heat
  worked out here for a clear sky becomes the worst case. Hunga Tonga in 2022 shows how such a
  front looks from above: "an atmospheric wave became visible in 10-min-resolution near-infrared
  geostationary imagery", its front moving at a phase speed "of 318.2 ± 6 m s−1". Its plume rose to
  "more than 30 km tall with overshooting tops above 55 km" (Wright and others, 2022).
- **From near space (D11).** The column and its umbrella, seen from above against the dark ground.
  The Sun reaches the column's upper part before it reaches the land, because anything 60 km up
  sees a Sun 8 degrees below the ground's horizon (computed). The dust streams east on the winds.
- **From orbit (D12).** At cutoff the strike is far behind. The column's top shows over the Earth's
  edge if it stands high enough (a 26 km plume top shows from 1,800 km away at 117 km height,
  computed). D11 is the scene's composed view; D12 is the farewell.

### 4.7 The water: what waves the strike sends round the Sound

Silverdale sits at the head of Dyes Inlet. Dyes Inlet joins Sinclair Inlet at Bremerton through
the Port Washington Narrows, and reaches the main Sound through Rich Passage. **The site is set on
land at the shore** (a data value): the crater, 4.2 km across and about 450 m deep, takes in the
north end of the inlet and floods into a round bay.

- **The 2005 paper does not compute tsunamis, and says why:** it needs the water's depth all along
  the path and the shape of each shore. After early "spectacular estimates", other work suggests
  impact waves "break on the continental shelf and pose little threat to coastal locations" (the
  "Van Dorn" effect). Its authors decided against including such an estimate "until the experts
  have sorted out the actual size of the effect".
- **The 2013 errata add a crude rim-wave rule,** used here as an estimate. The largest wave is the
  smaller of D_tc / 14.1 and the water's depth, where D_tc is the crater the body opens in the
  water. It peaks at R_rw = 3 D_tc / 4 from the strike and falls off as one over the distance beyond
  it. The rule assumes one depth everywhere: "we estimate the amplitude and arrival time a given
  distance from the impact by assuming that the water depth is constant". The live program puts the
  peak at the whole diameter instead, which makes every wave 4/3 too high; this design follows the
  errata.
- **A strike on land makes no wave in the program at all.** What the inlet takes from a strike at
  its shore (the crater's rim and the debris falling into the water, and slides set off by the
  shaking) is judgement, not computed. The numbers below are for a strike in the inlet itself: an
  upper bound on anything the shore strike could send.
- **The inlet's depth is unchecked.** NOAA's 2021 survey of Dyes Inlet (H13491, its report approved
  9 November 2021) found depths down to 41.2 m below mean lower low water across its area. The depth
  at the strike point, at the inlet's shallow head, is assumed at 10 to 20 m, to be checked against
  the survey's depth grids in rung 1.
- **A strike in Dyes Inlet** (250 m): the body opens a crater 5.6 km across in the water, so the
  wave starts at the water's depth and peaks 4.2 km out (computed). Upper bounds, for 10 to 20 m of
  water:
  - 4.3 to 8.6 m on the Bremerton waterfront (9.8 km), 8 to 16 minutes after the strike;
  - 3.4 to 6.8 m at Port Orchard (12.4 km);
  - 3.2 to 6.4 m at Bainbridge Island (13.2 km);
  - 1.5 to 3.1 m at Seattle (27.5 km), 22 to 46 minutes after.

  At the survey's deepest 41.2 m they would be about twice as high. Seattle's figure is a loose
  upper bound: the rule assumes one depth, and the wave must squeeze through the Port Washington
  Narrows and Rich Passage, narrow channels that choke it.
- **Why not the main basin.** Puget Sound south of Admiralty Inlet averages 62.5 m deep and reaches
  nearly 300 m (Encyclopedia of Puget Sound). By the same rule, a strike there would send a wave of
  about 9.5 m (62.5 m of water) to 23 m (150 m of water) to Seattle's waterfront, 8 to 19 minutes
  later (computed). That is why the site stays on the Kitsap shore.
- **Waves the shaking starts.** Intensity VII to VIII on the Kitsap shore, and VI to VII round the
  rest of the Sound, can bring down bluffs into the water. The Sound has had real tsunamis:
  - Water surged from Puget Sound over tidal marshes about 1,000 years ago, when the Seattle Fault
    moved (Atwater and Moore, 1992).
  - A landslide at the Tacoma Narrows in 1949 raised a wave of about 2 m, three days after a
    magnitude 7.1 earthquake (a later paper's summary of Chleborad 1994; not read directly).
- **On the shores, then:** the waterfronts of Dyes and Sinclair Inlets take waves of a few metres
  at most from the strike, the main basin less, plus local slide waves. All of it happens in an
  empty region. In the aftermath the round bay is the scar.

### 4.8 The journey to the gate, and how it is shortened

- **The gate in low orbit** (assumption: 400 km, an orbit of 92.4 minutes, computed). A launch timed
  to meet its target within the first orbit is real: Gemini 11 docked with its Agena target about 94
  minutes after liftoff in 1966 (NASA). Such a launch window is short, which is the reason the
  transport cannot simply leave earlier or later (2.2).
- **Shortened by a doze (D13).** About an hour passes in a 5-second dim, the edge-of-sleep look the
  lifeline already uses. People sleep on long rides, and the seatback clock shows the hour. During
  the climb the time-lapses shorten it instead, because nobody dozes at 3 g.
- **A world "At Earth"** (2.4): the doze covers a transfer to the Kintsugi's high orbit instead, for
  example 5.3 hours from 400 km to geostationary height (computed).
- **Through the gate:** the jump is made up, and the Library says so (2.6). What the passenger feels
  is the arrival's beat 1: black, then sound.

### 4.9 The fragments: one big body, smaller ones with it, and pieces breaking off

His image (1.1, 2026-12-09): "one big asteroid and then various smaller ones with some breaking off
on the descent". Every figure here is the script's section 11 (computed), on the paper's own entry
model (its eqs 8 to 20), checked against a real breakup. The companions' sizes and times are data,
choices of ours (assumption).

**Why a stone from space breaks up.**
- The air pushes on the front of a body with a pressure of rho v^2 (its ram pressure). At 17.5 km/s
  in the paper's air that is 1 kPa at 100 km, 10 kPa at 83 km, 0.17 MPa at 60 km, 2.3 MPa at 39 km
  and 7.2 MPa at 30 km (computed). The body breaks when that pressure passes its strength. The
  paper's strength for stony rock of 3,000 kg/m3 (its eq 9) is 0.335 MPa, reached at 54.5 km
  whatever the size (its eq 11).
- Real stony bodies are weaker than their rock, because they are cracked. Chelyabinsk's meteorites
  withstand about 330 MPa, yet the body's lightcurve is modelled with "fragmentation starting at a
  low 0.2 MPa dynamic pressure", the smaller pieces tolerating more (Popova and others, 2013). Its
  "dust formation and fragmentation started around 83 km and accelerated at 54 km" (the same
  paper). "The first break-up occurred at the height of about 47 km", the large-scale disruption
  came at 39 to 30 km, and "About 95 % of mass was lost at heights above 30 km" (Borovička and
  others, 2014). Its mass was lost from the surface first, its dust trail reaching 70 km up, and
  it was "not a rubble pile" (the same abstract).
- **The model, checked:** run on Chelyabinsk (19.8 m, 3,300 kg/m3, 19.16 km/s, 18.3 degrees, the
  manuscript's measured entry), the paper's model breaks it at 52.9 km against the observed 54 km,
  and bursts it at 30.8 km against the observed peak at 29.7 km (computed). Tunguska (30 June 1908)
  is the larger reference: "the 2150 km2 wide devastation of the Siberian taiga" with no sure
  crater (Foschini and others, 2018), from a body whose energy is put at 3 to 50 Mt (Popova and
  others, 2014). One hypothesis that paper reviews makes it a pair: a main body that burst about
  8 km up and a smaller companion that went on to the ground (Longo and others, as Foschini and
  others summarize them; not settled). A 60 m stony body at 15 km/s, a guess at Tunguska since its
  size and speed are unknown, bursts at 3.7 km in the same model.

**The main body, 250 m, on the way down** (seen from the pad, northwest, bearing 318 to 321):
- It meets the air at I-8.1 s, 26 degrees above level, and starts to glow. It hardly slows until
  it breaks: "There was almost no deceleration until peak brightness" at Chelyabinsk (Popova and
  others, 2014), and the model keeps the 250 m body at 17.50 km/s down to 54.5 km.
- From about 83 km up, dust and grit stream off its surface, as at Chelyabinsk, leaving a trail
  down the sky. Chelyabinsk's trail then split "leading to two cylindrical vortices" as its hot gas
  rose (Popova and others, 2013), a detail worth keeping in the trail's look.
- It breaks up at 54.5 km, at I-4.8 s, 18 degrees above level, and flattens into a swarm 620 m wide
  that lands as one (4.1). The model keeps the swarm inside one shock.
- **Pieces breaking off.** A piece leaves its parent's shock only if it is smaller than about 0.16
  of the parent (Laurence and others, 2007, as Foschini and others quote them): under 40 m here.
  Once out, each falls on its own: being smaller, it slows faster, drops behind the main body and
  bursts higher. It is pushed sideways at 5 to 180 m/s (Passey and Melosh's dispersion equation,
  with its empirical factor of 0.02 to 1.52, as Foschini and others quote it), so it is still
  within about 160 m of the main path when it bursts. Chelyabinsk's major fragment moved sideways
  at "400 m/s, much larger than expected" (Borovička and others, 2014), so the upper end is the
  realistic one. From the pad they are sparks falling away behind the streak and flaring out, not
  streaks of their own:

  | Piece shed | Bursts at | When | Energy | From the pad | Light at the pad |
  |---|---|---|---|---|---|
  | 2 m | 45.8 km | I-4.1 s | 0.1 kt | 16 degrees up, 150 km | 0.2 J/m2 |
  | 5 m | 38.1 km | I-3.4 s | 2.1 kt | 14 degrees, 141 km | 5.5 J/m2 |
  | 10 m | 30.2 km | I-2.8 s | 24 kt | 12 degrees, 131 km | 72 J/m2 |
  | 20 m | 20.9 km | I-2.1 s | 281 kt | 9 degrees, 120 km | 1.0 kJ/m2 |
  | 30 m | 15.1 km | I-1.6 s | 1,150 kt | 6 degrees, 114 km | 4.5 kJ/m2 |

  One of each together is 0.23 per cent of the main body's mass, so **the main strike's figures
  stand**. How many pieces break off, and of which sizes, is data; many small ones and a few large
  is the likely mix (assumption).
- **Its own light, which the program does not count.** The program draws only the fireball after
  the strike. On the way down the swarm gives the air 1.0 Mt above 30 km, 19 Mt above 10 km, and
  131 Mt in all, 15 per cent of its entry energy (computed). The light from above 10 km, most of it
  in the last 1.6 s, brings 1.5 kJ/m2 to the pad at the program's luminous share (3 x 10^-3), and
  75 kJ/m2 at Chelyabinsk's (90 kT of light from about 590 kT, all "uncertain by a factor of two",
  Popova and others, 2013). The top of that range is half the fireball's whole dose in a twentieth
  of the time. At Chelyabinsk, people who looked at the fireball "found it painful", and 25 of 1,113
  people outdoors were sunburned (the same paper). So the gantry's glass darkens with the streak,
  not only at the strike, and nobody watches from outdoors (5.1). What it gives the air below 10 km
  merges into the strike's own fireball, as the program assumes.

**The companions.**
- **Where they come from.** The deflection that turned the parent aside also knocks boulders
  loose. DART's impact left Dimorphos with "an extensive population of co-moving boulders", the
  largest about 7 m, drifting apart at 0.30 m/s across the sky (Jewitt and others, 2023). At that
  pace the string here, 1,400 km from first to last, opens in 54 days (computed: 79.5 s x 17.5 km/s
  / 0.30 m/s). The companions are bigger than DART's boulders, as a bigger deflection's would be
  (assumption).
- **Why they land apart.** The pieces of comet Shoemaker-Levy 9 hit Jupiter over 16 to 22 July 1994
  at about the same position relative to the planet's centre, but "because the planet is rotating
  the impacts occurred at different points in the atmosphere" (NASA NSSDC). The same holds here: a
  piece on the main path that arrives dt later meets ground that has turned 0.313 km x dt farther
  east (Earth's surface moves east at 313 m/s at 47.6 degrees north, computed), so it lands that
  much farther west, and earlier pieces land east. A spread across the path as large is just as
  possible; these are kept near the line so they show in one part of the sky (assumption).
- **None reaches the ground whole.** The smallest stony piece that reaches the ground as a swarm at
  17.5 km/s and 45 degrees is 82 m (computed); everything smaller bursts in the air, as Chelyabinsk
  did. So the strike still leaves one crater. A companion of 90, 100 or 120 m would land, at 4.9,
  6.8 or 10.0 km/s, and open its own crater of 1.2, 1.5 or 2.0 km: a variant row, not recommended,
  because a second crater breaks the single round bay of the story.
- **The five** (sizes and times are data; each burst's figures computed):

  | | Size | Streak starts, bursts | Burst height, energy | From the pad | Peak brightness (Sun = 1); light at the pad | Its boom at the pad | Under the burst (ground zero from the strike) | Stones that land |
  |---|---|---|---|---|---|---|---|---|
  | C1 | 20 m | I-29.6 s, I-23.2 s | 20.9 km, 281 kt | 9.0 degrees up, bearing 323, 116 km | 0.59; 1.1 kJ/m2 | I+329 s, 286 Pa | 2.2 kPa (16.9 km north-northwest) | 4 to 6 t |
  | C2 | 10 m | I-22.1 s, I-16.4 s | 30.2 km, 24 kt | 12.2 degrees, 322, 129 km | 0.04; 75 J/m2 | I+373 s, 101 Pa | 0.53 kPa (27.2 km northwest) | 0.5 to 0.8 t |
  | C3 | 6 m | I-16.1 s, I-10.9 s | 36.2 km, 4.0 kt | 14.0 degrees, 321, 137 km | 0.006; 11 J/m2 | I+404 s, 48 Pa | 0.22 kPa (34.4 km northwest) | 0.1 to 0.2 t |
  | C4 | 14 m | I+9.9 s, I+15.9 s | 25.8 km, 80 kt | 10.1 degrees, 318, 130 km | 0.13; 0.24 kJ/m2 | I+409 s, 157 Pa | 1.0 kPa (30.1 km northwest) | 1.3 to 2.2 t |
  | C5 | 28 m | I+49.9 s, I+56.7 s | 16.1 km, 905 kt | 5.9 degrees, 314, 127 km | 1.6; 2.8 kJ/m2 | I+443 s, 404 Pa | 5.4 kPa (31.7 km west-northwest) | 10 to 17 t |

  - **Peak brightness** is Chelyabinsk's peak, magnitude -27.3 at 100 km (Popova and others,
    2013), scaled by each burst's energy and distance (assumption: the peak grows with the
    energy), against the Sun's -26.74. The light at the pad uses Chelyabinsk's radiated share.
  - **The booms** use the airburst fit of the program's live code, which replaced the 2005 paper's
    eqs 55 and 56 (they stand commented out beside it in impact.py) and which the program links to
    Collins and others (2017). Checked on Chelyabinsk (588 kt at 29.7 km), the fit gives 431 Pa at
    100 km, close to the model of the real damage, windows broken where the pressure passed about
    500 Pa, out to 108 km (Popova and others, 2013); the 2005 equations give 137 Pa there, too
    low. Collins and others find the simple model "broadly consistent" with fuller ones far from
    ground zero; beneath a burst they differ by about a factor of two either way (their abstract).
    The pad lies almost straight ahead of the companions' path, and straight ahead of Chelyabinsk
    there was "little coherence of the shockwave in forward direction", its disturbance long rather
    than sharp (Popova and others, 2013), so each boom reaches the pad as a long rolling rumble
    rather than a crack.
  - **Under the bursts**, inside the evacuated region, glass is damaged beneath C1 and C4 (the
    program's 1 kPa line) and shatters beneath C5 (its 5 kPa line), in empty country between Hood
    Canal and the Olympic foothills. Nobody is there.
  - **Stones that land**: at Chelyabinsk "The combined 4-6 t of surviving meteorites is only
    0.03-0.05% of the initial mass" (Popova and others, 2013), and the same share is used here.
    They fall at their falling speed, minutes after each burst: a 10 cm stone from 30 km takes
    about 2.5 minutes, a 1 cm stone about 8 (computed, the paper's air, a drag coefficient of 0.5).
    The winds carry them: Chelyabinsk's lay along "prevailing NW winds of 5-15 m/s" (the same
    paper), so each strewn field lies a few kilometres downwind of its ground zero. At Chelyabinsk
    the largest, a stone of a few hundred kilograms, punched through the 70 cm ice of Lake
    Chebarkul.

**What the gantry sees of them** (the beats, 3.1 and 3.2):
- **D1 and D2:** the star, about 40 degrees up in the northwest, with fainter points on a short
  line through it that keep pace: between I-105 s and I-60 s, C1 brightens from magnitude 3.3 to
  1.6 and C5 from 4.0 to 3.3 (lit from the side, computed); the rest are fainter.
- **D3:** C1's streak from I-30 s and its flash at I-23 s, about half as bright as the Sun for an
  instant: the lowland and the Olympics stand out as if by day, shadows swing across the gantry as
  the light moves, and the glass darkens by itself, the Captain's promise kept before the strike.
  Its smoke trail hangs. C2 and C3 flare at I-16 s and I-11 s. At I-8 s the star itself streaks,
  shedding dust, and from I-4.8 s sparks fall away behind it and flare out before the strike.
- **D4 and D5:** C4 flares above and left of the column at I+16 s; C5, the largest, bursts low and
  left of it at I+57 s, brighter than the Sun for an instant, as the volunteers walk to the hatch.
- **After:** the trails hang in the northwest sky, lit by the fireball's glow and drifting with the
  winds; the climb looks back on them lit by the dawn (D11). C1's boom reaches the pad at I+329 s,
  while the roof is open (D8); the other four come after liftoff, under the engines' roar.

**Building them** (6.2, rung 5): each streak is an emissive trail whose brightness and width follow
the energy each body gives the air at each height (the pancake's curve for the main body, the same
model for each piece); each burst is one brief light through the same transient-light system as the
flash, one at a time; the sparks are GPU particles; the smoke trails are slowly spreading density
ribbons that the cloud march reads, so the fireball and later the Sun light them. All of it is a
pure function of the timeline, drawn on each machine, never networked.

---

## 5. Accessibility

### 5.1 The flash

- **The rule.** WCAG 2.2's success criterion 2.3.1 reads: "Web pages do not contain anything that
  flashes more than three times in any one second period", "or the flash is below the general flash
  and red flash thresholds". Its definitions (W3C, Understanding 2.3.1, updated 17 September 2025):
  - **a general flash** is "a pair of opposing changes in relative luminance of 10% or more of the
    maximum relative luminance (1.0)" "where the relative luminance of the darker image is below
    0.80";
  - **a red flash** is "any pair of opposing transitions involving a saturated red";
  - **the area limit** is that "the combined area of flashes occurring concurrently occupies no more
    than a total of .006 steradians" "within any 10 degree visual field on the screen".

  The broadcast guidance is ITU-R BT.1702-3, "Guidance for the reduction of photosensitive
  epileptic seizures caused by television" (November 2023).
- **Who it protects.** The Epilepsy Society says that among people with epilepsy, "around 3% have
  photosensitive epilepsy". "Lights that flash or flicker between 16 and 25 times a second are the
  most likely to trigger seizures", and most people who develop it are "between the age of 7 and
  19 years old" (page updated 10 November 2026). On a large television at close range, the strike
  fills far more than a 10-degree field.
- **By design, in every mode,** the strike is ONE flash: a single rise, then a fall stretched over
  the 38-second glow, never a strobe. Nothing in the scene flickers faster than 3 Hz: no lightning
  in the column faster than that, no strobing warning lights, no pulsing red. A flash counter that
  applies WCAG's definitions to captured frames becomes permanent dev tooling (rung 2's gate, 6.4).
- **The companions' bursts are flashes too** (4.9), one rise and fall each, at I-23, I-16, I-11,
  I+16 and I+57 s: never closer than 5 s apart, so never three in a second. The pieces breaking off
  the main body flare five times within 2.5 s just before the strike; they are drawn as points, far
  inside WCAG's area limit, and the light they cast is folded into the streak's one steady rise
  rather than drawn as separate pulses. The flash counter checks all of it.
- **The time-lapses count too.** At x4 to x20 (D6, D7, D8, D10, D11 and the short version's climb),
  anything that blinks on a steady beat is sped up by the same factor: a pad beacon blinking once a
  second becomes 10 blinks a second at x10. So during every time-lapse, beacons, navigation lights
  and warning lamps go steady or dark, the cabin's own lights stay steady, and any flicker in the
  column or the engine's glow is held below 3 Hz as rendered, after the speed-up. The flash counter
  runs on the time-lapsed frames as they are drawn, not on the world's clock.
- **The warning before the first play.** One screen before D0, in a draft: "This opening shows a
  bright flash from a meteor strike seen from far away. If bright flashes affect you, choose
  Reduced flash, or skip to the arrival." Its buttons are Reduced flash, Full, and Skip to the
  arrival. The choice is saved, and lives in Settings > Accessibility too (the GUI-first rule).
- **Reduced flash** caps how far the brightness rises at the strike, keeping the step below the
  general flash threshold, and stretches the rise over a second. In the story it is the glass's tint
  darkening before the flash peaks. The same setting dims the entry streak, the companions' flashes
  and the second sun's light on faces and snow. It becomes the default if the person's system asks
  for reduced motion.

### 5.2 Motion and sound

- **Motion.** The gantry's rattle, the launch shaking, the push of the climb, the float at cutoff
  and the time-lapses all move or change the view. A "Camera shake" setting (full, gentle, off)
  and the existing field-of-view setting follow the Game Accessibility Guidelines: "Avoid any
  sudden unexpected movement or events" and "Provide an option to turn off / hide background
  movement". The time-lapse speeds the world outside, never the camera. Controller rumble carries
  the shaking for anyone who turns camera shake off.
- **Sound.** The boom and the stones are mixed within the game's normal loudness range, never
  above it, and each has a caption.

### 5.3 Subtitles and captions

- Every spoken line has a subtitle by key, on by default for the first play ("Provide subtitles for
  all important speech", Game Accessibility Guidelines, basic).
- Key sounds get captions: [the ground rumbles], [stones drum on the hull], [a deep boom], [the
  engines roar], [a thud as the booster separates].
- Size, background and speaker names follow the shared subtitle settings ("Allow subtitle/caption
  presentation to be customised").
- No information is carried by sound alone: the screens show it too (3.5).

### 5.4 Skipping, the short version, and replay

- **Skipping.** Holding a key skips to the arrival after the first time, as setting 5.7 already
  says, and the short version becomes the default then. Question 10 recommends one addition: a
  "Skip to the arrival" item in the pause menu even on the first play ("Offer a means to bypass
  gameplay elements that aren't part of the core mechanic", intermediate).
- **Replay.** A "Watch the departure" button in the Library's story shelf and in Characters ("Allow
  all narrative and instructions to be replayed").

### 5.5 A content note

The warning screen also says plainly that the opening shows an asteroid strike on real places, seen
from far away, and that in the story everyone had moved out of its way. A disaster scene can affect
people who have lived through one, or who live there.

---

## 6. Building it in the engine

The rules (CLAUDE.md, "Realistic-first" and "Dual modes, open source, and a compute budget"):
- the 2030 technique, not a placeholder;
- open source only, with our own tools where none exist;
- every effect with its per-frame budget;
- cosmetic effects drawn on each machine and never networked;
- the ride client-local.

Before rungs 3 to 6 are fenced, the fidelity-expert names the reference technique, as CLAUDE.md
asks. The impact site and the pad are **data values**: places, not code. Moving the strike
elsewhere later means editing a row.

### 6.1 What exists

| Piece | Exists today (where) | Enough for the departure? |
|---|---|---|
| The whole planet, ground to orbit | the chunked planetary LOD (crates/humanity-terrain/src/planet_chunks.rs, src/engine/planet_build.rs; FEATURES, "Chunked Planetary LOD"); the f64 camera (src/renderer/camera.rs); the altitude bands from walking to orbit (src/engine/frame_lock.rs); real global elevation and albedo (data/planets/earth.ron) | yes, for the 100 km view across the lowland and the climb; the Clip Maker already films an unbroken drop from 300 km to the ground (scripts/clips.json, `orbit-drop-fuji`) |
| Ground detail at the site | Silverdale and Seattle Center are home places whose map packs ship with the app (data/maps/places.ron, data/maps/packs/; FEATURES, "Whole-Earth Maps, Rung 2") | yes for the strike site and Seattle; the pad's summit (Tolmie Peak) needs a place and a pack through the same pipeline (rung 11) |
| The atmosphere and sky | single scattering with Hillaire 2020 transmittance and multiple-scattering tables (assets/shaders/pbr/30-atmosphere.wgsl, src/renderer/atmo_luts.rs, src/renderer/sky_view.rs); sunsets; the limb from orbit | yes, for the dawn, the black sky and the limb |
| Clouds | volumetric ray-marched clouds (assets/shaders/pbr/40-clouds.wgsl, 45-cloud-temporal.wgsl, src/renderer/clouds.rs; FEATURES "Physical Cloud Slab" onward), at real altitudes, seen from orbit as decks | the deck yes; they do not read the scene's lights (no fireball light) and have no ring: both new |
| Stars | HYG, with optional larger catalogues (src/renderer/stars.rs) | yes, for the pre-dawn sky |
| HDR | an Rgba16Float scene target with one dither (FEATURES, "Scene Target and Present Pass") | partly: tone mapping is still per shader, exposure is fixed, and bloom is built but never called (FEATURES, "Bloom Post-Process"). "The one tonemap" ([hdr-scene-target.md](hdr-scene-target.md), increment 5), exposure and bloom ([renderer-roadmap.md](renderer-roadmap.md) section 6) come before the flash |
| Local lights | point, spot and capsule, up to 2048, tiled (src/renderer/light.rs, light_tiles.rs) | for the gantry and cabin |
| Particles | CPU billboards; a GPU pool for rain and snow only, without the floating-origin rebase (src/renderer/particles_gpu.rs) | the debris needs fire-props' F3 generalisation (an emitter table and the rebase) |
| Sitting | the sit interaction and true first person with a visible body (data/characters/interactions.ron) | yes for the seat; sitting in a moving craft is new |
| Capture | the Clip Maker: frame-exact capture to H.264 (src/engine/movie.rs, src/renderer/capture.rs, scripts/make-clips.js; FEATURES "Clip Maker (movie mode)"); camera paths in the home frame only | for the trailer, once paths work in the planet frame (6.5) |
| Dev control | `game_camera` with body, latitude, longitude and height; `game_showcase` with time and time_scale (src/engine/ipc.rs; [docs/ai/mcp.md](../ai/mcp.md)) | the departure adds its own verbs (6.4) |
| Audio | kira with data-driven sounds (crates/humanity-core/src/audio/, data/sounds.toml); live music with an intensity knob | yes; the roar, the stones, the boom and cabin sounds are new assets |
| Impact plans | the asteroid-impact ladder A1 to A6 of [fire-props-and-combustion.md](fire-props-and-combustion.md) section 4; `AsteroidImpact` in crates/humanity-systems/src/disasters.rs, not registered | the departure builds A1 to A5 as its own rungs, so nothing is built twice |
| The arrival | the setting's rungs 3 and 4 (the desk, the ride), not built | the departure ends in them |

### 6.2 What is new, with budgets

Budgets are for the operator's machine (RTX 4070, 2560x1440). The departure's frame is today's
outdoor frame (planet, atmosphere and clouds, measured as they are) plus these new pieces. At the
busiest moment (D4 on the gantry), the new pieces together stay within **3.5 ms GPU and 1.0 ms
main-thread CPU**, measured with `HUMANITY_FRAME_COSTS=1`. Network for all of them: none.

| New piece | The 2030 technique | GPU | CPU | Data (Notepad-editable, hot-reloaded) |
|---|---|---|---|---|
| The departure timeline | events at times, with rates and versions (full, short); drives the craft, the camera band, the effects, the lines and the sounds. One timeline system, shared with the arrival's ride (setting rung 4) | none | 0.1 ms | `data/intro/departure.ron` (proposed): beats, times, rates, line keys, the pad's place |
| The craft in flight, the seat in a moving craft | the craft as a moving frame in f64 planet coordinates along the ascent profile; the seat and camera inside it; the existing altitude bands | none | 0.1 ms | `data/intro/ascent.ron` (proposed): the anchors of 4.5 |
| The transport, cabin and booster | design files built with the construction tools (setting 5.2); PBR materials; a window material whose tint is a time-varying parameter | 0.8 ms (cabin in view) | 0.2 ms | the craft's design file; the class from `data/ship/arrivals.ron` (setting 6.1, proposed) |
| The pad, the gantry and the mountain | built with the construction tools on the planet; the summit's map pack through the existing pipeline | 0.8 ms (the gantry interior at D4) | 0.2 ms | the pad's place as a row in `data/maps/places.ron` |
| Impact physics as data (fire-props A1) | the paper's equations as a pure function in humanity-systems; the strike as a data row | none | once, under 1 ms | `data/world/impacts.ron` (proposed): the site's place and coordinates, diameter, density, speed, angle, target, time, weather |
| The flash and the second sun (A2) | a physically scaled emitter and one transient "second light" that the cloud march, terrain, snow and interiors all read, its curve taken from the program's 0.18 s peak and 38 s glow; exposure through the one tonemap and eye adaptation; the glass tint; reduced flash | 0.3 ms | none | brightness from the program |
| The fireball and the column (A4) | a Tier C baked volume: our own offline sparse-grid solver (published methods; NVIDIA Flow, BSD-3, as reference) writes a NanoVDB or six-way flipbook sequence, ray-marched with the cloud code and scaled to the program's radius | 1.0 ms (at its largest on screen) | none | the bake's inputs as a data row; the bake is an asset, not a cache (6.3) |
| The ring in the clouds | a radial band in the cloud density function: condensation and lift at the blast front's radius r(t), from the paper's eqs 62 and 63, faster near the source | 0.2 ms | none | the speeds as data |
| The debris curtain and the stones (A3) | GPU particles launched as an inverted cone, mostly at 45 degrees with a thin tail of steeper launches that land minutes later, speeds from the paper's ballistic equations, glowing streaks on re-entry; the stones at the pad as a local fall with hull hits | 0.4 ms | none | counts and sizes as data |
| The companions and the pieces that break off (4.9) | an emissive trail per body whose brightness and width follow the energy it gives the air at each height (the pancake's curve, the same model per piece); one brief transient light per burst through the flash's light system, one at a time; the sparks as GPU particles; the smoke trails as slowly spreading density ribbons that the cloud march reads, lit by the fireball and the Sun | 0.3 ms (D3, D4) | none beyond the timeline's 0.1 ms, which sets their few values each frame | rows in `data/world/impacts.ron` (proposed): each companion's size and time in the string, and the sizes the main body sheds |
| The crater and the round bay (A5's heightmap part) | a crater function in the planet's height sampler (4.2 km, about 450 m deep), flooded to sea level where it meets the inlet; the voxel rim stays voxel-terrain rung 6 | 0.05 ms | none | from the strike row |
| The fragment as a moving star | one point light on the fragment's path, its brightness from 4.6 | under 0.05 ms | none | from the strike row |
| The screens, subtitles, the warning | shared widgets and theme tokens; words by key | 0.1 ms | 0.1 ms | `data/i18n/en.json` |
| Sound | the rumble, the stones on the hull, the boom, the launch roar (low-frequency weighted), the booster thud, the cabin; music cues on the timeline | none | 0.3 ms | data/sounds.toml rows |

At D4 the new GPU pieces in view are:

| Piece | GPU |
|---|---|
| The gantry interior | 0.8 ms |
| The flash's light | 0.3 ms |
| The fireball | 1.0 ms |
| The ring | 0.2 ms |
| The fragment and the screens | 0.15 ms |
| The companions and the sparks | 0.3 ms |
| **Together** | **2.75 ms, inside the 3.5 ms** |

At D6 the cabin (0.8 ms) and the stones (0.4 ms) stand in for the gantry and the fireball.

**The simplified mode** (the dual-mode rule) is a "Strike detail" graphics setting with two
choices, Full or Simple. Simple draws the same baked sequence at half resolution with a quarter of
the particles. Its words say what changes and what it saves on this computer (CLAUDE.md: every
graphics setting says what it changes). A machine that cannot run the baked volume is told so in
words and offered Simple (the hardware notice rule).

### 6.3 Determinism, local only, no caches, the reuse switch

- **Deterministic.** The scene is a pure function of the timeline, the data rows and fixed seeds.
  Friends on one trip see the same ring and the same column, and a rig sees the same frame every
  run.
- **Local only.** Nothing about the departure crosses the network except the seat (section 7).
- **No caches.**
  - The baked fireball is an asset, made by an offline tool from a data row and shipped as data,
    like a texture.
  - A script regenerates it when its inputs change; it carries the version of its inputs and is
    never written at runtime.
  - Anything reused across frames (the ring's radius, the light's curve) is recomputed each frame
    and obeys the Dev page's "turn off all reuse" switch (`HUMANITY_NO_REUSE=1`).
  - If the bake reaches gigabytes, it ships as a release asset, not in git (CLAUDE.md).
- **Precision.** The craft, the strike site, the pad and the camera are f64 end to end (the
  planet-scale rule). The gantry and cabin are drawn in their own local frame.

### 6.4 The rungs

Each rung is playable or viewable, and each is a real piece of the final sequence. **The collision
effect comes first** (his answer to question 12, 2026-12-09: "our first focus in getting the
collision effect working as close to realistic as we can"): rungs 1 to 7 build the strike itself,
all of what he named ("the flame wall, debris flown up into the air and raining down, the pressure
wave, the sound"), and rung 8 is his look at it from the summit. Their gates judge it from a camera
placed at Tolmie Peak's summit (`game_camera` with latitude, longitude and height), so the pad and
the gantry are not needed yet.

0. **His answers** to section 8. Recorded 2026-12-09: the name, questions 1 and 2, and the order of
   work in question 12. The rest are working assumptions, his answer pending; each rung below that
   leans on one says so.
1. **Impact physics as data** (fire-props A1), the fragments included.
   - Build: the paper's equations as a pure, documented function, with the strike row and the rows
     of the companions and the pieces shed. It is written from the paper, with the program's live
     code used only as a test oracle, so no code is copied. If any code is ever ported, a dated
     licence finding comes first. Before the companions' booms rely on the airburst fit, the 2017
     paper itself is read (4.9; it refused automated reading on 2026-12-09).
   - Gate: lib tests reproduce the committed script's output
     ([impact-output.txt](intro-departure/impact-output.txt), sections 1 to 11) within 1 per cent,
     the Chelyabinsk check of section 11 included, and five other cases against the live calculator
     within A1's 20 per cent, allowing for the differences the script lists. The inlet's depth at
     the strike point is read from NOAA's 2021 survey grids (4.7). The function takes any diameter,
     so the dream fallback of rung 8 needs nothing new here.
2. **The flash, the second sun and its light** (A2, extended).
   - Needs: the one tonemap and exposure (hdr-scene-target increment 5; renderer-roadmap 6) and
     bloom (fire-props F5).
   - Build: the cloud march, terrain and snow read the transient light; the entry streak's own
     light (4.9); the glass tint; reduced flash; the warning screen; the flash counter as permanent
     dev tooling.
   - Gate: the counter, run on a captured clip of the whole sequence, time-lapses included, finds no
     more than three general or red flashes in any second, and the reduced-flash clip stays below
     the general flash threshold everywhere; the vantage at I+0.2 s from the summit shows the fog
     and the snow lit from the northwest.
3. **The fireball and the column: the wall of fire** (A4).
   - Build: the offline solver and its bake, ray-marched with the cloud code.
   - Gate: no loop seam or pop; the radius matches the program's 2.95 km at the peak; frame cost
     within 1.0 ms at its largest.
4. **The pressure wave, the debris thrown up and raining down, and the stones** (A3).
   - Build: the ring in the clouds as a density band; the debris curtain and the stones as GPU
     particles with the floating-origin rebase.
   - Gate: the ring's radius at +60 s and +180 s matches eqs 62 and 63 within 10 per cent (35.5 and
     78.4 km); the curtain reads as an inverted cone, not a sphere (A3's own gate); the bulk of the
     stones lands at the pad at I+143 s and the steep tail by I+340 s.
5. **The companions and the pieces that break off** (4.9).
   - Build: the trails, the bursts' lights, the sparks and the smoke trails, from the rows of rung 1.
   - Gate: each burst at its height and time from the script within 1 per cent; seen from the summit,
     each at its elevation and bearing within 0.5 degrees; the flash counter passes D3 to D5; frame
     cost within 0.3 ms.
6. **The crater and the round bay** (A5's heightmap part).
   - Gate: a vantage from near space after the strike shows the crater at the program's size,
     flooded where it meets the inlet.
7. **The strike's sound.**
   - Build: the rumble through the rock, the stones on a roof, the boom, the companions' rumbles,
     the silence between the flash and the shaking; data rows in data/sounds.toml.
   - Gate: each sound arrives at the summit at its time in 3.2; captions match every cue.
8. **His look at the strike from the summit** (question 12).
   - Build: a capture from the summit camera of the whole collision, I-110 s to I+6 minutes, in
     real time, with sound, through the Clip Maker (6.5).
   - Gate: his answer. If 250 m looks real enough from the summit, the design goes on as written.
     If it does not, question 12's other road: the scene becomes a dream, the strike row takes any
     size he wants to see, and rungs 1 to 7 run the same physics at that size (the global limits of
     4.2 stop binding a dream). Either way the rungs below are the same.
9. **The words.**
   - Build: the Library changes of 2.6 (after his yes), the Captain's address, the callouts, the
     screens' lines, the warning, glossary terms. If rung 8 made it a dream, the dream's words
     replace the strike's on the story pages.
   - Gate: `node scripts/check-doc-links.js` at 0; the Library freshness check; the i18n, hints and
     glossary tests; the terminology lint.
10. **The timeline and the seat in a moving craft.**
    - Build: the timeline system (shared with setting rung 4); the transport's design file, its
      cabin and booster; the ascent from data; the altitude bands through the climb; the
      time-lapses and the doze; showcase verbs `{"depart":"skip"}` and `{"depart":{"i":0.2}}`
      (proposed).
    - Gate: `just verify-runtime` boots and enters the world THROUGH the departure; vantages at
      I+0.2 s from the gantry, at T+300 s in near space and at T+520 s in orbit; frame costs
      against 6.2; the skip path.
11. **The pad, the gantry and the view from the mountain.**
    - Build: the summit's place and map pack; the pad, gantry and booster in the construction tools;
      the fragment's star; the elevation checks of 4.4 in the engine's own terrain (that the ground
      near the summit stays below the line of sight, that the line clears all but the dome's lowest
      50 m, and that Paradise's view is blocked).
    - Gate: a vantage along the gantry looking northwest; walking it to the seat in a rig; frame
      cost at D1 and D4.
12. **The gate and the hand-off to the arrival.**
    - Build: the Earth gate's design file; passing through it into the arrival's beat 1 (setting
      rung 4).
    - Gate: one run from the first black frame to stepping off in Hangar Bay 1.
13. **The rest of the sound, and voice.**
    - Build: the launch roar, the booster thud and the cabin; music cues; voice only if installed.
    - Gate: the sounds arrive at the times in 3.1; captions match every cue.
14. **The trailer** (6.5).
    - Gate: the flash counter passes it; his yes before it is published.
15. **The short version, replay and polish.**
    - Build: the short version's cuts and rates; "Watch the departure" in the Library shelf and
      Characters; the pause-menu skip.
    - Gate: both versions end on the trip's docking time (section 7).

Rungs 1, 2, 3, 4 and 6 are fire-props A1, A2, A4, A3 and A5 built for this scene, so the disaster
system later reuses them unchanged.

### 6.5 The trailer for the website

**Recommended: capture it from the same in-engine sequence, never a separate pre-rendered film.** A
single source of truth means the trailer shows the real game, costs no second production, and stays
correct as the scene improves.

- **The Clip Maker** already captures frame-exact video. It needs camera paths in the planet frame
  (it has them only in the home frame) and the departure timeline as a camera source. Extra angles
  are other cameras on the same timeline, labelled as in-engine footage: the mountain from the air,
  the stack lifting off with the column behind it.
- **The website cut** is the reduced-flash version, with captions as a WebVTT track, burned in for
  social media.
- **The flash check:** every published cut goes through the flash counter, or the free PEAT tool
  that W3C links, before posting. WCAG 2.3.1 applies to the website as much as to the game.
- **Publishing** is his decision.

---

## 7. Multiplayer

The setting's section 6 holds, with one addition: the departure keys to the same docking time.

- **A trip is a departure now.** The server still computes trips from a line in data (setting 6.1).
  It still holds only "aboard trip T, seat S": a few hundred bytes per person, nothing per frame.
- **Players up on the mountain together.** Friends who join as a party share the gantry and sit
  together. On every machine, every passenger of the trip stands at the gantry windows from the
  start, then sits in their seat, each with their own look and idle movement drawn locally
  (setting 6.1: nothing streams during the ride).
- **One docking time, two versions.** Everyone on a trip shares its docking time. A machine playing
  the full version starts about 9 minutes before docking, and one playing the short version about 3
  minutes before. Both end at the same moment, so friends step off together. Someone on the short
  version is shown at their window or seat on the others' screens.
- **Everyone sees the same strike.** It is deterministic (6.3), so "look at the ring!" on voice
  chat means the same ring on every screen.
- **Seats** come from data: 72 for an M ferry (question 9), or fewer on a small server. A solo game
  fills the gantry and the seats with fellow volunteers, the cosmetic crowd tier.
- **A first-timer is seated on a trip whose strike is still ahead,** by at least about two minutes,
  so they see it from the windows. A returning person can take any trip.
- **The MMO.** More arrivals an hour means more trips, never a longer departure; the server's work
  per arrival is unchanged from setting 6.2.

---

## 8. Questions only the operator can answer

His answers of 2026-12-09 are recorded below, word for word as in 1.1: the place name, and
questions 1, 2 and 12. Every other question keeps its recommendation as a working assumption,
marked "his answer pending": nothing in it is decided.

- **Naming Silverdale publicly: decided 2026-12-09.** His words: "Yes, name Silverdale publicly.
  We'll be going through a lot of iterations until the visual effect looks real in-game." The
  place stays a data value (6.2), so the many iterations he expects can move it without code.

1. **The story reading, nobody hurt included: decided 2026-12-09** (1.1). A regional strike Earth
   survives, on Silverdale, seen from Mount Rainier; large enough for a large-scale evacuation; not
   world-ending; no years of global harm. The recommendation to add "nobody hurt" explicitly (the
   region moved out days ahead, as tracking already allows: 2008 TC3 was predicted 20 hours ahead)
   has his answer: "Agreed."
2. **The vantage and the takeoff: decided 2026-12-09.** Watch from the gantry on the mountain,
   board before the stones arrive (I+143 s), wait out the boom (I+237 s) under the pad's roof, and
   lift off at I+360 s, when stones thrown as steeply as 80 degrees have landed and the last stray
   ones ping off the armoured hull. His answer: "Yes, sounds good. If the explosion is big enough we
   can justify lifting off quickly. I don't know how long it'd take the impact to reach the summit.
   I'm thinking one big asteroid and then various smaller ones with some breaking off on the
   descent." What follows from it:
   - **The arrival times** at the summit, and what "lifting off quickly" can mean against them, are
     answered in 2.2 (and in short in section 0): quickly and safely means right after the boom,
     from about I+250 s, never before the boom has passed. Liftoff stays at I+360 s, a data value.
   - **One big body, smaller ones and pieces breaking off** are designed in 4.9: five companions
     that burst in the air, and pieces the main body sheds after it breaks up at 54.5 km. None
     reaches the ground whole, so the strike keeps its one crater.
   - The climb version (liftoff 70 s before the strike) stays a data variant.
3. **The size and the speed.** **Recommend 250 m at 17.5 km/s** (898 Mt at entry), the largest
   round size whose peak global cooling stays within Pinatubo's 0.5 °C by the 2025 study's own
   dust rule (4.1, 4.2). The speed is 17.5 km/s rather than the program's typical 17 because below
   15 km/s at the ground there is no fireball at all. The other choices:
   - **200 m** (0.31 °C) for room to spare against the soot and the stretched fit;
   - **300 m** (0.69 °C) and **350 m** (0.93 °C) go past Pinatubo, and at 350 m the heat on the
     mountain comes within 1 per cent of the burn line outdoors.

   **His answer pending:** this is the working assumption, not a decision. His answer to question
   12 already names 250 m as the size at which the collision is first judged.
4. **The pad's place.** The summit of Tolmie Peak, on Rainier's northwest flank above Mowich Lake,
   1.81 km up and 98 km from the strike (not the ridge just below it, whose view the peak blocks).
   It is a data value, so another high place facing the Sound works the same way once its line of
   sight is checked (the south side's view is blocked, 4.4). **Recommend the northwest
   flank.**
   **His answer pending:** this is the working assumption, not a decision.
5. **The season, the hour and the weather.** Winter, the hour before sunrise, on a clear, humid
   morning after rain, with fog in the lowland's valleys and over the water. Wet forests keep the
   fires, and so the soot, at the low end (4.2); the clear air shows the whole dome (all but its
   lowest 50 m) and the ring of condensation; and the dawn is ahead of the climb east. A low cloud
   deck is the alternative weather row: more dramatic glow, but it hides the dome's lower part
   (4.6). **Recommend a clear winter pre-dawn.**
   **His answer pending:** this is the working assumption, not a decision.
6. **Where the Kintsugi is when you board.** Between the stars, reached through the Earth gate, so
   section 5 follows unchanged. "At Earth" stays a world row that swaps the gate for a transfer
   (2.4). This also answers the setting's question 3 (the link reaches Earth, through the gate) and
   question 12 (the gateway is where the gate comes out). **Recommend yes.**
   **His answer pending:** this is the working assumption, not a decision.
7. **Does every new character see the strike?** Yes: it is everyone's opening, and shared records
   never date it. The alternative, a world's first week only, needs two openings (2.5).
   **Recommend everyone.** **His answer pending:** this is the working assumption, not a decision.
8. **The fleet takes evacuees.** The transports fly that day because the fleet offered a place to
   anyone in the evacuation, and the player chose it (2.2). **Recommend yes**; it ties his
   evacuation to Project Universe's volunteers.
   **His answer pending:** this is the working assumption, not a decision.
9. **The transport.** One craft the whole way: an M-class ferry (72 seats, the class decided
   2026-11-13), built to fly from the ground on a reusable booster that flies itself home. It is
   about the Shuttle orbiter's size or smaller and docks in an M bay at the Kintsugi. The 19-seat S
   shuttle stays for other routes. Two craft (a launcher to a gate station, then a change of ships)
   would cost a second cabin and break the "same seat the whole way" feeling. **Recommend one
   M-class craft.** The M bay was sized for an ATR 72-class craft, so its clearance gets rechecked
   against the transport's design.
   **His answer pending:** this is the working assumption, not a decision.
10. **Length and skipping.** About 9 minutes to the hangar the first time, about 3 minutes after.
    Hold-to-skip after the first time (setting 5.7), plus "Skip to the arrival" in the pause menu
    even on the first play, which accessibility asks for. **Recommend both.**
    **His answer pending:** this is the working assumption, not a decision.
11. **The Captain's one address moves to the gantry before the strike,** and the pilot gives short
    callouts, including the Kintsugi's name at the gateway (3.4). **Recommend yes.**
    **His answer pending:** this is the working assumption, not a decision.
12. **A dream or not: not decided** (the setting's open question 13, "The Dream"). His answer of
    2026-12-09: "Before we decide on whether it is a dream or not our first focus in getting the
    collision effect working as close to realistic as we can. If 250m doesn't look great from the
    summit then we can say it's a dream and do any size asteroid to see how big of an explosion we
    could make and simulate the actual physics of it with the flame wall, debris flown up into the
    air and raining down, the pressure wave, the sound." So:
    - **First, the collision effect,** as real as it can be, from the summit, at 250 m. The rungs put
      it first (6.4, rungs 1 to 7) and end it with his look at it (rung 8).
    - **If 250 m looks great,** the strike stays real, as this design describes it.
    - **If it does not,** the scene becomes a dream, free to use any size, still running the real
      physics: the wall of fire (the fireball and column), the debris thrown up and raining down,
      the pressure wave and the sound. The script and rung 1's function take any diameter, and the
      global test of 4.2 no longer limits a dream.
    - The earlier recommendation, to retire "The Dream" with a co-passenger's line about an old
      dream as a nod, waits on that look.
13. **One word for the gates.** The setting says "gateway" at the mothership, and his 2026-11-12
    words say "gate". **Recommend "gate" for both** (the Earth gate, the Kintsugi's gate): one
    concept, one word. **His answer pending:** this is the working assumption, not a decision.
14. **The trailer.** Captured from the in-engine sequence, the reduced-flash cut on the website,
    flash-checked before posting (6.5). **Recommend yes.**
    **His answer pending:** this is the working assumption, not a decision.

---

## Appendix A. The working

**The script.** [intro-departure/impact.js](intro-departure/impact.js) computes every strike figure
in this design. Run it from the repo root with `node docs/design/intro-departure/impact.js`; its
output is saved as [intro-departure/impact-output.txt](intro-departure/impact-output.txt). It has
no dependencies and runs in a few seconds. It is written from the paper and the 2013 errata, not
copied from the program's code.

**The cross-check.** On 2026-12-09 the script was checked against an independent script that the
reviewing agent wrote from the same paper and errata, with its own brute-force integration of the
entry. At 200 m and 250 m and 17.5 km/s the two agree to the printed precision on every figure
compared:
- the speed at the ground (15.24 and 16.17 km/s), the energies and the crater;
- the fireball's radius and glow, and the heat at the pad;
- the magnitude and the shaking;
- the debris's arrival, thickness and stone size;
- the blast's pressure, wind and eq 62-63 arrival (251 and 239 s at the pad's earlier point; 46.9
  and 40.2 s at Seattle);
- the window and wood-frame radii.

That check was made with the pad at its earlier point, 0.56 km south-southeast of Tolmie Peak's
summit and 98.6 km from the strike. The reviewer's re-check then found that point's view blocked by
the peak (4.4), and the pad moved to the summit, 0.5 km nearer the strike. The figures below are
the script's at the summit; the pad's figures moved by about 1 per cent (the boom now 237 s).

Inside the script, the closed form of errata eq 20 matches a brute-force integral to better than
one part in a billion.

**Where the live program differs** (the script follows the paper and prints both):
1. **The fireball gate.** Both agree: no fireball unless the speed at the ground is at least
   15 km/s. It is listed because the first draft of this design missed it, and drew a fireball for
   a 200 m body arriving at 14.8 km/s.
2. **Shaking within 60 km.** The paper's eq 41a is Meff = M - 0.0238 r. The live code computes
   M - 0.00238 r + 0.0658, a dropped zero, which overstates the shaking out to 60 km.
3. **The blast's arrival.** The paper's eqs 62 and 63 integrate the shock's speed, which is far
   above the speed of sound where the pressure is high. The program uses its eq 64, distance over
   330 m/s: 297 s at the pad instead of 237 s (60 s late), and 83 s at Seattle instead of 40 s
   (43 s late).
4. **The rim wave.** The 2013 errata put the largest wave at R_rw = 3 D_tc / 4. The live code puts
   it at D_tc, which makes every wave 4/3 too high.
5. **Windows and houses.** The paper's Table 4 says windows shatter at 6.9 kPa and wood-frame
   buildings almost completely collapse at 26.8 kPa. The live program labels 1 kPa "Glass window
   damage", 5 kPa "Glass windows shatter" and 20 kPa wood-frame collapse (its impact.js, read
   2026-12-09). The design gives both, and sizes the evacuation by the live labels.
6. **"dB".** The program's 20 log10(p) is referenced to 1 Pa. Everyday decibels (sound pressure
   level) are referenced to 20 micropascals, about 94 dB higher. The design never shows the
   program's figure.
7. **Two entry constants.** Eq 8's 3/4 and eq 12's 4.07 are written as the paper prints them; the
   code's are twice as large. For these bodies the speed at the ground moves by less than one part
   in ten thousand (15.2357 against 15.2352 km/s at 200 m).

**Constants and conventions** (the paper's):
- 1 Mt = 4.186e15 J.
- The atmosphere: scale height 8 km, surface density 1 kg/m3, drag coefficient 2, pancake factor 7.
- g = 9.8 m/s2; Earth radius 6,371 km (6,370 km in the thermal functions, as the program).
- Sound speed 330 m/s; ambient pressure 1e5 Pa; luminous efficiency 3e-3; fireball T* = 3,000 K.

**Inputs:** L = 250 m (the output covers 150 to 350 m), rho_i = 3,000 kg/m3, v0 = 17.5 km/s,
theta = 45 degrees, target 2,500 kg/m3.

**The chain at 250 m** (the paper's equation numbers):
- **Mass and energy:** m = (pi/6) L^3 rho_i = 2.454e10 kg; entry energy E0 = (1/2) m v0^2 =
  3.758e18 J = 898 Mt.
- **Entry:** strength log10 Y_i = 2.107 + 0.0624 sqrt(rho_i) (eq 9), 3.35e5 Pa. The intact factor
  (eq 12) is 1.3e-4, far below 1, so the body breaks up at z* (eq 11), 54.5 km. The pancake (eqs 15
  to 18) reaches the ground before spreading 7-fold, as a swarm 618 m wide. The drag integral
  (errata eq 20) in eq 17 gives v_i = 16.17 km/s. Surface energy E = 3.209e18 J = 767 Mt, 85 per
  cent of the entry energy.
- **Crater:** transient (eq 21) D_tc = 1.161 (rho_i / rho_t)^(1/3) L^0.78 v_i^0.44 g^-0.22
  sin^(1/3) theta = 3,509 m. Since 1.25 D_tc > 3.2 km the crater is complex (eq 27): D_fr = 1.17
  D_tc^1.13 / 3200^0.13 = 4,155 m; depth (errata eq 9) 0.294 D_fr^0.301 (in km) = 451 m.
- **Recurrence:** the program's fit (after Bland and Artemieva 2006), 10^0.922 m^0.373 = 63,000
  years; the paper's eq 3, 109 E_Mt^0.78, gives 22,000 years.
- **Fireball** (only because v_i is at least 15 km/s): radius (eq 32) R_f = 0.002 E^(1/3) =
  2,950 m; peak (eq 33) T_t = R_f / v_i = 0.18 s; glow (eq 35) tau = eta E / (2 pi R_f^2 sigma
  T*^4) = 38.3 s.
- **Exposure:**
  - (eq 34) Phi = eta E / (2 pi r^2), times the visible fraction f (eq 36).
  - At the pad, slant 98.1 km, with the lowest 50 m hidden, f = 0.978: 156 kJ/m2; over 38.3 s,
    4.06 kW/m2.
  - Thresholds (eq 39, Table 1) scale as E_Mt^(1/6) = 3.02: first-degree burns 0.13 MJ/m2 x 3.02
    = 393 kJ/m2.
  - Radii where the ground exposure meets each threshold: clothing 22 km, third-degree 34,
    first-degree 59, grass 36, deciduous trees 44.
- **Seismic:** magnitude (eq 40) M = 0.67 log10 E - 5.87 = 6.53. Within 60 km, eq 41a, Meff = M -
  0.0238 r; from 60 to 700 km, eq 41b, Meff = M - 0.0048 r - 1.1644: at the pad 4.89, intensity IV
  to V (Table 2). Arrival (eq 42) r / 5 km/s = 20 s.
- **Ejecta** (above the 200 Mt line, so it flies beyond the fireball): arrival at the pad at 45
  degrees (eqs 49 to 52) 143 s; thickness (eq 47) D_tc^4 / (112 r^3) = 1.43 mm; mean fragment (eq
  53) 2400 (D_fr / 2)^-1.62 (D_fr / 2r)^2.65 = 26.9 mm.
- **Air blast** (eq 54, ground burst, p_x = 75 kPa, r_x = 290 m, distances scaled by E_kt^(1/3)
  with E = 7.67e5 kt): at the pad 7.85 kPa; wind (eq 59) 17.9 m/s; arrival 237 s, integrating
  dr / U from the strike with U = c0 (1 + 6p / 7P0)^(1/2) (eqs 62 and 63).
- **Water** (errata section 2.3): water cavity D_w = 1.88 (m / rho_w)^(1/3) (1.61 g L / v_i^2)^-0.22
  sin^(1/3) theta = 5,598 m; the largest rim wave is min(D_w / 14.1, depth), at R_rw = 3 D_w / 4 =
  4.2 km; beyond it A(r) = A_max R_rw / r; arrival between errata eqs 21 and 22.
- **Global dust** (Dai and Timmermann 2025's rule): 1000 Tg x (L / 1 km)^3 = 15.6 Tg. Peak
  cooling 0.0773 x Tg^0.663 = 0.48 °C, a least-squares fit in logarithms to their four cases (the
  fit gives 1.6, 2.6, 3.4 and 4.1 °C against their 1.6, 2.7, 3.4 and 4.0: within about 0.1 °C,
  residuals +0.04, -0.11, -0.01 and +0.10). Pinatubo's 0.5 °C falls
  at 16.7 Tg, a 256 m body.

**The places** (computed with haversine from rounded coordinates; the strike at 47.6447 N,
122.6947 W):

| Place | Distance |
|---|---|
| Bremerton | 9.8 km |
| Poulsbo | 10.8 km |
| Port Orchard | 12.4 km |
| Bainbridge Island (Winslow) | 13.2 km |
| Seattle downtown | 27.5 km |
| Gig Harbor | 36.1 km |
| Tacoma | 47.5 km |
| Everett | 52.3 km |
| Port Townsend | 52.7 km |
| Olympia | 69.2 km |
| Port Angeles | 76.0 km |
| Mount Vernon | 90.2 km |
| The pad (Tolmie Peak's summit, 46.9582 N, 121.8773 W, 1.81 km) | 98.1 km |
| Victoria, British Columbia | 100.4 km |
| Mowich Lake | 101.0 km |
| Centralia | 105.1 km |
| Aberdeen | 112.6 km |
| Rainier's summit | 112.8 km |
| Paradise | 119.9 km |
| Bellingham | 124.2 km |
| Vancouver, British Columbia | 184.8 km |
| Portland, Oregon | 236.8 km |

The bearing from the pad to the strike is 321 degrees, and from the other Rainier sites 322 to 323.

**The other sizes:** the table of 4.1, and every figure for 150, 200, 300 and 350 m in the output
file.

**Geometry and motion** (computed):
- **Angle below level** of the ground at the site, from height h at distance d: atan((h + d^2 /
  2R) / d). (The first draft subtracted the curve's drop instead of adding it, and so understated
  every angle.) From the pad 1.50 degrees, 1.44 with refraction (coefficient 0.13, R taken as R /
  0.87); Mowich Lake 1.31; Rainier's summit 2.74; the climbing craft (15.6 km up, 108 km away) 8.69. The
  sea horizon from 1.81 km is 152 km away and 1.37 degrees down.
- **The hidden base:** the ray from the pad over the ridge top east of Dyes Inlet (115 m, 92.1 km
  from the pad) reaches 50 m above sea level at the site, 44 m with refraction.
- **The fireball** from the pad: 2 atan(2.95 / 98.1) = 3.44 degrees wide (the Sun is 0.53); its
  top atan((2.95 - 1.81 - 0.76) / 98.1) = 0.22 degrees above level (0.28 with refraction).
- **The skyline behind it:** the Olympic Mountains' eastern front, SRTM 1,231 m at 47.9115 N,
  123.0000 W (136 km, bearing 321.9) and 1,279 m at 47.8883 N, 123.0417 W (136 km, bearing 320.2):
  0.85 and 0.83 degrees below level, so the dome's top stands 1.06 degrees above the higher of
  them. The Brothers (bearing 309.6, 0.42 degrees below level) and Mount Constance (bearing 314.4,
  0.34 degrees below) are 11.8 and 7.0 degrees left of the strike's 321.4, outside the dome's
  bearings of 319.7 to 323.1.
- **A stone's terminal speed:** sqrt((8/3) r rho_s g / (rho_air C_d)), with rho_s = 2,500 kg/m3,
  rho_air = 1.0 kg/m3 near 1.8 km and C_d = 0.5. That gives 26 m/s for 1 cm, 36 m/s for 2 cm,
  42 m/s for 2.7 cm and 44 m/s for 3 cm.
- **Ballistic arrival times** (eqs 49 to 52, 45 degrees): to 100 km, 144 s; 300 km, 254 s; 500 km,
  334 s; 700 km, 403 s. **Steeper launches** (flat ground, no air, t = sqrt(2 r tan a / g), not in
  the paper): at the pad 186 s at 60 degrees, 235 s at 70, 273 s at 75, 337 s at 80 and 478 s at
  85; 500 km out, 420 s at 60 degrees. The roof opens at +250 s, so the pad is open to the 75- and
  80-degree stones for about 90 s, and the armoured hull takes them.
- **The blast front** (eqs 62 and 63), at 250 m: 12.8 km out at +10 s, 23.2 km at +30 s, 35.5 km
  at +60 s, 57.5 km at +2 min, 78.4 km at +3 min, 99.0 km at +4 min.
- **Loudness:** 20 log10(7,850 / 0.00002) = 172 dB sound pressure level; the program's
  20 log10(7,850) = 78.
- **Dust drift:** 98 km at 20, 30 and 50 m/s takes 82, 55 and 33 minutes.
- **The fragment:** H = 5 log10(1329 / (0.25 sqrt(0.15))) = 20.69; V = H + 5 log10(r_sun Delta),
  with r_sun = 1 AU and Delta = 17.5 km/s x t, plus the H-G phase term (G = 0.15): 2.1 magnitudes
  at a 60-degree phase angle. Earth's pull brings it nearer than 17.5 km/s x t, so it is 0.15 magnitudes
  brighter at ten minutes and 0.37 at an hour (the fragments, below).
- **Entry:** from 100 km at 45 degrees is a 141 km path; at 17.5 km/s, 8.1 s.
- **The horizon** from height h is sqrt(2 R h + h^2) away: from 1.8 km, 151 km; from 117 km,
  1,227 km.
- **Sunrise at height:** a viewer at height h sees a Sun that is arccos(R / (R + h)) below the
  ground's horizon: 8 degrees at 62.6 km.
- **Time to orbit** at a passenger limit: 9.4 km/s (orbital speed plus losses, assumption) / (3 x
  9.81 m/s2) = 320 s; at 2.5 g, 383 s.
- **Orbits:** at 400 km the period is 92.4 minutes; a Hohmann transfer from 400 km to geostationary
  height takes 5.29 hours.

**The fragments** (the script's section 11; 4.9):
- **Ram pressure:** rho(z) v^2, with the paper's air rho(z) = 1 kg/m3 x exp(-z / 8 km): at
  17.5 km/s, 0.0011 MPa at 100 km, 0.0096 at 83, 0.17 at 60, 0.36 at 54, 0.86 at 47, 2.3 at 39,
  7.2 at 30 and 25 MPa at 20 km. The paper's air is one exponential. The standard atmosphere is about half as dense at 50
  to 80 km (assumption, from the US Standard Atmosphere's tables, not read for this design), which
  would move these heights down by about 5 km (8 km x ln 2).
- **Breakup and burst:** the paper's eqs 9, 11, 16 and 18 for each piece, at 3,000 kg/m3, 17.5
  km/s and 45 degrees: every size breaks at 54.5 km, and pieces of 2, 5, 10, 20 and 30 m burst at
  45.8, 38.1, 30.2, 20.9 and 15.1 km. A piece reaches the ground as a swarm from 82 m up
  (bisection on eq 18). Chelyabinsk through the same equations (19.8 m, 3,300 kg/m3, 19.16 km/s,
  18.3 degrees): breakup 52.9 km, burst 30.8 km.
- **Where a piece leaves the shock:** smaller than 0.16 of its parent (Laurence and others 2007, as
  quoted by Foschini and others 2018): 40 m for the 250 m body.
- **Sideways speed** (Passey and Melosh 1980, eq 24 as Foschini and others print it): V_disp = V
  sqrt((3/2) C (r_parent / r_piece) (rho_air / rho_piece)), with C from 0.02 to 1.52 and rho_air at
  the breakup height: 21 to 179 m/s for a 2 m piece, 5 to 46 m/s for 30 m. Times the time from the
  breakup to its burst, 14 to 157 m off the main path.
- **A piece's burst time:** the main body's breakup time (54.5 km of height at 45 degrees, 77.1 km
  of path at 16.17 km/s, I-4.8 s) plus its own path from 54.5 km to its burst height at 17.5 km/s.
- **Energy given to the air:** (1/2) m (v0^2 - v^2), with v from eq 17 integrated by brute force
  from the breakup down to the height in question: for the 250 m body 1.0 Mt above 30 km, 19 Mt
  above 10 km, 131 Mt in all. Its light at the pad: that energy times the luminous share (3 x 10^-3
  or 90/590), spread over a sphere of the slant range to the 15 km point (114 km).
- **Where a companion lands:** Earth's surface moves east at Omega R cos(latitude) = 7.292 x 10^-5
  x 6,371 km x cos 47.64 degrees = 313 m/s, so a piece on the main path arriving dt later lands
  0.313 km x dt west. Its burst stands z / tan 45 degrees uprange, to the northwest, along the
  bearing the path comes from (315 degrees).
- **Seen from the pad:** each point's angle above level is atan((z - h_pad - d^2 / 2R) / d), the
  same rule as 4.4, with d the ground distance from the pad.
- **Peak brightness:** m = -27.3 - 2.5 log10(E / 590 kt) + 5 log10(slant / 100 km), against the
  Sun's -26.74; light at the pad (90 / 590) E / (4 pi slant^2).
- **Ground pressure under and away from a burst:** the program's live airburst fit, with distances
  and heights scaled by E_kt^(1/3): p = 3.14 x 10^11 (d^2 + z^2)^-1.3 + 1.8 x 10^7 (d^2 +
  z^2)^-0.565 (in Pa and m), with no Mach region above a scaled height of 550 m, which holds for
  every burst here. The 2005 eqs 55 to 58 are printed beside it.
- **A companion's boom:** its burst time plus the slant range over 330 m/s (eq 64; the shock is
  near the speed of sound this far out).
- **A stone's fall:** terminal speed sqrt((8/3) r rho_s g / (rho_air(z) C_d)), C_d = 0.5, rho_s =
  3,000 kg/m3, integrated down through the paper's air: 10 cm from 30 km in 2.5 minutes, 1 cm in
  8.1, 30 cm from 20 km in 1.2.
- **The star's approach:** the path is traced backward from 100 km with Earth's gravity (mu =
  3.986 x 10^14 m3/s2) and turning, by fourth-order Runge-Kutta in steps of 0.5 s, and seen from the
  pad as it turns: 25.5 degrees up at I-8.1 s, 36.8 at I-30 s, 40.9 at two minutes, 41.2 at ten
  and 45.9 at an hour, at 221 km, 595 km, 2,130 km, 9,800 km and 53,100 km. Section 9 takes the
  distance as 17.5 km/s x t (10,500 and 63,000 km at ten minutes and an hour), so the star is
  0.15 and 0.37 magnitudes brighter there than section 9 prints.
- **A string 1,400 km long:** the companions reach the ground from I-21.5 s to I+58 s, 79.5 s
  apart, which is 1,391 km of path at 17.5 km/s; at DART's 0.30 m/s that opens in 4.6 x 10^6 s, 54
  days.

## Appendix B. Sources (each with its own date)

Most sources were read in full on 2026-12-08 or 2026-12-09. Those marked "through search summaries"
were not read in full; a build that quotes a number from one checks the source itself, as the
setting document's Appendix B also says of its sources.

**The impact effects:**
- Collins, G. S., Melosh, H. J., Marcus, R. A., "Earth Impact Effects Program: A Web-based computer
  program for calculating the regional environmental consequences of a meteoroid impact on Earth",
  *Meteoritics & Planetary Science* 40(6):817-840, 2005 (received 29 July 2004, accepted 14 April
  2005). Read 2026-12-08 from the program's site (impact.ese.ic.ac.uk, static/effects.pdf),
  including its sections on water impacts, tsunamis and global effects.
- Collins, G. and Melosh, J., "Errata and Improvements in Earth Impact Effects Program", 13 May
  2013, bound after the paper in the same PDF on the program's site: the corrected equations 4 and
  20, the new complex-crater depth, and the rim-wave and collapse-wave rules with their arrival
  times (its section 2.3). Read 2026-12-09.
- The program's live code: github.com/ImperialCollegeLondon/impact, impact.py, main.py and the
  label list in impact.js, Apache-2.0, last commit 2026-10-30; read 2026-12-08 and again 2026-12-09
  (the fireball gate, the shaking rule, the wave rule and the damage labels), and on 2026-12-09
  its air_blast function, whose airburst fit 4.9 uses (the 2005 eqs 55 and 56 stand commented out
  beside it).
- Collins, G. S., Lynch, E., McAdam, R., Davison, T. M., "A numerical assessment of simple airblast
  models of impact airbursts", *Meteoritics & Planetary Science* 52(8):1542-1560, published 17
  April 2017 (Imperial College's Spiral record), doi:10.1111/maps.12873; linked from the program as
  its airblast revision. Its record and abstract read 2026-12-09; the full text refused automated
  reading that day (403 at the publisher, 429 at Spiral), so its equations are not quoted here and
  rung 1 reads them before the engine relies on the fit.
- Bland, P. A. and Artemieva, N. A., "The rate of small impacts on Earth", *Meteoritics & Planetary
  Science* 41:607-621, 2006, as the source of the program's recurrence fit (named in impact.py; not
  read directly).

**Global effects:**
- Toon, O. B., Zahnle, K., Morrison, D., Turco, R. P., Covey, C., "Environmental perturbations
  caused by the impacts of asteroids and comets", *Reviews of Geophysics* 35, 1997,
  doi:10.1029/96RG03038. Abstract read 2026-12-09 (EarthRef).
- Dai, L. and Timmermann, A., "Climatic and ecological responses to Bennu-type asteroid
  collisions", *Science Advances* 11(6), eadq5399, 5 February 2025. Read 2026-12-09 on PMC
  (PMC11797562), including its dust rule (the 1000 Tg upper limit for a 1 km body on land, scaled
  by the cube of the diameter) and its four cooling values.
- Toon, O. B., Bardeen, C., Garcia, R., "Designing global climate and atmospheric chemistry
  simulations for 1 and 10 km diameter asteroid impacts using the properties of ejecta from the
  K-Pg impact", *Atmospheric Chemistry and Physics* 16:13185-13212, 2016: the source Dai and
  Timmermann give for the 1 km dust amount. Not read directly.
- Robock, A. and others, "Climatic consequences of regional nuclear conflicts", *Atmospheric
  Chemistry and Physics* 7:2003-2012, published 19 April 2007. Read 2026-12-09.
- Xia, L. and others, "Global food insecurity and famine from reduced crop, marine fishery and
  livestock production due to climate disruption from nuclear war soot injection", *Nature Food*,
  2022. Read 2026-12-09 through search summaries.
- USGS Fact Sheet 113-97, "The Cataclysmic 1991 Eruption of Mount Pinatubo, Philippines", 1997.
  Read 2026-12-09 through search summaries.
- Peterson, D. A. and others, "Wildfire-driven thunderstorms cause a volcano-like stratospheric
  injection of smoke", *npj Climate and Atmospheric Science* 1, August 2018; and Christian, K. and
  others, 2019, on that smoke's lifetime of about five months. Both read 2026-12-09 through search
  summaries.

**Puget Sound:**
- Atwater, B. and Moore, A., "A tsunami about 1000 years ago in Puget Sound, Washington", *Science*
  258:1614-1617, 1992 (USGS listing). Read 2026-12-09 through search summaries.
- The 1949 Tacoma Narrows landslide wave: Chleborad, 1994, as summarized by a later paper on Puget
  Sound landslide tsunamis. Not read directly.
- Encyclopedia of Puget Sound, "Puget Sound's physical environment" (eopugetsound.org): an average
  depth of 62.5 m south of Admiralty Inlet, nearly 300 m at the deepest. Read 2026-12-09 through
  search summaries.
- NOAA National Centers for Environmental Information, hydrographic survey H13491, Dyes Inlet,
  surveyed 5 May to 22 June 2021, descriptive report approved 9 November 2021 (ngdc.noaa.gov): depths
  to 41.2 m below mean lower low water across the survey's area. Its listing and report metadata
  read 2026-12-09; the depth grids themselves are not read yet (rung 1).
- Elevations along the line of sight: the SRTM 30 m dataset through opentopodata.org (dataset
  srtm30m), sampled 2026-12-09 by the agents that reviewed this design: profiles of about 100
  points from Tolmie Peak's summit (46.9582 N, 121.8773 W), near the site, beyond the site to the
  Olympics, and from Paradise, and a 60-point profile of the first 3 km from the summit.
- The pad's point: the USGS 3D Elevation Program's 10 m model (NED, dataset ned10m) through
  opentopodata.org, sampled 2026-12-09 by the same reviewer: Tolmie Peak's summit 1,811 m at
  46.9582 N, 121.8773 W; the earlier point 0.56 km south-southeast 1,589 m, with the peak's ridge
  at 1,799 m across its line to the strike.

**The ascent and the journey:**
- NASA, *Wings in Orbit: Scientific and Engineering Legacies of the Space Shuttle, 1971-2010*
  (2011), chapter "The Space Shuttle and Its Operations", pages 53 to 73 (nasa.gov PDF). Read
  2026-12-08.
- NASA, Gemini XI mission pages: docking about 94 minutes after liftoff, September 1966. Read
  2026-12-08 through search summaries.

**Accessibility:**
- W3C, "Understanding Success Criterion 2.3.1: Three Flashes or Below Threshold", WCAG 2.2, updated
  17 September 2025. Read 2026-12-08.
- ITU-R BT.1702-3, "Guidance for the reduction of photosensitive epileptic seizures caused by
  television", November 2023 (title and version from itu.int). Read 2026-12-08.
- Epilepsy Society, "Photosensitive epilepsy", published 23 February 2020, updated 10 November
  2026. Read 2026-12-08.
- Game Accessibility Guidelines, full list (gameaccessibilityguidelines.com). Read 2026-12-08.

**The look of a strike:**
- Wright, C. J. and others, "Surface-to-space atmospheric waves from Hunga Tonga-Hunga Ha'apai
  eruption", *Nature* 609:741-746, 2022 (doi:10.1038/s41586-022-05012-5). Read 2026-12-08 on PMC.
- Popova, O. P., Jenniskens, P. and others (the Chelyabinsk Airburst Consortium), "Chelyabinsk
  airburst, damage assessment, meteorite recovery, and characterization", *Science*
  342:1069-1073, 2013. Read 2026-12-09 in the authors' manuscript, marked "submitted for
  publication: Confidential 26 Sept. 2013" (TU Delft's repository; its plus-or-minus signs lost in
  the text extraction): the entry (97 km, 19.16 km/s, 18.3 degrees), the fragmentation heights,
  the peak magnitude and radiated energy, the damage model, the injuries, the meteorites and the
  winds quoted in 4.9.
- Brown, P. G. and others, "A 500-kiloton airburst over Chelyabinsk and an enhanced hazard from
  small impactors", *Nature* 503:238-241, 2013. Read 2026-12-08 through search summaries.
- Glasstone, S. and Dolan, P. J., *The Effects of Nuclear Weapons*, 1977, cited through Collins and
  others 2005; not read directly.

**The fragments** (4.9):
- Borovička, J., Spurný, P., Brown, P., Kalenda, P., Shrbený, L., "Atmospheric behavior of the
  Chelyabinsk impactor", conference abstract, Asteroids, Comets, Meteors, Helsinki, 2014
  (psr.it.helsinki.fi). Read 2026-12-09.
- Popova, O. and others, "The Chelyabinsk meteor", conference abstract, Asteroids, Comets, Meteors,
  Helsinki, 2014. Read 2026-12-09, for the deceleration and for Tunguska's 3 to 50 Mt.
- Foschini, L., Gasperini, L., Stanghellini, C., Serra, R., Polonia, A., Stanghellini, G., "The
  atmospheric fragmentation of the 1908 Tunguska Cosmic Body: reconsidering the possibility of a
  ground impact", arXiv:1810.07427, dated 5 June 2018, version 2 of 11 February 2019. Read
  2026-12-09: Tunguska's devastation, the binary hypothesis it summarizes (Longo and others, 2005
  and 2011, not read directly), and its quotations of the two rules below.
- Passey, Q. R. and Melosh, H. J., "Effects of atmospheric breakup on crater field formation",
  *Icarus* 42:211-233, 1980, the dispersion equation (Foschini and others' eq 24); and Laurence,
  S. J., Deiterding, R., Hornung, G., "Proximal bodies in hypersonic flow", *Journal of Fluid
  Mechanics* 590:209-237, 2007, the 0.16 rule for leaving the parent's shock. Both as Foschini and
  others quote them; not read directly.
- Jewitt, D., Kim, Y., Li, J., Mutchler, M., "The Dimorphos Boulder Swarm", *The Astrophysical
  Journal Letters* 952:L12, 2023 (doi:10.3847/2041-8213/ace1ec; arXiv:2307.12506, submitted 24 July
  2023). Abstract read 2026-12-09.
- NASA National Space Science Data Center, "Comet Shoemaker-Levy 9 Collision with Jupiter"
  (nssdc.gsfc.nasa.gov/planetary/impact.html), last updated 30 December 2004: the impact times of
  16 to 22 July 1994, the latitude, and the turning planet. Read 2026-12-09.

**Deflection, prediction and other constants:**
- Thomas, C. A. and others, "Orbital period change of Dimorphos due to the DART kinetic impact",
  *Nature* 616:448-451, 2023 (-33.0 ± 1.0 minutes). Read 2026-12-08 through search summaries.
- Jenniskens, P. and others, "The impact and recovery of asteroid 2008 TC3", *Nature* 458:485-488,
  2009, and NASA CNEOS, "Asteroid 2008 TC3 Strikes Earth: Predictions and Observations Agree". Read
  2026-12-08 through search summaries.
- Kopp, G. and Lean, J. L., "A new, lower value of total solar irradiance: Evidence and climate
  significance", *Geophysical Research Letters* 38, L01706, 2011 (1,360.8 ± 0.5 W/m2). Read
  2026-12-08 through search summaries.
- Pravec, P. and Harris, A. W., *Icarus*, 2007, for D = 1329 km / sqrt(albedo) x 10^(-H/5), as
  cited by later papers. Read 2026-12-08 through search summaries.
- The H-G phase law for asteroid brightness (Bowell, E. and others, "Application of photometric
  models to asteroids", in *Asteroids II*, University of Arizona Press, 1989), used with the
  standard slope G = 0.15. Not read directly; the formula is the IAU's standard one.
- Terrestrial refraction: the coefficient 0.13 is the usual surveying value for a standard
  atmosphere (assumption, not tied to a source here; it moves the angles by 0.05 to 0.07 degrees).

## Appendix C. What is borrowed, and stale items found

- **Half-Life (1998):** the form only, as in the setting's Appendix A. A first-person opening that
  covers the loading, with the player free to look around. Nothing else.
- **The operator's own "The Dream":** its asteroid and its new star in the sky, re-read as a
  regional, survivable strike. Its dream twist is not used (question 12).
- **Real engineering, not fiction, for the look:**
  - the Shuttle's ascent;
  - a reusable booster flying itself home;
  - Gemini 11's first-orbit rendezvous;
  - the auto-darkening glass of a welder's lens;
  - the Tonga wave seen from orbit.

  The transport, the booster, the pad, the gantry and the gate are our own designs.
- **Stale or conflicting, found while writing:**
  1. [The mothership sizes research](../reference/research/2026-11-13-mothership-sizes/README.md)
     labels the S shuttle (19 seats) "the intro's ride". If he picks the M ferry (question 9),
     that label moves.
  2. [docs/game/intro_sequence.md](../game/intro_sequence.md) proposes a pre-rendered web
     cinematic as an option. This design captures from the engine instead (6.5).
