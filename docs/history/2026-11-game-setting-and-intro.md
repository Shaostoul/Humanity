# The game's setting and its intro: the record, 2026-11-02 to 2026-12-20

Moved here word for word on 2026-12-22 from
[game-setting-and-intro.md](../design/game-setting-and-intro.md), the design the game follows, when
that document was split from its record (item 5 of the docs condense pass in
[docs-to-update.md](../ai/docs-to-update.md)). It holds the design as first written wherever a
decision or the building replaced it: the status line and the summary, the orchestrator's first
answers, the draft pages, the real ideas behind "it is still you" with their sources, the recorder
that the field lifeline replaced, the hand-made ship's places, the table of what existed, the first
rungs, the questions as asked, the widths Agartha might have had, the other limits weighed for the
jump, and the sums. The section numbers are the design's own, so a reference to "4.1" or "question 6"
finds both halves. Only the link targets were changed, to work from this folder.

This is a record and is not kept current. Where it and the design differ, the design is right; the
design's opening lists what a check against the code on 2026-12-22 corrected. The operator's own
words are all in the design too, except where one is quoted here inside a passage that moved.

Its companion, the record of the departure from Earth, is
[2026-12-intro-departure.md](2026-12-intro-departure.md).

## The status line as it stood

**Status: a design, written 2026-11-02 against main at 5aefdb02f. Rungs 1 and 2 of section 9 are
built (2026-11-21): the Library shelf "The Game's Story" (docs/user/story/), the glossary terms, the
respawner's purpose by key; respawners as places, General Services, `wake_at`, the death screen's
list, guests waking in General Services and the `body` ledger line (docs/FEATURES.md, "Respawners as
places"). The pages use "the lifeline" (question 11, agreed) and the field lifeline of
[respawn-and-revival.md](../design/respawn-and-revival.md) in place of this design's recorder (his 10.1 words).
The rest is not built.** The departure before the arrival (2026-12-08/09) is designed in
[intro-departure.md](../design/intro-departure.md). The operator decides. Every recommendation here is the author's (an agent's) unless it is marked as the
orchestrator's or as the operator's own words. Section 10 holds the questions only he can answer,
each with a recommendation.

**How claims are marked** (the convention of [ship-homes-and-logistics.md](../design/ship-homes-and-logistics.md)
and [leaving-the-ship.md](../design/leaving-the-ship.md)):
- Repo facts cite a file, and a line where it helps, read at 5aefdb02f. Lines drift.
- World facts cite a source and the source's own date.
- "Computed" means arithmetic on cited figures; Appendix B shows the working.
- "Assumption" means a number of ours that data or a measurement should replace.
- Draft words (what a person would read) are marked as drafts. Words people read come from
  `data/i18n/en.json` by key when built; this design writes no UI.

## 0. In short, as first written

- **The setting.** Centuries from now humanity is one people, at peace. Earth is healthy; nobody had
  to leave. The fleet left by choice, to see what is out there and to learn to live well anywhere.
  Its motherships cruise between the stars under a drive that never stops, and every home aboard is
  a working Earth homestead: Earth's weight at the drum's rim, Earth's day, Earth's crops in real
  soil. That makes the fleet the largest experiment in living well people have ever run, and the
  best designs go two ways: ahead to the worlds the fleet will settle, and home to Earth. That is the
  tie the operator asked for between interstellar space and "designing the best Earth homesteads
  possible" (section 1).
- **Coming back as yourself: one mind on two supports, never copied** (the orchestrator's answer,
  adopted). Three rules a player can feel: the first-person feed never cuts (death dims it, and you
  wake in a burst of white light); there
  are never two of you; the fleet never wakes a copy. The third rule is what makes a final death
  possible without banning anyone (section 2).
- **The link has an edge:** 1 light-year around each mothership to start, the operator's number.
  The jump (if he adopts FTL, question 1) reaches 1 light-year to start too, so at first nothing a
  new player can reach is beyond the link. The fleet's upgrades are four separate lines (link range,
  jump reach, cruise speed, point defense), chosen by the crew's vote and built from their
  contributions. When the jump reach grows past the link, the band between them is the frontier,
  and beacons that players build pull the link out into it (section 3).
- **Beyond the link, a recorder keeps you.** Simplified and Realistic issue one to everyone and it
  cannot fail; Hardcore makes it real gear that can. Nobody is banned for dying: a Hardcore
  character can end, the person never does, and they arrive again as a new crew member on the next
  transport (section 4, the table in 4.2).
- **The intro:** a ride in a transport's window seat with a dozen other arrivals and a hold of cargo,
  the ship loading behind the view; stepping off into the hangar as the cargo comes out; the
  Arrivals desk (a bedroom of your own, where you live, how hard the world pushes back, where you
  wake); general services for anyone who walks past the desk; the walk home into the opening quests
  that already exist. Skippable after the first time (section 5).
- **Multiplayer:** the ride is client-local. The server holds only a seat on a scheduled trip, a
  few hundred bytes per arrival and nothing per frame; the same shape serves a dozen friends, an MMO
  and a solo game (section 6).
- **Nine rungs, each with its gate;** the first seven need no FTL decision (section 9).
- **Thirteen questions for the operator** (section 10).
- **His main story arc (years old; restated and its questions decided 2026-12-20):** at v1.0 the
  fleet is caught by the cloaked barrier round Agartha's manufactured system and sealed in; players
  land on the storm-bound desert planet, four times Earth's width at 1.5 g and hollow, and build a
  colony in a lava tube, the base whose barracks is where they wake, and look for the way out. Its
  canon, his answers, the planet as a server of its own, and the jump's gravity limit: 10.5. The base: [forward-operating-base.md](../design/forward-operating-base.md).

## 0.1 The orchestrator's answers, 2026-11-02

**What the orchestrator answered, the same day. These are recommendations, never his decisions:**

- (b), to (a): one mind on two supports, never copied; every crew member's mind runs on their brain
  AND on the fleet's network at once, all the time, "the way the brain's two halves are one person",
  not a backup taken now and then. Death dims the feed and does not end it; the respawner grows a new
  body, the mind settles in, and you wake. It is still you because identity is the pattern that keeps
  running, not the matter. Knowledge stays because it is the mind; everything physical is lost; body
  mods are gone because the new body is grown from the genes you were born with; each new body costs
  the fleet matter and energy (the used/contributed ledger). And the line he replied to: "The link
  needs the fleet's relays, so missions out of range are the real danger: a hardcore setting where
  death out there is final, and a softened one where you come back."
- (d), to (c): four options, of which option 1 was wrong (it woke the player "from the last backup"
  taken on leaving range, which is a copy waking, the very paradox (b) removes). The consistent
  version, which this design uses and extends in section 4: nobody is banned for dying; out of range
  the mind has only the brain unless it carries a RECORDER, a portable second support; with one, a
  death out there is still sleep until the recorder comes back into range; Hardcore, chosen per
  character at check-in, ends a character whose recorder is destroyed or never comes home in its
  power life, and the person arrives again as a new crew member; Simplified, the default, brings the
  recorder home by itself and costs what a Realistic death costs now.
- On (e): the ride can hide the loading; checking in is where the mechanic is explained, so the
  story teaches it without a tutorial; the ride is skippable after the first time.

The earlier decisions, where the design's list was brought up to date:

- **The fleet's usual state, 2026-09-15** ([gravity-and-movement.md](../design/gravity-and-movement.md)): "The
  most common state of the fleet is going to be in the perpetually forward motion going between stars
  so it makes sense the spine has gravity."
- **No FTL, decided 2026-09-15; reopened by him 2026-10-05 as a proposal** (the same document): "What
  do you think about having FTL but, designing the ships to survive indefinitely in case the FTL
  engines become permanently unavailable? Y'know, just incase the apocalypse happens... again." The
  orchestrator recommended adopting it; it is awaiting his answer (docs/PRIORITIES.md, "FTL
  reopened"). His 2026-11-02 words "jump 1 light year out" read as that direction, but he has not
  said so: question 1.
- **The mothership, 2026-09-19** ([the-mothership.md](../design/the-mothership.md)): "the homeship is meant to be
  premade. Kind of like a giant flying lived in city", and "The player just happens to be one of the
  crew members."
- **The starts, 2026-10-03** ([ship-homes-and-logistics.md](../design/ship-homes-and-logistics.md) section 1):
  Cabin, Apartment and Homestead (the full list of home kinds as data), "the default full homestead
  with everything".

## 1. The setting

### 1.1 The page a new player could read: the draft

The page as it is now: [The Fleet](../user/story/the_fleet.md).

A draft for a Library page and for the words the game shows on first arrival. Final words go into
the Library and `data/i18n/en.json` by key when built.

> **The Fleet**
>
> It is centuries from now, and humanity is one people.
>
> We did not get here by beating each other. What kept people poor and afraid was never other
> people. It was pollution, poverty, corruption, fraud and tyranny, and we ended them the way you fix
> a machine: by building ways of living in which they stopped paying. People still disagree. We
> settle it by talking and by voting, not by fighting. Peaceful harmony is not the absence of
> conflict.
>
> Earth is healthy. Nobody had to leave. We left anyway, the way people always have: to see what is
> out there, and to learn to live well anywhere.
>
> The fleet is that leaving. Its motherships are cities flying between the stars, each one home to
> more people than most countries, with transports, freighters and scouts running between them. The
> drives never stop. They push the fleet forward day and night, and that push is the weight you feel
> in a ship's spine. The great drums turn, and at their rims you weigh what you weighed on Earth.
>
> Between the stars there is no sun, no soil and no shop. Everything a person needs, the fleet makes
> for itself: air, water, food, power, tools and homes. That makes the fleet the biggest experiment
> in living well that people have ever run. Every home aboard is a real home: an Earth homestead
> under Earth's weight, on Earth's day, growing Earth's crops in real soil, with real water, real
> power and real repairs. What works is kept. What fails is fixed. The best of it goes two ways:
> ahead, to the worlds the fleet will settle, and back home to Earth, where people build the same
> designs on the same kind of land.
>
> So your home matters. What you learn keeping it alive is not made up. The plants, the numbers and
> the skills are real, and you can use them where you really live.
>
> You are crew, and nobody aboard goes without. Help in whatever way you enjoy: grow food, build,
> fix, haul, cook, teach, explore, look after people. There is no wrong way to help.
>
> Crew live long. When you come aboard you are joined to the link, and from then on your mind runs
> on your brain and on the link together. If your body dies, you do not: you fall asleep, and you
> wake in a new body grown from the genes you were born with. You keep everything you know. You lose
> everything physical: what you carried, and anything that was added to your body, except the
> crew's standard implants, which the fleet fits in every new body.
>
> The link has an edge. Past it, carry a recorder, and go with friends.
>
> Today you arrive. A transport is bringing you in with a dozen other new crew and a hold full of
> cargo. Welcome aboard.

### 1.2 Why each line is there: the lines a later decision changed

  ([docs/mission/the_five_adversaries.md](../mission/the_five_adversaries.md)), whose closing line
  the page quotes: "Peaceful harmony is not the absence of conflict." Conflict between people is
  settled by governance (the signed votes already live, docs/FEATURES.md "Native Governance page"),
  never by weapons. What weapons are for is section 3.5.
- **Earth is healthy; we left by choice.** The older lore says the same:
  [docs/game/humanity_one.md](../game/humanity_one.md) ("The game takes place well after departure,
  the ship is established, lived-in, home") and the subtext of
  [docs/game/intro_sequence.md](../game/intro_sequence.md) ("No apocalypse backstory, no trauma
  motivation, just curiosity, ambition, and the deep human need to explore and create"). This design
  keeps that subtext and replaces that document's intro (Appendix C).
- **Between the stars, under a drive that never stops.** His 2026-09-15 words above. The spine's
  weight is the drive's thrust and the drum's is spin
  ([gravity-and-movement.md](../design/gravity-and-movement.md); the hyperboloid table there gives 1.00 g at
  the drum's flared ends).
- **No sun between the stars.** [closed-loop-test.md](../design/closed-loop-test.md) already says every ship
  farm out there is lit by lamps. The game does not meet this yet: today the ship hangs over
  Silverdale in a synchronous orbit (data/stations/home.ron:33-45) and First Street is lit through
  its glass roof (data/blueprints/ship_structure.ron, header). Where the fleet is becomes a property
  of each world (question 2), and the interior lighting that does not need the Sun is a rung
  (section 9, rung 7).
- **Real for you.** The person playing is a person on Earth. [two-realities.md](../design/two-realities.md):
  "we teach real-life skills by mirroring them in the game." The game is a door (Play); the app
  around it is the person's real life, where the real side of the same skill is tracked. (The brief
  and CLAUDE.md call this the Real/Sim toggle; two-realities.md removed the toggle on 2026-07-16.
  Appendix C.)

## 2. Coming back as yourself

### 2.1 The waking animation: why not a body made of light

- **Why not a body made of light** (D): light makes matter only in pairs of matter and antimatter,
  so a body made from light would come with an equal body of antimatter. And its energy, mc^2 for
  70 kg, is 6.3e18 J, about 1,500 megatons. That is a quarter of what building a whole ring of
  100,000 homes takes, and 520 times the charge that jumps a 10-ring train a light-year (master
  plan 3.22.8 and 3.22.7).
- **So nothing new is made up:** the light shows the link reaching you, which section 2.5's first
  item already covers. A body that grows in moments stays item 4.

### 2.2 How a player meets it: the drafts

The page as it is now: [Coming Back as Yourself](../user/story/coming_back_as_yourself.md).

Three places, in the order a new player reaches them. All words are drafts.

1. **The Arrivals desk** (section 5.4), the receptionist: "You were joined to the link when you
   boarded. From now on your mind runs on your brain and on the link together. If your body dies,
   you won't: it'll feel like falling asleep, and you'll wake in a respawner. Let's choose which
   one."
2. **The first death.** Today the death screen says "YOU DIED", the cause and a Respawn button
   (src/gui/pages/hud.rs `draw_death_screen`). Drafted for the lore: "Your body died. You did not."
   / "You are asleep on the link." / where you will wake, and in Realistic what stayed where you
   fell (the existing lines) / a button to wake.
3. **A Library page, "Coming back as yourself":**

> People have always asked the teleporter question. If a machine takes you apart here and builds a
> perfect copy over there, did you travel, or did you die while someone new woke up? The copy would
> say it was you. But your own view of the world would have ended.
>
> The fleet never does that. It never copies anyone.
>
> When you joined the link, your mind began to run in two places at once: on your brain, and on the
> link. Not a backup taken now and then: both at once, every moment, the way the two halves of your
> brain carry one person now. Children who lose half their brain to surgery grow up as themselves.
> One support was enough to carry them.
>
> So when your body dies, nothing stops. Your mind loses one support and keeps running on the other.
> It feels like the edge of sleep. The respawner grows a new body from the genes you were born with,
> your mind settles into it, and you wake in a burst of white light. You remember falling asleep.
> You remember everything.
>
> It is still you for a plain reason: you are the pattern that keeps running, not the stuff it runs
> on. The molecules in your brain are replaced again and again through your life, and you stay you.
>
> Three rules keep it honest. Your view of the world never cuts out. There are never two of you. And
> the fleet never wakes a copy: if a mind ever has no support left, that person has died, and the
> fleet will not make someone new and give them your name.
>
> That last rule is why the link's edge matters. Beyond it, your mind has only your brain, unless
> you carry a recorder.
>
> The link carries your mind. What else a person is, the fleet leaves to each person.

### 2.3 Why it is still you: the real ideas underneath

The lore is fiction (section 2.5), but the argument it makes is real philosophy and real biology,
and a teaching game should be able to show its working.

- **His teleporter question is Derek Parfit's.** *Reasons and Persons* (Oxford, 1984), chapter 10,
  "Simple Teletransportation and the Branch-Line Case": in the branch line the scanner fails, the
  original is left on Earth, fatally harmed, while a replica lives on Mars. The two cases this
  design forbids, a gap and a second, are exactly the two that make his question hard.
- **Gradual transfer.** Hans Moravec, *Mind Children* (Harvard, 1988), chapter 4: a robot surgeon
  replaces a brain neuron by neuron while the patient stays awake, so the person who gets up is the
  one who lay down. The link is the same intuition without the operation: both supports run all
  along, so there is no moment of transfer at all.
- **The ship of Theseus.** Plutarch's old question (*Life of Theseus*): a ship rebuilt plank by plank
  over the years is still the ship.
- **Matter changes, the person does not.** Brain proteins in mice last about 9 days on average:
  Price, Guan, Burlingame, Prusiner and Ghaemmaghami, "Analysis of proteome dynamics in the mouse
  brain", *PNAS* 107(32):14508-13, 2010-08-10 (1,010 proteins measured). To be exact about it: the
  cells themselves mostly last a lifetime. Neurons of the human occipital cortex are as old as the
  person (Spalding and others, "Retrospective birth dating of cells in humans", *Cell*, 2005-07-15).
  So the page says the brain's molecules are replaced, never that the brain is.
- **One support is enough.** People who had one cerebral hemisphere removed in childhood, to stop
  severe epilepsy, grow up as themselves. Kliemann and others, "Intrinsic Functional Connectivity of
  the Brain in Adults with a Single Cerebral Hemisphere", *Cell Reports* 29:2398-2407, 2019-11-19,
  scanned six such adults and found the networks within their remaining half as strongly connected
  as in people with two. The link is the made-up part; losing one support and staying yourself is not.
- **The honest caveat.** Philosophers still disagree, and Parfit himself argued that identity is not
  what matters. The game does not need to win the argument. It needs one rule a player can feel:
  the camera never cuts.

### 2.4 The rules this implies: the rows as they stood on 2026-11-02

| What | The rule | Today (code) | New |
|---|---|---|---|
| What you carried | Simplified: the fleet brings it back with you. Realistic and Hardcore: one pack where you fell, 60 minutes of play to fetch it. | Exactly this (crates/humanity-systems/src/death_pack.rs, data/world/death.ron) | the lore's words for it |
| What you wore and had equipped | Re-issued to you from the fleet's stores, as crew kit, so you never wake with nothing. | Kept on you in Realistic (death-and-your-pack.md); the operator accepted that rule | a ledger line for the re-issue; the lore's words |
| The body itself | One "body" line in the fleet ledger, Used, at a named placeholder price of 0 until body materials exist as goods (the pattern leaving-the-ship.md uses for a seat). Nobody is ever refused a body, in the red or in the black (question 8). | The ledger exists (data/ship/fleet_ledger.ron: meal, item, power) | a ledger kind `body` (and `reissue`) |
| Where you wake | Your home's respawner by default; general services with no home; any respawner you are allowed to use (section 5.6). | You stand at your own front door; a guest at the Commons (src/engine/home_plot.rs, `fps_spawn`); through the relay in a shared world (`respawn_through_relay`) | respawners as places; a chosen wake place in the save |

### 2.5 What is made up, as first written

A teaching game must never teach a fiction as fact. Four things here are made up, and the Library
should say so on one page, "What is made up in this game", in the spirit of the operator's
2026-09-18 rule about saying plainly what we will not build:

1. A mind can run on a machine as well as on a brain. Nobody knows how, or whether it can be done.
2. The link reaches further than light could carry it (section 3.1).
3. The jump, if he adopts it (question 1).
4. A respawner grows an adult body in moments. Real bodies take about two decades.

## 3. The link's range

### 3.1 Why the link has to be made up past a few thousand kilometres

("The link" is this design's working name, as in the brief. What people read is question 11,
because "link" already means a web address on the app's screens.)

One property of the jump also has to be stated, because without it no mission could stop
anywhere: **a jump ends moving with whatever it jumped to.** The fleet cruises at a few per cent of
light speed (gravity-and-movement.md: "Getting a mothership to 0.05c"), while a body out there is
nearly at rest. A craft that kept the fleet's speed could never land on anything, and could never
come home.

### 3.2 The starting range, and what lies inside it

**X = 1 light-year around each mothership to start**, his number. That is 63,241 astronomical units
(AU, the Earth-Sun distance) in every direction (computed).

What a light-year sphere between the stars holds (computed from these sources, Appendix B):
- **Small icy and rocky bodies, uncountably many.** Objects like 1I/'Oumuamua (a few hundred metres
  across) are estimated at about 0.2 per cubic AU of interstellar space: Do, Tucker and Tonry,
  "Interstellar Interlopers: Number Density and Origins of 'Oumuamua-like Objects", *ApJ Letters*,
  2018 (arXiv:1801.02821, posted January 2018); a later review quotes about 0.1. A 1-light-year sphere is
  about 1.06e15 cubic AU, so it holds on the order of 1e14 such bodies. Water, carbon and metals
  for the fleet: the everyday mission.
- **A planet, rarely.** Free-floating planets may number about 21 for every star (Sumi and others,
  "Free-floating Planet Mass Function from MOA-II 9 yr Survey toward the Galactic Bulge", *AJ* 166,
  2023), though a 2024 model predicts about 2 (arXiv:2407.05992). At an assumed 0.1 stars per cubic
  parsec near the Sun, a 1-light-year sphere holds about a hundredth of a star's share, so roughly
  one chance in four (or in forty) of a rogue planet. A planet inside the link is an event, the kind
  a server remembers.

### 3.3 The jump's reach: why not his coupling exactly

**Why not his coupling exactly (jumps end only inside the link):** then nobody can ever be beyond the
link except when a beacon fails while people are past it, or in a story place. Flying the last
stretch past the edge under a craft's own drive is not a way out either: at 0.1 g from rest, 10 days
of thrust covers 2.45 AU, a 26,000th of a light-year (computed), and on the real-time server that
is ten real days. So the coupled rule makes recorders and Hardcore nearly meaningless, which his
"How would death out there be final?" suggests he does not want. Question 4 asks.

### 3.4 Speed and defense, and the projects board

**Speed and defense are one problem.** A grain's energy grows with the square of its speed. At 0.05c
a 1 mg grain carries 1.1e8 J, about 27 kg of TNT; a 1 g pebble carries about 27 tonnes. At 0.1c the
same grains carry about 108 kg and 108 tonnes (computed, Appendix B). So "fly faster" is only safe
with "better guns", and the fleet's top safe speed should be a function of its point-defense level,
in data. Two of his wishes become one honest piece of engineering.

- Progress shows on a fleet projects board in the Concourse and on a page in the app, so it is
  reachable without entering the world (the GUI-first rule; the web mirrors it).

### 3.5 What weapons are for, in a humanity at peace (question 5)

His list includes "better guns". The recommendation: **the fleet's weapons point at things that are
not people.**
- **Dust and debris at cruise speed.** The real reason a starship needs guns (3.4). Crews man the
  point-defense turrets through a debris storm: the turret minigame already designed
  ([docs/game/turret-defense-minigame.md](../game/turret-defense-minigame.md); a `defense_turret`
  marker sits in data/machines/home.ron) becomes the fleet's, not one home's.
- **Animals and hazards on strange worlds.** Combat exists for exactly this: predators hunt the
  player and bites land as damage (CombatSystem v0.760, AISystem v0.761; tests/engine_wiring_lint.rs),
  behind the Hostile wildlife setting.
- **Tools that cut and drill.** A mining laser and a cutting torch are the same machines.
- **The unknown.** The galaxy is silent, not proven safe. The main story's destination mystery,
  Agartha, is ringed by the wreckage of others' wars (the film's canon). Preparedness without an
  enemy is the most realistic reason of all.
- **Sport, by consent.** The ship already has an Arena and an Armory (districts in
  data/blueprints/ship_structure.ron). Duels and target shooting happen there, between people who
  both chose it.

**Never people against people.** No raiders and no player war: people settle conflict by vote and by
the Accord. The turret design's "raiders" should become debris and the unknown. Consensual sport in
the Arena is the only fighting between people.

### 3.7 How range shows: the lines that named the recorder

- **The HUD.** A small link mark appears in the last tenth of the range and beyond it (strong, thin,
  none), and beyond the link it shows the recorder: who holds it, and in Hardcore the power left.
- **The death screen.** Inside the link or not, and where you will wake, or where your recorder is.

## 4. Death beyond the link

**Reworked by [respawn-and-revival.md](../design/respawn-and-revival.md) (2026-11-03), after his answer in
10.1:** the recorder below is replaced by one heavy field lifeline per team, taking every back slot;
that design's section 2.11 holds the table that replaces 4.2, and its section 3 holds Hardcore's
costs. This section stays as written until he accepts it.

### 4.1 The recorder

A recorder is a portable second support for the mind: a small hardened unit worn at the collar.
While you live it runs beside your brain as the link does. When you die beyond the link it keeps
you, dimmed. When it comes back inside the link it rejoins, a respawner grows your body, and you wake
remembering everything, the dark time included, because nothing stopped. (It takes the aviation
"black box" as a form, and only that.)

- **Where it lives.** Simplified and Realistic: crew issue. Everyone whose trip leaves the link is
  fitted with one at departure; it cannot come off out there, and it cannot fail. Hardcore: real gear
  in an equipment slot, carried by choice, which can be left behind, lost or destroyed, and which
  runs on a battery.
- **How it comes home.**
  - Simplified: by itself, in about a minute (assumption; data).
  - Realistic: the fleet's recovery run collects it from where your trip said you were going, on a
    timetable (assumption: within an hour of real time), or sooner if anyone carries it into the link.
  - Hardcore: the same run and the same carrying, but the recorder can fail. It is destroyed with
    the body by a cause that leaves nothing (a list in data: inside a star, a drive or reactor blast,
    burning up on entry, and so on); its power runs out first (assumption: 72 hours of real time); or
    it is somewhere the run cannot find, because you went off your trip's plan, and nobody who knows
    brings it.
- **While you sleep.** A dim view of what the recorder senses, faint and slow: the dark, the hum, the
  voices of whoever is near it on voice chat. You cannot act; you can sign off and the recorder
  carries on. In a solo game the wait can be slept through like a night (as leaving-the-ship.md lets
  a solo player wait out a trip); in a shared world it is real time.
- **What ends a character.** Only the mind's last support stopping, which only Hardcore allows.
- **Every number above is data**, and question 6 asks him to confirm them.

### 4.2 Every case

| | **Simplified** (the default) | **Realistic** | **Hardcore** (chosen per character at check-in) |
|---|---|---|---|
| **Inside the link** | You wake at once in your chosen respawner. Nothing is lost: the fleet brings what you carried back with you. A body line in the ledger. | You wake at once. Your backpack lies where you fell, in one pack, for 60 minutes of play; what you wore and had equipped is re-issued. A body line. | Exactly as Realistic. Inside the link Hardcore costs nothing more: the mind never stopped. |
| **Beyond the link, with a recorder** | You sleep about a minute while the recorder comes home by itself, then wake remembering everything. The pack lies where you fell (what a Realistic death costs today). A body line. | You sleep until the recorder is carried into the link: by anyone, sooner, or by the fleet's recovery run. The pack lies where you fell; what you wore is re-issued; a body line; the time asleep. | As Realistic, but the recorder can fail. Destroyed, out of power, or never found: the character ends (4.3). |
| **Beyond the link, without a recorder** | Cannot happen: everyone whose trip leaves the link is fitted with one, and it cannot come off out there. | Cannot happen, for the same reason. | The character ends at that death: the mind had one support. The departure board and the HUD say so before and while you are out there. Nothing stops you going. |
| **What a death can cost** | a little time, beyond the link | the pack, and the time asleep | everything the character was, if the last support stops |
| **What the person always keeps** | everything they know | everything they know | their account, name, look, friends and standing, even when the character ends |

This answers (d)'s open case: someone beyond the link with no recorder at all is final in Hardcore,
and in Simplified (and Realistic) cannot exist.

### 4.3 The memorial's place

- **Its memory.** If the person agreed at check-in (off by default: the safe-by-default rule), a
  memorial in the Concourse names the character, the days they lived aboard and what they built.

### 4.4 What changed from the orchestrator's answers, and why

- **Option 1 of (d) woke a copy.** (d) corrected it; this design uses the correction.
- **Realistic was left undefined.** Defined here: the recorder is crew issue and cannot fail, but
  nothing brings it home by itself; the fleet's recovery run or a friend does.
- **The no-recorder case.** Answered: final in Hardcore; impossible otherwise.

## 5. The intro, beat by beat: what the hand-made ship changed

### 5.1 The beats

| # | Beat | What the player sees and does | Underneath | About how long |
|---|---|---|---|---|
| 3 | The approach | The mothership grows from a point of light into a city. The drums turn. The drive glows far aft. The transport matches the ship's push, lines up with Hangar Bay 1 and passes in. | If loading is not done, the transport holds outside the doors: "waiting for a docking slot", which is true, since it is waiting for your world. | about 30 s |
| 4 | Docking | Clamps, the hiss of air, the door opens. | The server's welcome stands each passenger at the transport's door, in seat order. | about 10 s |
| 5 | Stepping off | The hangar, as the cargo comes out: loaders and crew moving crates away, other craft in their parking spots, people. **Full control from here: the first free minute starts as you step off.** A sign and a crew member point to Arrivals. | Cargo is drawn on your machine; the crew are the relay's ambient crew. | yours |
| 6 | The Arrivals desk | Walk up, press E: the receptionist (5.4). | The plot is claimed here, not at join. | 1 to 3 minutes, as long as you like |
| 7 | The way home | The receptionist gives the opening quest; its first step is "Go home". The HUD marks the way. The walk shows the ship's inside: the Concourse, the drum's curve, First Street. | The Travel objective with `OwnFrontDoor` exists already (docs/FEATURES.md, "The opening"). | a few minutes |
| 8 | Your door | Your home. The start's opening carries on (First Steps; the Cabin's Settling In went with the cabin on 2026-12-18) and ends, as now, at your front door looking out. | unchanged | |

### 5.2 The ride

  server's seat number decides which; solo, the front seat.
- **The craft.** A small transport with a dozen seats or more (his "a doze or more") and a cargo hold.
  It is a design file built with the same construction tools as homes and the ship, which is the
  leverage the-mothership.md names ("A bad building experience for player or dev means we don't get
  as good as looking spaceships"). Its look is our own (Appendix A).
  - *Between the stars:* the real stars as seen from the fleet's own position (the HYG catalogue in
    data/stars-map.bin, drawn by src/renderer/stars.rs; a few light-years out the near stars have
    shifted and the Sun is one bright star behind). No sun, so the mothership is lit by itself: the
    windows of homes and farms, the drum rims, the drive's glow. Other ships of the fleet far off. A
    beacon's light, where one is near.
  - *At Earth (today's code):* the ship in its synchronous orbit over Silverdale, Earth below. This
    view renders now.
- **The mothership from outside.** The hull wrap exists but is visual only and wraps the built part
  of the ship (crates/humanity-ship/src/hull.rs; docs/FEATURES.md "The Hull Wrap"). A true-scale
  exterior of a ship that is home to more than a billion people is new work (rung 6).

### 5.3 Stepping off

- **The hangar.** Hangar Bay 1 exists as a district (data/blueprints/ship_structure.ron: origin
  (200, 0, 0), 50 by 12 by 40 m, drawn with parking spots for craft by `structure::filler_parts`). New: a
  walkable bay with an Arrivals hall beside it, and a way from there to the Concourse and First
  Street. Cargo Freight is a district already (origin (-190, 0, 60)): where the crates go.

### 5.4 Check-in: the Arrivals desk

2. **A bedroom of your own.** "Everyone aboard has a room of their own." This is the reading of his
   "Start the player off with a bedroom of their own" (question 10): every start includes a bedroom
   that is yours alone, given here. A Cabin is exactly one; a Homestead has one.
3. **Where you live**, his "play style (simple home, advanced, or whatever)". The existing "Choose
   where you live" cards (src/gui/pages/where_you_live.rs, the same widget Characters and Settings >
   Gameplay use), read from data/homes/starts.ron:
   - "simple home" is the **Cabin** (one private room; free crew meals in the mess hall; nothing at
     home can break or die);
   - the **Apartment** stays greyed until the first apartment block exists, as today;
   - "advanced" is the **Homestead**, the default ("most people start here");
   - the household where a start has one (Just you, or A family of three).
   - The server claims the plot here, through the message that already lets a player choose while
     holding none (`game_choose_home`, src/relay/handlers/home_plots.rs), and no longer at join.
   - If that kind of home is full, the waiting list of ship-homes 1.5, and general services meanwhile.
4. **How hard the world pushes back:** Simplified (the default), Realistic, or Hardcore for this
   character (the rules of 4.3: leave it any time, never go back; name an heir; a memorial only if
   you say yes). Settings > Gameplay > Death keeps Simplified and Realistic; Hardcore shows there as
   a fact with its "leave Hardcore" button. For children the desk suggests the Cabin and Simplified
   as a pair, as ship-homes question 18 recommends.

### 5.5 Never checked in: general services

- **Who:** anyone who walked past the desk, and anyone whose kind of home is full (today's guest).
- **Where:** a General Services hall beside the Medical Bay (a district already, origin (200, 0,
  93)) and near Arrivals: the ship's public respawner, a barracks of bunks, the medbay. The room
  type for shared bunks already exists as "quarters" in data/rooms.ron (ship-homes 1.2 notes it).
  The bunks are beds you can sleep in; the first-hour audit found that only a bed you built works
  today (`built_uses.rs`).
- **What they can do:** everything shared (meals in the mess hall, recreation, the market, missions
  inside the link). Not building, since there is no home; not Hardcore, which is chosen at the desk.
- **If they die:** they wake at the public respawner and a bunk is theirs for the night. Never
  final, because they were linked when they boarded (4.4).
- **Reminders:** once on stepping off ("Arrivals is this way") and once after a first death ("Check
  in at Arrivals for a room of your own"). Never more.
- **Today's guest becomes this.** The guest's sentence (src/engine/home_plot.rs `guest_arrival`: "You
  cannot build, and the ship's shared places are open to you.") and the guest's respawn at the
  Commons become general services.

### 5.6 Choosing where you wake

- **Respawners are places, in data.** A respawner pod is a machine in a home design: in the
  Homestead beside the bedroom (recommended: you wake at home, where you sleep); for the Cabin block,
  one shared pod by the washroom, since a 7.5 m2 cabin has no room for one; the public pod in general
  services; later one in a planet field's shelter (leaving-the-ship.md question 8).
- **What exists.** data/rooms.ron has the room type `respawner` ("Respawn Chamber", equipment
  `respawn_pod`), used by the older layouts (data/blueprints/homestead_layout.ron,
  fibonacci_homestead.ron) and looked for by src/engine/world_load.rs for the avatar's podium. The
  shipped Homestead and Cabin have none, and today's respawn stands you at your front door (the
  Entry, data/homes/shipped/homestead.ron `spawn`). The room type's purpose reads "Molecular
  reconstruction pod for player respawn after death"; "reconstruction" reads like a copy, so its
  words should follow the lore: a pod that grows a new body for a mind that never stopped.
- **Allowed places:** your own pod; general services, always; a friend's pod if they gave you a
  permit (the certificate pattern of plot permits); a mission base's pod while you are on that
  mission.
- **The choice:** a default in the save (`wake_at`), changed at any respawner, at the desk or in
  Settings; the death screen lists the allowed places with the default first.
- **In a shared world** the server checks the choice (a permit, a place that exists) and stands you
  there through today's respawn path (`respawn_through_relay`).

### 5.8 How it fits the first ten minutes

- **The opening quests start at home today** (docs/FEATURES.md, "The opening: the first ten
  minutes"): First Steps is check your vitals, eat, plant, craft a tool, get iron ore, smelt it,
  build a storage chest, step out of your own front door. (The Cabin's Settling In, your vitals, the
  mess hall, a meal, the recreation room, home, went with the cabin start on 2026-12-18.) The intro adds one step in front, "Go home" (Travel
  to `OwnFrontDoor`, an objective kind that exists), handed over by the receptionist. Nothing else
  in them changes. The opening now begins and ends at your door: you reach it from outside, and you
  finish looking out from it.

## 7. What exists and what is new

| Piece | Exists today (where) | New in this design |
|---|---|---|
| Death, the death screen, Respawn | since v0.745: death at 0 health with a cause, "YOU DIED", a Respawn button (src/gui/pages/hud.rs `draw_death_screen`); Respawn restores health, raises vitals to at least 60, clears effects (src/lib.rs, `pending_respawn`) | the lore's words; a list of where to wake; inside or beyond the link; the dim view |
| Where you wake | your own front door (`fps_spawn`, src/engine/home_plot.rs; the shipped designs' `spawn`); a guest at the Commons; through the relay in a shared world (`respawn_through_relay`) | respawner pods as places; `wake_at` in the save; general services |
| The respawner room type | data/rooms.ron `respawner`, used by older layouts and looked for by src/engine/world_load.rs | in the shipped Homestead and the Cabin block; purpose words that follow the lore |
| The death pack | crates/humanity-systems/src/death_pack.rs, src/engine/death_pack.rs, data/world/death.ron | unchanged; also the cost of a Simplified death beyond the link |
| The death mode | Settings > Gameplay > Death, Simplified or Realistic (`death_realistic`) | Hardcore, per character, chosen at the desk, leave-only |
| Starts and "Choose where you live" | data/homes/starts.ron; crates/humanity-ship/src/starts.rs; src/gui/pages/where_you_live.rs; Characters; the relay's `assign_home` (src/relay/handlers/game_state.rs) and `game_choose_home` (src/relay/handlers/home_plots.rs) | the same cards at the desk; the plot claimed at check-in instead of at join |
| One save per world; the look crosses | src/engine/save_slot.rs (`Look`, `fresh_save`); crates/humanity-systems/src/persistence/live_save.rs (`set_aside_erased`) | save fields: checked in, `wake_at`, Hardcore, heir, a generation per person per world; the person's "arrival seen" flag |
| Guests | src/engine/home_plot.rs `guest_arrival`; respawn at the Commons | general services |
| The opening quests | data/quests/getting_started.ron (`gs_first_steps`; `gs_first_steps_cabin` went with the cabin on 2026-12-18); destinations `OwnFrontDoor` and `NearestVolume` | a "Go home" step in front |
| The onboarding tour | data/onboarding/tour.json, src/gui/first_minutes.rs | its world step ticks at docking |
| The ship's districts | Hangar Bay 1, Medical Bay, Cargo Freight, the Concourse, Transit Hub, Armory, Arena, as labelled volumes drawn with filler parts (data/blueprints/ship_structure.ron) | a walkable bay, an Arrivals hall, General Services, the way to First Street |
| Ambient crew | relay-side crew working chores at sites, with nameplates (docs/FEATURES.md, "Crew Chore AI") | the receptionist's desk; crew in the hangar |
| Mission departures | designed (ship-homes-and-logistics.md sections 3 and 5.10), not built | arrivals in the same shape |
| The fleet ledger | data/ship/fleet_ledger.ron; src/relay/handlers/fleet_ledger.rs (meal, item, power) | kinds `body` and `reissue`; contributions to fleet projects |
| Governance | live: signed proposals and votes (docs/FEATURES.md, "Native Governance page") | votes on the fleet's next upgrade |
| The galaxy and the stars | the Maps Galaxy view on the HYG catalogue (data/stars-map.bin); src/renderer/stars.rs | the fleet's position, the link's bubbles, beacons, the frontier |
| Positions between the stars | `ContainerRef::Deep` designed (cosmos-architecture.md sections 4d and 10), with no call sites (gravity-and-movement.md) | the fleet between the stars, in light-years, f64 |
| Where the ship is | a synchronous orbit over Silverdale (data/stations/home.ron:33-45); First Street lit through glass | where the fleet is, per world; light aboard that does not need the Sun |
| The ship from outside | the hull wrap, visual only (crates/humanity-ship/src/hull.rs) | a true-scale exterior for the ride |
| Combat | CombatSystem (v0.760) and AISystem (v0.761): predators, bites; the Hostile wildlife setting | point defense; the turret minigame retargeted at debris |
| The jump | none: no FTL decided 2026-09-15, reopened 2026-10-05, awaiting his answer | the jump, if adopted (question 1) |
| Body mods | none | the rule for when they exist |
| The link, beacons, recorders, the recovery run | none | all new |
| The older intro, "The Dream" | designed, never built (docs/game/intro_sequence.md) | replaced by this, if he approves (question 13) |
| Rig verbs | `{"die":...}` and `{"respawn":"1"}` (src/engine/ipc.rs) | `{"arrive":"skip"}`; verbs to stand a rig beyond the link and to switch a beacon off |

## 8. Budgets: the rows that named the recorder

|---|---|---|---|
| The ride: cabin, seats, people, window, stars, the mothership far off, the drive's glow | each player's machine | GPU 4 ms and main-thread CPU 3 ms, leaving the loading threads the rest and the frame under 8.3 ms | none during the ride; one seat answer, a few hundred bytes, per arrival |
| Recovery runs and recorder clocks | the server | nothing per frame: a sweep once a second, like ship-homes 5.10's deliveries | a row per waiting recorder; one message when it comes home or the character ends |
Everything cosmetic (the ride, the cargo, the people's idle movement, the dim view) is drawn on each
machine and never networked; only gameplay state (a seat, a plot, a wake place, a recorder's fate)
is synced, at a low rate. Rung 4's gate measures the ride's frame time while the world loads, on his
PC, with his share of it kept (no raised priorities).

## 9. The rungs as first written

Each rung is playable and is a rung of the real thing, not a throwaway (the realistic-first rule).
Rungs 1 to 7 need no FTL decision.

0. **His answers** to section 10. Gate: his review of this document.
1. **The words.** The Library pages "The Fleet", "Coming back as yourself" and "What is made up in
   this game"; glossary terms (the link or his word for it, beacon, recorder, respawner, general
   services, frontier); the respawner room type's purpose words. Gate: `node
   scripts/check-doc-links.js` at 0, the Library freshness check, the glossary and i18n tests, the
   terminology lint; he reads the pages.
2. **Respawners as places, and general services.** Pods in the shipped Homestead and the Cabin block;
   General Services (a public pod, barracks bunks you can sleep in, the medbay) in
   data/blueprints/ship_structure.ron by the Medical Bay; `wake_at` in the save; the death screen's
   list; guests wake in general services; the `body` ledger line. Gate: lib tests (a respawn lands on
   the chosen pod's floor on every storey; a guest wakes in general services; a bunk is a bed);
   `verify-copresence --plots` still passes in every order (Respawn goes through the relay); a rig
   dies with `{"die":...}`, respawns, and is judged where it stands.
3. **Arrivals and the desk.** A walkable Hangar Bay 1 with an Arrivals hall and a way to First
   Street; the desk and its panel (welcome and keys, where you live, the death mode, where you wake,
   privacy, the opening); the plot claimed at check-in; "Go home" in front of both openings; a new
   arrival who walks past the desk lives in general services. Gate: relay tests (no plot until check
   in; check-in claims one; a full kind waits); the opening tests (src/engine/crossing_tests/quests_opening.rs)
   walk both openings with the new step; the shared widget's tests; a copresence run where two
   arrivals check in, in both orders; a snapshot of the desk at 2560x1440.
4. **The ride.** The transport's design; the ride's scene and timeline; loading behind it, with the
   hold; the arrivals line and seats on the relay; docking into the hangar; the skip; the cargo, drawn
   locally. Gate: `just verify-runtime` boots and enters the world THROUGH the ride; a frame-cost run
   on the ride while loading, against section 8; a rig with scripted second players in which a dozen
   on one trip step off in seat order; the skip path; the solo path; the pilot names the world.
5. **The link, shown.** Link sources and radii in data (proposed `data/world/link.ron`), a beacon
   table on the relay (empty at first), the inside test in f64, the HUD mark, the Maps page's
   bubbles, the death screen's line. Gate: lib tests of the union of spheres in light-years, with
   points just inside and just outside the edge, and one that fails on f32 positions; a snapshot of
   the Maps page.
6. **The mothership from outside, at true scale.** A data-driven exterior of the drums, the spine
   and the drive at the size the lore states, with its levels of detail, for the ride and every
   outside view. Gate: the fidelity-expert's reference technique before the rung is fenced; visual
   sweep vantages from the transport and from First Street looking up; `just verify-runtime`; frame
   costs.
7. **Where the fleet is, per world.** "At Earth" and "Between the stars" as rows; light aboard that
   does not need the Sun; the sky drawn from the fleet's real position. The default flips to between
   the stars when this passes, if he chose it (question 2). Gate: both rows boot and enter the world;
   the planet trips of leaving-the-ship.md are offered only to a world at a planet; vantage
   screenshots of First Street and a farm under each row.
8. **Recorders and death beyond the link.** Needs a way past the link: the jump (question 1) and
   missions from the hangar. The recorder by mode; the dim view; the recovery run; Hardcore at the
   desk; ended characters held by the server, the heir, the memorial. Gate: a lib test for every cell
   of the table in 4.2 (nine); relay tests (an ended character cannot join as itself; the next arrival
   is new; the heir receives the home); rig verbs to stand beyond the link and to switch a beacon off,
   and a rig per mode.

## 10. The questions as asked

Each has a recommendation.

1. **The jump.** Adopt your 2026-10-05 proposal, scoped like this: small craft jump, the motherships
   never do and cruise between the stars under thrust (which keeps the spine's gravity of
   2026-09-15), and the fleet can live without the jump forever. Recommend yes, with the jump named
   as made up (2.5). Without it the link still works (it is made up either way), but nothing can be
   reached beyond a few days' flight, and sections 3.3, 4 and rungs 8 and 9 wait.
2. **Where is the fleet now?** Recommend: between the stars, as the story's present and your MMO
   server's, once rung 7 passes; "At Earth" stays a row that a world can choose, which is what the
   code is today and what the Silverdale trips of leaving-the-ship.md need. This also answers
   leaving-the-ship.md's question 1 ("When is now?").
   *Answered 2026-12-20 (10.5): between the stars before release, once the basics work in our own
   solar system; at v1.0, sealed in Agartha's system. Closed.*
3. **Does the link reach Earth?** If the fleet set down a beacon behind it every light-year since it
   left, Earth is inside the link: new crew can come from Earth, designs arrive at once, and a trip
   home is a chain of jumps. Recommend yes; it is the strongest tie between the fleet and Earth's
   homesteads. *Since 2026-12-20 (10.5): after the tragedy the barrier stops all transmission out,
   so this thread holds only before it.*
4. **Can a jump end beyond the link?** Recommend yes: the jump's reach and the link's range start
   equal (your 1 light-year, so nothing a new player can reach is beyond the link) and are upgraded
   separately, so a frontier can open and beacons can close it (3.3). The other way, jumps that end
   only inside the link, leaves almost no way for a death to be final.
5. **What are weapons for?** Recommend: things that are not people (dust and debris at cruise
   speed, animals and hazards on worlds, cutting and drilling, the unknown) and sport by consent in
   the Arena. No human enemies and no player war; the turret design's "raiders" become debris and the
   unknown (3.5).
6. **The recorder's numbers.** Recommend, all real time and all data: Simplified brings it home in
   about a minute; Realistic's recovery run comes within an hour; Hardcore's battery lasts 72 hours;
   and a short list of causes that destroy a Hardcore recorder with its body.
7. **Hardcore's rules.** Recommend: a character may leave Hardcore at any time and never go back;
   the heir cannot be the person's own next character; the memorial only with a yes at check-in, off
   by default.
8. **A body in the ledger.** Recommend: each new body is a Used line at a placeholder price of 0
   until body materials are goods, and re-issued clothes and gear a line beside it; nobody is ever
   refused a body, in the red or not.
9. **How long does waking take inside the link?** Recommend at once, in every mode. A death's cost is
   what it loses, never a wait for its own sake.
10. **"Start the player off with a bedroom of their own."** Read here as: every start includes a
    bedroom that is yours alone, given at the desk (the Cabin is one; the Homestead has one).
    Recommend that reading. The other reading, a bedroom aboard the transport, does not fit a small
    craft with a window seat.
11. **What do people call the link?** "Link" already means a web address on the app's screens ("One
    link a message"), and the terminology rule wants one word for one thing. Recommend "the
    lifeline" as the word people read, with "link" kept only in this design. If you prefer "the
    link", the glossary card should say it is not a web link.
12. **The gateway.** The journal's summary of your 2026-10-04 answers records one gateway per
    mothership, like a stargate, not one per player, which at first only lets players arrive.
    Recommend: the gateway is the point outside each mothership where transports come out of their
    jump; you arrive through it on the transport, not by walking through a door.
13. **The older intro.** docs/game/intro_sequence.md ("The Dream": a meteor, a dream of Earth
    destroyed, waking aboard) was never built. Recommend retiring it as the intro, keeping its
    subtext (Earth is fine; humanity left by choice), which this setting carries.

## Appendix A. The row for the flight recorder

| Battlestar Galactica | a people who come back after death, as a fact of their lives | the Cylons, their ships, their "download", every name, character, design and story. Our mechanism is the opposite of theirs in the one point that matters: it never carries a mind across to a new body, because the mind never stops where it is |
| Stargate (the journal's summary of his 2026-10-04 answers: a gateway "like a stargate") | one fixed arrival point per mothership | the ring, its look, every name |
| The aviation flight recorder | a hardened unit that survives what its carrier does not, as a form; the name "recorder" is a plain word | nothing else |

## Appendix B. Sources and computations

**Constants:** c = 299,792,458 m/s; 1 light-year = 9.4607e15 m; 1 AU = 1.495978707e11 m; 1 parsec
= 3.0857e16 m = 3.2616 light-years; 1 tonne of TNT = 4.184e9 J; g = 9.80665 m/s2.

- **A light-year in AU:** 9.4607e15 / 1.4960e11 = 63,241 AU.
- **A 1-light-year sphere:** (4/3) pi (63,241)^3 = 1.059e15 cubic AU.
- **Small bodies in it:** at 0.1 to 0.2 per cubic AU (Do, Tucker and Tonry, 2018; the later review's
  0.1), 1.06e14 to 2.12e14.
- **Rogue planets in it:** an assumed 0.1 stars per cubic parsec is 0.1 / 3.2616^3 = 2.88e-3 stars
  per cubic light-year; the sphere's 4.19 cubic light-years hold 0.0121 stars' worth; at 21 planets
  per star (Sumi and others, 2023) that is 0.25, at 2 per star (arXiv:2407.05992) 0.024.
- **A grain at cruise speed:** kinetic energy (gamma - 1) m c^2. At 0.05c (gamma = 1.00125): 1 mg,
  1.13e8 J = 27 kg TNT; 1 g, 1.13e11 J = 26.9 t. At 0.1c (gamma = 1.00504): 1 mg, 4.53e8 J = 108 kg;
  1 g, 4.53e11 J = 108 t.
- **A light-speed link:** in 10 ms light covers 2,998 km; the Moon at 384,400 km is 1.28
  light-seconds away.
- **Flying past the edge:** from rest at 0.1 g for 10 days, s = (1/2) a t^2 = 0.5 x 0.981 x
  (864,000 s)^2 = 3.66e11 m = 2.45 AU, which is 1/25,847 of a light-year.

**Sources** (each with its own date): Parfit, *Reasons and Persons*, Oxford, 1984; Moravec, *Mind
Children*, Harvard University Press, 1988; Plutarch, *Life of Theseus*; Price and others, *PNAS*
107(32):14508-13, 2010-08-10; Spalding and others, *Cell* 122(1), 2005-07-15 (PubMed 16009139);
Kliemann and others, *Cell Reports* 29:2398-2407, 2019-11-19 (doi:10.1016/j.celrep.2019.10.067);
Do, Tucker and Tonry, arXiv:1801.02821, 2018-01; Sumi and others, *AJ* 166, 2023
(doi:10.3847/1538-3881/ace688); arXiv:2407.05992, 2024-07. Read 2026-11-02 through search summaries
of the papers and their abstracts, not the full texts; a build that quotes a number from them should
check the paper itself.

## Appendix C. Stale or conflicting items found while writing this

1. **CLAUDE.md's "Real/Sim toggle" section** describes a toggle that
   [two-realities.md](../design/two-realities.md) says was removed on 2026-07-16 ("do NOT bring it back"); the
   two realities are separated by navigation. engagement-modes.md, quest-chains.md and
   app-bottom-strip.md also still speak of a toggle. For the handbook's keeper and a doc-truth pass.
2. **docs/game/intro_sequence.md** ("The Dream") is replaced by this design if he approves (question
   13); it now carries a pointer here.
3. **docs/game/humanity_one.md's scale** (a 500 km ship for 10 billion) and
   [habitat-generation.md](../design/habitat-generation.md)'s first drum (250 m by 2 km, about 780 acres)
   describe very different ships. Rung 6 must pick the exterior's real size.
4. **leaving-the-ship.md question 1** ("When is now?") is the same question as question 2 here.
5. **closed-loop-test.md's "There is no mine between the stars"** stays true without the jump and
   stops being true with it (3.2).
6. **docs/game/turret-defense-minigame.md's "raiders"** are human enemies, which a humanity at peace
   does not have (3.5).
7. **data/rooms.ron's respawner purpose**, "Molecular reconstruction pod", reads as a copy (5.6).
8. **game-modes.md section E** says "Health hits 0 and nothing happens today"; death has been real
   since v0.745 and has costs by mode since 2026-10-04.
9. **docs/FEATURES.md, "Where you live"**, cited the old `src/persistence/live_save.rs`; since the crate
   split the file is crates/humanity-systems/src/persistence/live_save.rs.
10. **data/world/spawn.ron** is still read by nothing (embedded only,
    crates/humanity-core/src/embedded_data.rs), as the first-hour audit found.
11. **"Relay" for the range extenders.** The orchestrator's (b) and (d) said "the fleet's relays";
    this design says beacons, because the relay is the server program (3.6).
12. **gravity-and-movement.md's "Decision: torch-ship brachistochrone, no FTL"** still stands while
    his FTL proposal waits. The jump of question 1 is for small craft only, which keeps that
    section's reasoning about gravity whole: the motherships never coast.

## 10.5 His main story arc: the fleet trapped in Agartha's system (years old; restated 2026-12-20, open)

**The story is his, and years old.** The first version of this section (2026-12-20, ed1b2f763)
wrote it up as new and asked questions its sources already answer. His words on that: "That's
peculiar, I thought we had the lore transferred from the old website. That story has been around
for years, I'm not sure why you lost it." The lore was in the repo all along. Search for the
canon before writing any story as new.

### 10.5.3 What his words add to the canon: two lines since settled

  - So the barrier is gentle going in and deadly going out (question 2 below).
  - Its size is open (question 1 below).

### 10.5.4 What a player carries between servers, while it was open

- **Open: what a player carries between servers.** Today each server keeps its own save for you,
  held on your device, and only your name and look cross over (characters-and-servers.md,
  per-server saves). A shared planet cannot trust a backpack held by a client that may be
  modified. The proposal follows the certificate pattern (client-held, statelessly verified):
  - *Answered the same day* (10.5.6, question 5): his dual net, with transfers signed between the
    closed-net servers of our network.

### 10.5.5 Open on 2026-12-20 (all five answered the same day: 10.5.6)

1. **The planet's size.** Canon has 2.0 times Earth's radius, 4 times its mass, 1 g. His "Maybe
   1.5x Earth and like 3-5x Earth" reads two ways:

   | Reading | Radius | Mass | Surface gravity | Escape speed | Density |
   |---|---|---|---|---|---|
   | Canon (artificial-planet.md) | 2.0x Earth's | 4x | 1.00 g | 15.8 km/s | 0.50x Earth's |
   | (a) 1.5x radius, 3x mass | 1.5x | 3x | 1.33 g | 15.8 km/s | 0.89x |
   | (a) 1.5x radius, 4x mass | 1.5x | 4x | 1.78 g | 18.3 km/s | 1.19x |
   | (a) 1.5x radius, 5x mass | 1.5x | 5x | 2.22 g | 20.4 km/s | 1.48x |
   | (b) 1.5x mass, 3x radius | 3x | 1.5x | 0.17 g | 7.9 km/s | 0.06x |
   | (b) 1.5x mass, 3x to 5x the surface | 1.73x to 2.24x | 1.5x | 0.50 to 0.30 g | 10.4 to 9.2 km/s | 0.29x to 0.13x |

   Gravity goes as mass over radius squared (g = GM/R2), escape speed as the square root of mass
   over radius, from Earth's 11.2 km/s. Reading (a) gives a heavier body and a harder climb to
   orbit, and its realistic and simplified modes need tuning for both. It also loses the canon's
   clue that the world was made, since 0.89 to 1.48 times Earth's density is what a rocky world
   can have. Reading (b) keeps the clue, more strongly. Asked of him in one line: which he means.
2. **The barrier, both ways.** Going in, it caught the fleet gently. Going out, a ship too fast
   explodes. Is it meant to be merciful one way only, a trap that lets in and never out?
3. **Jumps inside the bubble.** Do the fleet's jumps work between places inside the system, or
   does the shield stop them there too, leaving only flight?
4. **A player who starts after the tragedy.** He wants every new player to arrive on the
   mothership first. With the system sealed, does their transport come in through the barrier
   (which lets ships in, as it let the fleet in), or do they start aboard?
5. **What crosses between servers** (10.5.4): the manifests proposed there, or another way.

### 10.5.6 The planet's size: the three widths side by side

1. **The planet's size.** To the orchestrator's one-line question: "I meant like 1.5x gravity with
   3-5x size. Since it's manufactured we could have it be kind of hollow. I'm not sure, I want it
   to be unique, not just a standard planet." And to reading (b): "Maybe more like this? Larger
   but, some how lighter. I'm not sure on the exact values. What do you think?"

   Read as: 3 to 5 times Earth's width, 1.5 g at the surface, and light for its size because it is
   hollow. With the gravity fixed, the mass is 1.5 times the width squared, in Earth's units:

   | Width | Mass | Density | Surface | Speed for a low orbit | Escape speed | Its shell, if as dense as steel |
   |---|---|---|---|---|---|---|
   | 3x Earth's | 13.5 Earths | 0.50x Earth's | 9 Earths | 16.8 km/s | 23.7 km/s | 2,560 km thick, 65% of it hollow |
   | 4x Earth's | 24 Earths | 0.37x Earth's | 16 Earths | 19.4 km/s | 27.4 km/s | 2,470 km thick, 74% hollow |
   | 5x Earth's | 37.5 Earths | 0.30x Earth's | 25 Earths | 21.6 km/s | 30.6 km/s | 2,410 km thick, 79% hollow |

   Earth's are 7.9 and 11.2 km/s. (Computed: g = GM/R2, a low orbit's speed sqrt(gR), escape
   speed sqrt(2) times that. A shell as dense as rock, 3,000 kg/m3, would be 7,500 to 10,800 km
   thick and 8 to 45% hollow.)

   - **Leaving is the ordeal.** A low orbit at 4 widths needs 19.4 km/s, 2.5 times Earth's.
     - A hydrogen-oxygen rocket (about 4.4 km/s of exhaust) would have to weigh about 140 times
       what reaches orbit, against about 8 from Earth. At 3 widths it would be 80 times; at 5
       widths, 240. (J: 2.5 km/s lost to gravity and air on the way up.)
     - So nothing climbs out on a chemical rocket. The landers are the fleet's own high-thrust
       craft, and a launch track up the volcano is a late goal for the colony.
   - **The horizon.** At 4 widths a standing person sees 9.3 km, against Earth's 4.7, where the
     storm lets them see at all.
   - *Recommendation (the orchestrator's, checked here):* **4 widths, 1.5 g, a hollow shell.**
     - It is the middle of his range.
     - 16 Earths of surface is room for an MMO.
     - Neptune's width with a desert on it reads as made at a glance.
     - 3 widths only keeps the canon's density. 5 widths makes the climb out harder still (a
       rocket of 240 times its payload against 140) for half again the surface.
     - Recorded in [artificial-planet.md](../design/artificial-planet.md) as a proposal, not decided, since
       he said "I'm not sure on the exact values". *Decided the same day* (10.5.9): 4 widths.

### 10.5.7 Open on 2026-12-20 (questions 2 and 3 answered the same day: 10.5.8)

1. **The planet's exact values.** Proposed: 4 widths, 1.5 g, a hollow shell (10.5.6). He said "I'm
   not sure on the exact values".
2. **Jumps and the descent.** *Recommendation:* jumps end in space outside the debris shells, and
   the way down through the shells and the storm is always flown. That keeps the arrival an ordeal,
   and gives the descent the time the hand-off between servers needs (10.5.4).
3. **Which servers are "in our network".** *Recommendation:* the closed-net servers whose
   operators both opt in to trust each other's transfers, as both opt in to a federated room today
   ([federation-ux.md](../design/federation-ux.md)), with ours as the first.

### 10.5.8 The planet's values, while they were open

1. **The planet's exact values.** Still open: he has not chosen from 10.5.6's three widths.

#### 10.5.8.1 The gravity limit: the three values weighed

- **What each value means.** The distance from each body's centre within which no jump may end,
  with the height above its surface in brackets:

  | Body | Surface pull | Limit 0.1 m/s2 | Limit 1 m/s2 | Limit 3 m/s2 |
  |---|---|---|---|---|
  | Earth | 9.8 m/s2 | 63,100 km (56,800 up) | 20,000 km (13,600 up) | 11,500 km (5,200 up) |
  | The Moon | 1.6 m/s2 | 7,000 km (5,300 up) | 2,200 km (480 up) | none: weaker than the limit at its surface |
  | Agartha, 4 widths, 1.5 g (10.5.6) | 14.7 m/s2 | 309,000 km (284,000 up) | 97,800 km (72,300 up) | 56,500 km (31,000 up) |
  | A star like the Sun (Agartha's star is not designed yet) | 274 m/s2 | 36 million km (0.24 AU) | 11.5 million km (0.077 AU) | 6.7 million km (0.044 AU) |
  | Ceres, the largest asteroid | 0.28 m/s2 | 790 km (320 up) | none | none |
  | A mothership, 0.82 Gt | 0.00001 m/s2 | none | none | none |

  At 1.5 g, Agartha's sphere is always the same number of its own widths across, whichever width
  he picks: 3.8 times its radius at 1 m/s2. A mothership holding a one-day orbit feels Earth's
  pull at 0.22 m/s2 and Agartha's at 0.64 (4 widths; 0.53 to 0.75 at 3 to 5 widths). Computed from
  GM/r2; Ceres's figures are approximate.

  - At 0.1 m/s2 no jump could leave a one-day orbit, and the Agartha descent would start
    284,000 km up. At 3 m/s2 the Moon would have no flown approach at all.
