# The departure: watching the strike from Mount Rainier, then the journey to the Kintsugi

<!-- planned files: data/intro/departure.ron data/intro/ascent.ron data/ship/arrivals.ron data/world/impacts.ron -->

**Status (2026-12-22):** designed 2026-12-08 and 2026-12-09, and nothing here is built. His answers
settle the place and its name, that nobody is hurt, the gantry and the liftoff, and that the
collision effect is built first (section 8). Whether the strike is real or a dream waits on his look
at it (question 12). Questions 3 to 11, 13 and 14 have a recommendation that stands as a working
assumption, his answer pending.

**Code:** none yet. What it builds on is in 6.1. Every strike number comes from one committed script,
[intro-departure/impact.js](intro-departure/impact.js) (run it with
`node docs/design/intro-departure/impact.js`), and its saved output,
[intro-departure/impact-output.txt](intro-departure/impact-output.txt).
**Data:** the files this will make are in 6.2. The impact site and the pad are data values.

**Its neighbours:**
- [game-setting-and-intro.md](game-setting-and-intro.md) ("the setting" below) holds the setting, the
  lore and the arrival (its section 5), where this ends. The two stay two documents: both number their
  sections from 1, code and data cite those numbers, and they overlap only where one hands over to the
  other (1.2).
- [fire-props-and-combustion.md](fire-props-and-combustion.md) section 4 is the asteroid ladder that
  this builds as its own rungs (6.4).

**The record:** the first summary, the working behind every number, the literature on dust and soot,
the sources with their dates, the wave estimates and the checks against real fireballs are word for
word in [the record](../history/2026-12-intro-departure.md), under the section numbers used here.

**Checked against the code 2026-12-22**, when this document was split from its record. The script's
output was run again and is the same as the saved file. Every file 6.1 names exists. Corrected:
- the transport docks in a bay; the Hangar Bay 1 of the hand-made ship is gone (3.1, 6.4 rung 12);
- the Fleet page's words to change are the live page's; the setting's draft of it is in that
  document's record (2.6).

**How claims are marked.** World facts cite a source and its date (the record's Appendix B).
"Computed" means arithmetic on cited figures or equations (the record's Appendix A, and the script).
"Assumption" marks a number of ours that data or a measurement should replace. Draft words are marked
as drafts; when built, every word comes from `data/i18n/en.json` by key.

---

## 0. In short

- **What happens.** A stone from space 250 m across comes down on Silverdale, Washington, on Puget
  Sound. The whole region moved out of its way days ahead, and nobody is hurt. Earth stays healthy, and
  the region heals. You chose the fleet. You watch from the windows of a gantry on Tolmie Peak, on
  Mount Rainier's northwest flank, 1.8 km up and 98 km away; you board; the boom passes; and your
  transport climbs into the dawn with the column still rising behind you. An hour later it passes
  through the Earth gate to the Kintsugi, between the stars, and the arrival begins.
- **What reaches the summit, and when:** the light at once; the heat over 38 s; the shaking at 20 s;
  the bulk of the stones at 2.4 minutes; the boom at 4.0 minutes. Liftoff is 6 minutes after the
  strike (2.2).
- **It does not come alone.** Five smaller stones travel with it and burst high in the air, and pieces
  break off the big one on its way down. There is still one crater (4.9).
- **The collision effect is built first** (his answer to question 12). Rungs 1 to 7 are the strike
  itself, and rung 8 is his look at it from the summit. If 250 m does not look great, the scene becomes
  a dream, free to use any size, still running the real physics.
- **How long it takes:** about 9 minutes from black to stepping off, with declared time-lapses, and a
  short version of about 3 (section 3).
- **Safe to watch:** a warning first, a reduced-flash setting, never more than three flashes in a
  second, captions, a camera-shake setting and a skip (section 5).
- **Cost:** the new pieces add at most 3.5 ms of GPU and 1.0 ms of main-thread CPU, are drawn on each
  machine and never cross the network (6.2, section 7).
- **Where it sits in the story.** The arrival this leads to is the prologue, the time before the
  tragedy that opens the main story arc (the setting's 10.5.8.2). A player who starts after the tragedy
  begins aboard the fleet, with the prologue's day played as their own memory (its 10.5.9). Whether that
  memory includes this departure has not been asked.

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
| The craft: "A small transport with a dozen seats or more" (5.2) | Changed to his "large human transport". Decided 2026-12-22: an M-class ferry (72 seats, the class decided 2026-11-13 in [mothership-master-plan.md](mothership-master-plan.md) 1.5) built to fly from the ground on a reusable booster (question 9) |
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

**Decided: watch from the gantry, then lift off after the boom** (his answer to question 2: "Yes,
sounds good."). You stand at the gantry's windows on the mountain, 1.8 km up, looking northwest down
across the lowland at the strike 98 km away. It keeps his newest and most specific image ("up on mount
rainier looking down"), and it keeps his first, because the takeoff happens with the strike minutes old
and still rising. The other version, lifting off 70 s before the strike and seeing it from the climb,
stays a timeline variant, a few rows of data. What "lifting off quickly" can mean against the arrival
times is in 2.2.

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

The Library shelf "The Game's Story" (docs/user/story/). This design edits none of its pages. Once he
says yes, they are edited and the Library copy resynced with `node scripts/build-library.js` where a
page has one. Proposed words are drafts. The place name in them comes from the impact's data row (6.2).

| Page | Current words (exact) | Proposed (draft) |
|---|---|---|
| [the_fleet.md](../user/story/the_fleet.md) | "Earth is healthy. Nobody had to leave. We left anyway, the way people always have: to see what is out there, and to learn to live well anywhere." | "Earth is healthy. Nobody had to leave. We left anyway, the way people always have: to see what is out there, to learn to live well anywhere, and so that one bad day could never end us all. On the morning you left, Earth showed why. A stone from space came down on the shore of Puget Sound, where everyone had known for days it would. The whole region had moved out of its way, and nobody was hurt. The land is healing, the way people heal it." |
| the_fleet.md, heading and paragraph | "## Today you arrive" and "A transport is bringing you in with a dozen other new crew and a hold full of cargo. Welcome aboard." | "## Today you leave Earth" and "Today you leave Earth. You were one of the people who moved out of the stone's way, and you chose the fleet. A transport is taking you up from the mountain with other new crew and a hold full of cargo: to orbit, through the gate, and out to the Kintsugi between the stars. Welcome aboard." |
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
| | The arrival: approach, docking, stepping off | 8:26 to about 9:05 | | about 40 s, then yours | Setting section 5, beats 3 to 5: the mothership between the stars grows from a point of light; the transport passes into its bay; the door opens; the Welcomer at the bottom of the ramp | as section 5: full control from the moment you step off | as section 5 |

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
script [intro-departure/impact.js](intro-departure/impact.js) implements them, written from the paper
rather than copied from the program's code. Where the program's live code differs from the paper, the
script follows the paper and prints the code's value beside it. The working is in the record's
Appendix A.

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

**250 m, the working assumption** (question 3, his answer pending). It is the largest round size that
passes his three tests: a large-scale evacuation, a person on Rainier who survives, and no years of
global harm (4.2). "At the pad" is the gantry on Tolmie Peak's summit, 98.1 km away.

| Diameter | Energy at entry | Crater | Windows shatter within / wood-frame houses collapse within | At the pad: heat / stones / boom | Peak global cooling | Verdict |
|---|---|---|---|---|---|---|
| 150 m | 194 Mt | 2.7 km | 70 / 28 km | none, no fireball / none / 3.2 kPa | 0.17 °C | a smaller, darker show |
| 200 m | 460 Mt | 3.3 km | 104 / 42 km | 70 kJ/m2 / 2.1 cm / 5.4 kPa | 0.31 °C | the cautious choice |
| **250 m** | **898 Mt** | **4.2 km, 450 m deep** | **135 / 54 km** | **156 kJ/m2 (4.1 kW/m2 for 38 s) / 2.7 cm / 7.9 kPa** | **0.48 °C** | **recommended** |
| 300 m | 1,551 Mt | 4.9 km | 166 / 66 km | 285 kJ/m2 / 3.2 cm / 10.6 kPa | 0.69 °C | 1.4 times Pinatubo |
| 350 m | 2,464 Mt | 5.7 km | 195 / 78 km | 468 kJ/m2, 99 per cent of the first-degree burn dose / 3.7 cm / 13.7 kPa | 0.93 °C | nearly twice Pinatubo |

What the story and the build rest on, at 250 m:
- **Everyone near a window must be away or under cover.** Windows shatter within 135 km (the live
  program's 5 kPa line), and that is the evacuated region.
- **At the pad, people under cover are safe.** The heat outdoors is two-fifths of a first-degree burn
  dose. The shaking is mild (intensity IV to V). A 2.7 cm stone falls at about 42 m/s, so everyone is
  under a roof by I+143 s. The boom breaks windows, so everyone is aboard behind shutters by I+237 s.
- **One crater.** The body breaks up near 54 km into a swarm about 620 m wide, narrower than the
  crater, and reaches the ground at 16.2 km/s with 85 per cent of its energy.
- **The heat is uncertain,** from about three times higher to thirty times lower than drawn here, by
  the paper's own ranges. The watchers stand behind glass that darkens by itself.

### 4.2 The global test: dust, soot, and where "years" begins

- **The line is Mount Pinatubo, 1991,** which cooled the world by about 0.5 °C, temporarily. It is a
  cooling the world has lived through in modern times, so it is the line used for his "without causing
  many years of atmospheric poisoning".
- **The dust passes it, just.** By the rule of the newest and most cautious study (Dai and Timmermann,
  2025), a 250 m body lifts about 16 Tg of dust and cools the world by about 0.48 °C at its peak. The
  line falls at 256 m. The rule is an upper limit, and our sizes are smaller than any that study ran.
- **Soot from the region's fires is the largest uncertainty in this design.** Two choices keep it low:
  a **wet-season strike** (question 5), with soaked forests, and an evacuation that shuts off the
  region's gas.
- If he wants room to spare, 200 m (0.31 °C) is the cautious choice.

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
where its pressure is high.

- The Kitsap towns are destroyed. Seattle is badly damaged: wood-frame houses and weaker buildings
  down, and fires.
- Tacoma, Everett and Port Townsend sit at the wood-frame collapse line: many houses down or wrecked.
- Olympia, Port Angeles, Victoria and Bellingham lose their windows.
- The pad loses glass and nothing else.

Shown in the game, the region is empty when it happens (2.2).

### 4.4 The view from the mountain

- **The pad's place** (a data value, question 4): the summit of Tolmie Peak, on Rainier's
  northwest flank above Mowich Lake: 1,811 m at 46.9582 N, 121.8773 W (the USGS 10 m elevation
  model, NED). The strike lies on a bearing of 321 degrees, 98.1 km away (computed by haversine on
  a 6,371 km sphere; 98.2 km on the WGS84 ellipsoid), and 101 km from Mowich Lake.
- **The summit, not the ridge below it.** 0.56 km to the south-southeast the peak's own ridge hides the
  whole fireball. Any other pad point gets the same check before it is used (rung 11).
- **Looking down.** From the pad the site is 1.50 degrees below level (1.44 with the air's usual
  refraction). The angle to a point at sea level a distance d away, from height h, is
  atan((h + d^2 / 2R) / d).
- **Behind the strike** stands the Olympic Mountains' eastern front, its skyline 0.83 to 0.85 degrees
  below level. The fireball's dome is 3.44 degrees wide (bearings 320 to 323) and rises from 1.50
  degrees below level to 0.22 above it, so its top stands about 1.1 degrees above the skyline. The
  Brothers and Mount Constance stand at bearings 310 and 314, clear of the dome.
- **The line of sight** clears the lowland except at the last hills east of Dyes Inlet, near 47.602 N,
  122.644 W, which hide the dome's lowest 44 to 50 m: 98 per cent of it is in view. Near the summit the
  ground stays below the line by about 30 m at the closest, the least certain figure here. The south side of the
  mountain (Paradise) has no view. Rung 11 repeats every one of these checks in the engine's own
  terrain.
- **The boom** is 7.9 kPa, about 172 dB referenced to 20 micropascals. The program would print 78 "dB"
  for it, because it references 1 pascal; the screens give kilopascals only (3.5).

### 4.5 The climb: real ascent data, and why it is safe to go

The anchors are the Space Shuttle's (NASA, *Wings in Orbit*, 2011), the best-documented crewed ascent:

| T | Height | Note |
|---|---|---|
| +60 s | about 12 km | the hardest shaking (high dynamic pressure); above most cloud (the engine's Earth cloud slab is 1 to 12 km, data/planets/earth.ron) |
| +122 s | 45 to 50 km | booster separation |
| about +170 s | about 62 km | the Sun rises for the craft, if it is 8 degrees below the ground's horizon at liftoff (computed; the hour before sunrise, question 5) |
| +512 s | 117 km, about 1,500 km downrange (estimate) | engine cutoff, 3 g in the last minute |

A passenger limit of 3 g sets the time to orbit, however far ahead the craft is. The time-lapse
shortens the climb, not the physics.

**Why liftoff at I+360 s is safe** (computed): the blast has passed the pad (I+237 s), and the bulk of
the stones has landed (I+143 s). The craft waits under the pad's roof until I+250 s, then stands open
for about 90 s to the last stones thrown at 75 and 80 degrees, which its armoured hull takes
(assumption: its design file carries the armour). It climbs east, away from the strike. The dust cloud
needs 33 to 82 minutes to reach the mountain, which is the story's reason to go soon after the boom.

### 4.6 What it looks like

- **The new star before the strike** shines at about magnitude +3.8 an hour out, -0.1 at ten minutes,
  -3.6 at two minutes and -6.6 at thirty seconds; lit from the side it is about 2 magnitudes dimmer. It
  stands in the northwest, out of the dark part of the dawn sky (a choice of ours, assumption), about
  46 degrees up an hour out, 41 at ten and at two minutes, 37 at thirty seconds and 26 as it meets the
  air. Then it slides down to the strike in the last 8 seconds.
- **The entry** takes 8.1 s from 100 km to the ground. The Chelyabinsk fireball of 2013, from a body
  about 20 m across, looked about 30 times brighter than the Sun to nearby observers. This body is
  twelve times wider, so the glass's tint is not decoration.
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
  worked out here for a clear sky becomes the worst case.
- **Seen from above,** the front of the 2022 Hunga Tonga eruption is the reference: a wave in the air
  visible from orbit.
- **From near space (D11).** The column and its umbrella, seen from above against the dark ground.
  The Sun reaches the column's upper part before it reaches the land, because anything 60 km up
  sees a Sun 8 degrees below the ground's horizon (computed). The dust streams east on the winds.
- **From orbit (D12).** At cutoff the strike is far behind. The column's top shows over the Earth's
  edge if it stands high enough (a 26 km plume top shows from 1,800 km away at 117 km height,
  computed). D11 is the scene's composed view; D12 is the farewell.

### 4.7 The water: what waves the strike sends round the Sound

- **The site is on land at the shore** (a data value), at the head of Dyes Inlet. The crater, 4.2 km
  across and about 450 m deep, takes in the north end of the inlet and floods into a round bay, which
  is the scar the aftermath keeps.
- **A strike on land makes no wave in the program at all.** As an upper bound, a strike in the inlet
  itself (10 to 20 m deep, unchecked) would raise 4.3 to 8.6 m on the Bremerton waterfront and 1.5 to
  3.1 m at Seattle. In the deep main basin it would send Seattle 9.5 to 23 m, which is why the site
  stays on the Kitsap shore.
- **On the shores, then:** the waterfronts of Dyes and Sinclair Inlets take waves of a few metres at
  most, the main basin less, plus local slide waves from the shaking. All of it happens in an empty
  region.
- The depth at the strike point is checked against NOAA's 2021 survey (H13491) in rung 1.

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
model, checked against the Chelyabinsk breakup of 2013. The companions' sizes and times are data,
choices of ours (assumption).

**The main body, 250 m, on the way down** (seen from the pad, northwest, bearing 318 to 321):
- It meets the air at I-8.1 s, 26 degrees above level, and starts to glow. It hardly slows until it
  breaks.
- From about 83 km up, dust and grit stream off its surface, as at Chelyabinsk, leaving a trail
  down the sky. Chelyabinsk's trail then split "leading to two cylindrical vortices" as its hot gas
  rose (Popova and others, 2013), a detail worth keeping in the trail's look.
- It breaks up at 54.5 km, at I-4.8 s, 18 degrees above level, and flattens into a swarm 620 m wide
  that lands as one (4.1). The model keeps the swarm inside one shock.
- **Pieces breaking off** are under 40 m; anything larger stays in its parent's shock. Each slows
  faster, drops behind the main body, bursts higher, and is still within about 160 m of the main path
  when it does. From the pad they are sparks falling away behind the streak and flaring out, not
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
- **Its own light, which the program does not count.** On the way down the swarm brings between 1.5 and
  75 kJ/m2 of light to the pad, most of it in the last 1.6 s. So the gantry's glass darkens with the
  streak, not only at the strike, and nobody watches from outdoors (5.1).

**The companions.**
- **Where they come from:** the deflection that turned the parent aside also knocked boulders loose,
  as DART's impact did (2.2).
- **Why they land apart:** Earth turns under them, 0.313 km a second at this latitude, so a piece that
  arrives later lands farther west.
- **None reaches the ground whole.** The smallest stony piece that would is 82 m (computed). A
  companion of 90 m or more would open its own crater: a variant row, not recommended, because a second
  crater breaks the single round bay of the story.
- **The five** (sizes and times are data; each burst's figures computed):

  | | Size | Streak starts, bursts | Burst height, energy | From the pad | Peak brightness (Sun = 1); light at the pad | Its boom at the pad | Under the burst (ground zero from the strike) | Stones that land |
  |---|---|---|---|---|---|---|---|---|
  | C1 | 20 m | I-29.6 s, I-23.2 s | 20.9 km, 281 kt | 9.0 degrees up, bearing 323, 116 km | 0.59; 1.1 kJ/m2 | I+329 s, 286 Pa | 2.2 kPa (16.9 km north-northwest) | 4 to 6 t |
  | C2 | 10 m | I-22.1 s, I-16.4 s | 30.2 km, 24 kt | 12.2 degrees, 322, 129 km | 0.04; 75 J/m2 | I+373 s, 101 Pa | 0.53 kPa (27.2 km northwest) | 0.5 to 0.8 t |
  | C3 | 6 m | I-16.1 s, I-10.9 s | 36.2 km, 4.0 kt | 14.0 degrees, 321, 137 km | 0.006; 11 J/m2 | I+404 s, 48 Pa | 0.22 kPa (34.4 km northwest) | 0.1 to 0.2 t |
  | C4 | 14 m | I+9.9 s, I+15.9 s | 25.8 km, 80 kt | 10.1 degrees, 318, 130 km | 0.13; 0.24 kJ/m2 | I+409 s, 157 Pa | 1.0 kPa (30.1 km northwest) | 1.3 to 2.2 t |
  | C5 | 28 m | I+49.9 s, I+56.7 s | 16.1 km, 905 kt | 5.9 degrees, 314, 127 km | 1.6; 2.8 kJ/m2 | I+443 s, 404 Pa | 5.4 kPa (31.7 km west-northwest) | 10 to 17 t |

  - **Peak brightness** scales from Chelyabinsk's (assumption: the peak grows with the energy).
  - **The booms** use the airburst fit of Collins and others (2017). Each reaches the pad as a long
    rolling rumble rather than a crack.
  - **Under the bursts**, inside the evacuated region, glass is damaged beneath C1 and C4 and shatters
    beneath C5, in empty country between Hood Canal and the Olympic foothills. Nobody is there.
  - **Stones that land** come down at their falling speed, minutes after each burst, a few kilometres
    downwind of it.

What the gantry sees of them is in 3.1 and 3.2, beat by beat.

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
| HDR | an Rgba16Float scene target with one dither (FEATURES, "Scene Target and Present Pass") | partly: one tone curve for the whole frame since 2026-12-22, exposure is fixed, and bloom is built but never called (FEATURES, "Bloom Post-Process"). "The one tonemap" ([hdr-scene-target.md](hdr-scene-target.md), increment 5), exposure and bloom ([renderer-roadmap.md](renderer-roadmap.md) section 6) come before the flash |
| Local lights | point, spot and capsule, up to 2048, tiled (src/renderer/light.rs, light_tiles.rs) | for the gantry and cabin |
| Particles | One pool on the graphics card for every effect, with an entry for each source and the floating-origin rebase (src/renderer/particle_pool.rs, 2026-12-22) | the debris is one more effect file; its own motion over a planet is not there |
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
    - Gate: one run from the first black frame to stepping off in the hangar.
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
   **Decided 2026-12-22:** one 72-seat ferry from the ground to the ship, the same seat the whole
   way ("Yeah, let's do that.").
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

## Appendix C. What is borrowed

The working (Appendix A) and the sources (Appendix B) are in the record.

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
