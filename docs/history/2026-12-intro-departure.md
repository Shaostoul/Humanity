# The departure from Earth: the record, 2026-12-08 and 2026-12-09

Moved here word for word on 2026-12-22 from [intro-departure.md](../design/intro-departure.md), the
design to build from, when that document was split from its record (item 5 of the docs condense pass in
[docs-to-update.md](../ai/docs-to-update.md)). It holds the first summary, the two versions of the
takeoff side by side, the physics in full (the sizes, the dust and soot, the view, the climb, the look,
the water and the fragments), the working behind every number (Appendix A), the sources with their dates
(Appendix B), and the stale items found while writing. The section numbers are the design's own, so a
reference to "4.2" or "Appendix A" finds both halves. Only the link targets were changed, to work from
this folder.

This is a record and is not kept current. Where it and the design differ, the design is right. The
script and its saved output stay beside the design, in `docs/design/intro-departure/`.

Its companion, the record of the setting and the arrival, is
[2026-11-game-setting-and-intro.md](2026-11-game-setting-and-intro.md).

## The status line as it stood

**Status: a design, written 2026-12-08, reworked 2026-12-09 around the operator's answer on the
story, against main at 389c6cf3c, then corrected the same day after an independent review against
the impact paper's 2013 errata, then reworked again the same day around his answers on naming
Silverdale and on questions 1, 2 and 12 (1.1, section 8): the fragments are new (4.9), and the
collision effect comes first in the build (6.4). Nothing here is built.** Every strike number comes
from one committed script, [intro-departure/impact.js](../design/intro-departure/impact.js), and its saved
output, [intro-departure/impact-output.txt](../design/intro-departure/impact-output.txt). It extends
[game-setting-and-intro.md](../design/game-setting-and-intro.md), which holds the agreed setting and the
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

## 0. In short, as first written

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

## 2. The story reading

### 2.3 The vantage and the takeoff: the two versions side by side

| Version | What you see | For it | Against it |
|---|---|---|---|
| **Watch from the gantry, lift off after the boom** (decided: his "Yes, sounds good.") | You stand at the gantry's windows on the mountain, 1.8 km up, looking northwest down across the lowland at the strike 98 km away. You board before the stones arrive, the boom comes 4.0 minutes after the flash, and liftoff follows 6 minutes after the strike, into the still-rising column's dawn | His 2026-12-09 image exactly ("up on mount rainier looking down"), standing and free to look, the way a Half-Life opening works. The real sequence a distant strike brings (a silent flash, the shaking, the stones, the boom) teaches how fast light, rock and sound travel. The takeoff is still "as an asteroid crashes": the column is rising and the last stones are still falling | The craft lifts after the strike rather than at the instant of it |
| Lift off 70 s before the strike, see it from the climb | The craft is 15.6 km up over the mountain's flank at the strike, 108 km away; the strike is 8.7 degrees below level (computed), truly looking down | His 2026-12-08 image exactly (taking off as it crashes); no hold on the pad | "On Mount Rainier" becomes "above it"; the ground sequence (shaking, stones, boom) is lost; the view is a seated one through a window; the climb crosses the falling debris |

**Decided: watch from the gantry, then lift off** (his answer to question 2, 2026-12-09). It keeps
his newest and most specific image, and it keeps his first, because the takeoff happens with the
strike minutes old and still rising. The other version stays a timeline variant, a few rows of
data. What "lifting off quickly" can mean against the arrival times is in 2.2.

### 2.6 The lines that would change: the rows for the setting's own draft

The pages are the setting page draft (game-setting-and-intro.md 1.1) and the Library shelf "The
Game's Story" (docs/user/story/). This design edits none of them. Once he says yes, they are
edited and the Library copy resynced with `node scripts/build-library.js` where a page has one.
Proposed words are drafts. The place name in them comes from the impact's data row (6.2).

| Page | Current words (exact) | Proposed (draft) |
|---|---|---|
| Setting 1.1 and [the_fleet.md](../user/story/the_fleet.md) | "Earth is healthy. Nobody had to leave. We left anyway, the way people always have: to see what is out there, and to learn to live well anywhere." | "Earth is healthy. Nobody had to leave. We left anyway, the way people always have: to see what is out there, to learn to live well anywhere, and so that one bad day could never end us all. On the morning you left, Earth showed why. A stone from space came down on the shore of Puget Sound, where everyone had known for days it would. The whole region had moved out of its way, and nobody was hurt. The land is healing, the way people heal it." |
| Setting 1.1 | "Today you arrive. A transport is bringing you in with a dozen other new crew and a hold full of cargo. Welcome aboard." | "Today you leave Earth. You were one of the people who moved out of the stone's way, and you chose the fleet. A transport is taking you up from the mountain with other new crew and a hold full of cargo: to orbit, through the gate, and out to the Kintsugi between the stars. Welcome aboard." |
| the_fleet.md, heading and paragraph | "## Today you arrive" and "A transport is bringing you in with a dozen other new crew and a hold full of cargo. Welcome aboard." | "## Today you leave Earth" and the paragraph above |

## 3. The beats: the row that named the hand-made ship's hangar

| # | Beat | Clock | Time | Length | What you see and hear | Your control | Underneath |
|---|---|---|---|---|---|---|---|
| | The arrival: approach, docking, stepping off | 8:26 to about 9:05 | | about 40 s, then yours | Setting section 5, beats 3 to 5: the mothership between the stars grows from a point of light; the transport passes into Hangar Bay 1; the door opens; the Welcomer at the bottom of the ramp | as section 5: full control from the moment you step off | as section 5 |

## 4. The physics, with real numbers

All strike numbers come from the Earth Impact Effects Program's paper: the equations of Collins,
Melosh and Marcus (2005), with the authors' "Errata and Improvements" of 13 May 2013. The committed
script [intro-departure/impact.js](../design/intro-departure/impact.js) implements them, written from the
paper rather than copied from the program's code, and its output is saved beside it
([impact-output.txt](../design/intro-departure/impact-output.txt)). Where the program's live code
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

### 4.3 Around the Sound: how the arrival times and the damage were read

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

## 6.4 The rungs: rung 12's gate as first written

12. **The gate and the hand-off to the arrival.**
    - Build: the Earth gate's design file; passing through it into the arrival's beat 1 (setting
      rung 4).
    - Gate: one run from the first black frame to stepping off in Hangar Bay 1.

## Appendix A. The working

**The script.** [intro-departure/impact.js](../design/intro-departure/impact.js) computes every strike figure
in this design. Run it from the repo root with `node docs/design/intro-departure/impact.js`; its
output is saved as [intro-departure/impact-output.txt](../design/intro-departure/impact-output.txt). It has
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

**The places** (computed with haversine from rounded coordinates; the strike at the
town's published centre, 47.6445 N, 122.6949 W):

| Place | Distance |
|---|---|
| Bremerton | 9.8 km |
| Poulsbo | 10.8 km |
| Port Orchard | 12.4 km |
| Bainbridge Island (Winslow) | 13.2 km |
| Seattle downtown | 27.5 km |
| Gig Harbor | 36.1 km |
| Tacoma | 47.4 km |
| Everett | 52.3 km |
| Port Townsend | 52.8 km |
| Olympia | 69.2 km |
| Port Angeles | 76.1 km |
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
  bearings of 319.6 to 323.1.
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
