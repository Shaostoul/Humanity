# The game's setting and its intro: why the fleet is between the stars, and how you arrive

<!-- planned files: data/senses/implants.ron data/fleet/upgrades.ron data/ship/arrivals.ron data/world/link.ron data/jump.ron -->

**Status (2026-12-22):** the setting is decided, the main story arc included (10.5). Rungs 1 and 2 of
section 9 are built (2026-11-21): the Library shelf "The Game's Story", respawners as places, General
Services, a chosen place to wake, and the ledger's line for a new body. The rest is not built: the
ride, the Arrivals desk, the edge of the link, beacons, and the fleet's upgrades.

**Code:** `crates/humanity-ship/src/respawners.rs` (where a person may wake), `src/engine/wake.rs`
and `src/gui/wake_view.rs` (the death screen's list, and E at a pod), `src/engine/home_plot.rs`
(guests, and respawn in a shared world), `src/relay/handlers/game_state.rs` and
`src/relay/handlers/fleet_ledger.rs` (the server's half).
**Data:** `data/homes/starts.ron`, `data/ship/shared_places.ron` (General Services),
`data/ship/fleet_ledger.ron`, `data/quests/getting_started.ron`, `data/planets/agartha.ron`.
**The pages a player reads:** [The Fleet](../user/story/the_fleet.md),
[Coming Back as Yourself](../user/story/coming_back_as_yourself.md) and
[What Is Made Up in This Game](../user/story/what_is_made_up_in_this_game.md).

**Its neighbours:**
- [intro-departure.md](intro-departure.md) is the opening before the arrival: watching the strike
  from Mount Rainier, then the climb to orbit and the gate. It ends in beat 1 of section 5 here. The
  two stay two documents: both number their sections from 1, code and data cite those numbers, and
  they overlap only where one hands over to the other.
- [respawn-and-revival.md](respawn-and-revival.md): dying beyond the link, and what Hardcore costs.
- [forward-operating-base.md](forward-operating-base.md) and
  [artificial-planet.md](artificial-planet.md): the base and the planet of the main story arc.
- [alien-invasions.md](alien-invasions.md): the beings that attack, and the drills that prepare for
  them.

**The record:** the plan as first written, the draft pages, the orchestrator's first answers, the
real ideas behind "it is still you" with their sources, the recorder that the field lifeline
replaced, the questions as asked, the widths the planet might have had, and the sums are word for
word in [the record](../history/2026-11-game-setting-and-intro.md), under the section numbers used
here.

**Checked against the code 2026-12-22**, when this document was split from its record. Corrected:
- the ship is generated since 2026-12-18, so the districts this design built on (Hangar Bay 1,
  Medical Bay, Cargo Freight, the Concourse, the Arena, the Armory, First Street) do not exist, and
  neither does the hull wrap (3.4, 3.5, 4.3, 5.1 to 5.3, 7);
- there is one start, the Homestead for one person; the Cabin and the Apartment are gone (5.4);
- the respawner stands in the home's warm greenhouse, not beside a bedroom, and General Services is
  its own place halfway along the ring (2.4, 5.5, 5.6);
- death has three levels, Off, Simplified and Realistic (2.4, 5.4);
- the death screen, the list of places to wake and the ledger's body line exist (2.2, 2.4, 7);
- the desk would step in front of one opening, not two (5.8);
- the motherships cross by a jump (since 2026-12-22 made by their discs, in several hops with stops
  between the stars, 10.1) and push only to manoeuvre, so there is no drive glow on the
  approach (0, 1.2, 3.1, 5.1).

**Whose words are whose.** The operator decides. His words are quoted exactly, with their date. A
recommendation is the author's (an agent's) unless it is marked as the orchestrator's. "Computed"
means arithmetic, worked in the record's Appendix B; "Assumption" and (J) mark a number of ours that
data or a measurement should replace. Words people read come from `data/i18n/en.json` by key when
built.

---

## 0. In short

- **The setting.** Centuries from now humanity is one people, at peace. Earth is healthy; nobody had
  to leave. The fleet left by choice, to see what is out there and to learn to live well anywhere.
  Every home aboard is a working Earth homestead: Earth's weight at the drum's rim, Earth's day,
  Earth's crops in real soil. That makes the fleet the largest experiment in living well people have
  ever run, and the best designs go two ways: ahead to the worlds the fleet will settle, and home to
  Earth. That is the tie the operator asked for between interstellar space and "designing the best
  Earth homesteads possible" (section 1).
- **People do not fight people.** Humanity is united in peaceful harmony. The only fighting between
  people is sport in the Arena and drills. Whatever attacks the fleet is not human (3.5).
- **Coming back as yourself: one mind on two supports, never copied.** Three rules a player can feel:
  the first-person feed never cuts (death dims it, and you wake in a burst of white light); there are
  never two of you; the fleet never wakes a copy. The third rule is what makes a final death possible
  without banning anyone (section 2).
- **The link has an edge:** 1 light-year around each mothership to start, the operator's number.
  People read "the lifeline" for it. The jump reaches 1 light-year to start too, so at first nothing
  a new player can reach is beyond the link. The fleet's upgrades are four separate lines (link range,
  jump reach, cruise speed, point defense), chosen by the crew's vote and built from their
  contributions. When the jump reach grows past the link, the band between them is the frontier, and
  beacons that players build pull the link out into it (section 3).
- **Beyond the link, a team carries the lifeline with it:** one heavy machine, worn like a backpack.
  Nobody is banned for dying: a Hardcore character can end, the person never does, and they arrive
  again as a new crew member on the next transport (section 4).
- **The intro:** a ride in a transport's window seat with other arrivals and a hold of cargo, the ship
  loading behind the view; stepping off into the hangar as the cargo comes out; the Arrivals desk
  (where you live, how hard the world pushes back, where you wake); General Services for anyone who
  walks past the desk; the walk home into the opening quests that already exist. Skippable after the
  first time (section 5).
- **Multiplayer:** the ride is client-local. The server holds only a seat on a scheduled trip, a
  few hundred bytes per arrival and nothing per frame; the same shape serves a dozen friends, an MMO
  and a solo game (section 6).
- **His main story arc** (years old; restated and decided 2026-12-20): at v1.0 the fleet is caught by
  the cloaked barrier round Agartha's manufactured system and sealed in; players land on the
  storm-bound desert planet, four times Earth's width at 1.5 g and hollow, and build a colony in a
  lava tube, the base whose barracks is where they wake, and look for the way out (10.5).

## 0.1 The operator's words (quoted exactly)

**(a) The question, 2026-11-02:**

> I feel like we need to work on an intro for the game. So people understand the setting of the game being set in interstellar space a lot of the time. And how that ties into designing the best Earth homesteads possible. Remember we're going from the approach Humanity is united in peaceful harmony. Players are the individual crew members of the fleet. They live their immortal lives, Contribute to the fleet in whatever way they enjoy/can. Essentially resurrect like the Cylons from Battlestar Galactica. They maintain all of their knowledge but, lost everything physical, including any body mods/changes. I haven't figured out how we justify the respawning mechanic yet. Theoretically there's the soul, mind, and body. Then people talk about source energy. I'm just not sure how to justify that the person that resurrects is actually the person that died on a game mission. It's the teleportation paradox. Is the person that goes through the teleport still you? Yes, it can be a perfect replica but, did you (well me since I'm human) cease to exist. Like does the first person camera feed ends for me permanently. Any ideas how we could justify resurrecting people that remain themselves?

**(c) His reply to the orchestrator's line about range, the same day:**

> I guess that's a feature we could add. The motherships broadcast X range from the ship meaning we could only jump 1 light year out or something like that. The players could upgrade the fleet to jump further, fly faster, have better guns, etc. How would death out there be final? How would we enforce that? The player still wants to play on the server. Do we really want to ban people? What are our other options?

**(e) His intro, the same day:**

> The intro of Half-Life 1 has really stuck with me but, I wanted to take it to the next level. I was thinking the intro could actually be arriving as a new crew member to the main colony ship. They could be sitting at a window seat or like a front passenger seat is it's a small spacecraft like the Star Trek runabout ships. Flying in from space on a transport spacecraft with other people and cargo. Exiting the craft they see the cargo being unloaded and what not. A single cargo ship could hold as many players as we want, like a doze or more so that many people can join a new server at once without spawning 12 transport ships Start the player off with a bedroom of their own. Then upon leaving the ship they check in with admin guy like a receptionist and choose their play style (simple home, advanced, or whatever). If they never check in and something happens to them they go to general services like a barracks and medbay. With a proper home players could respawn at their home or choose where they want to respawn.

The orchestrator's answers to these, (b), (d) and its notes on (e), are in the record. What this
design kept of them is in 2.1 (from (b)), 4.3 (from (d)) and section 5.

**His earlier decisions this builds on:**

- **The fleet's usual state, 2026-09-15** ([gravity-and-movement.md](gravity-and-movement.md)): "The
  most common state of the fleet is going to be in the perpetually forward motion going between stars
  so it makes sense the spine has gravity." *Changed 2026-11-07:* the cruise is a jump with no thrust
  (10.1). *Since 2026-12-22* it is several hops, made by the ships' discs, with stops between the stars
  to gather material and recharge (10.1).
- **Faster than light, 2026-10-05** (the same document): "What
  do you think about having FTL but, designing the ships to survive indefinitely in case the FTL
  engines become permanently unavailable? Y'know, just incase the apocalypse happens... again." He
  agreed to the jump on 2026-11-03 (10.1), which replaced "no FTL" of 2026-09-15.
- **The mothership, 2026-09-19** ([the-mothership.md](the-mothership.md)): "the homeship is meant to be
  premade. Kind of like a giant flying lived in city", and "The player just happens to be one of the
  crew members."
- **The starts, 2026-10-03** ([ship-homes-and-logistics.md](ship-homes-and-logistics.md) section 1):
  "the default full homestead with everything". Today there is one start, the Homestead, for one
  person on one plot (5.4).
- **Arriving on a server, 2026-10-04** (docs/history/journal-archive-2026-10.md, the answers to
  ship-homes section 9): a server home is fresh; one mothership gateway, which at first only lets
  players arrive; and, quoted, "only their appearance is kept. Any upgrades, cybernetics, genetic
  modifications, etc. would be removed upon entering the server world so they're fresh."
- **Real time, 2026-10-04** ([first-hour-audit-2026-10-04.md](first-hour-audit-2026-10-04.md)): "For
  normal mode, especially for my MMO server, let's have everything be real time, not the 72x."
- **Death by mode, 2026-10-04** ([death-and-your-pack.md](death-and-your-pack.md)): Simplified loses
  nothing; in Realistic "your carried items would stay where you fell for a while, to go back for."
- **The fleet's stores, 2026-10-04** (data/ship/fleet_ledger.ron): "we'll say the fleet has unlimited
  of everything and just track what they player uses and contributes."
- **The two realities, 2026-07-16** ([two-realities.md](two-realities.md)): the app is your real life,
  and the game is a door you walk through (Play), not a toggle.
- **A dozen at least, 2026-09-15** ([game-modes.md](game-modes.md) F): "whatever co-op game mode we
  make has to support at least a dozen."

---

## 1. The setting

### 1.1 The page a new player reads

The page is [The Fleet](../user/story/the_fleet.md), on the Library's shelf "The Game's Story". It is
the setting in the words a player meets, so a change to the setting is a change to that page first.
Its first draft is in the record. Three things in the draft changed before or after it was built, and
the page has them right:

- the drives no longer push the fleet "forward day and night": a mothership crosses in a jump, and
  nothing pushes on it while it travels (his 2026-11-07 answer, 10.1);
- "the link" is "the lifeline" to a reader (10.1, question 11);
- past the edge you take a field lifeline, not "a recorder" (10.1, section 4).

One line of the draft waits for its thing to exist, so the page does not say it yet: "except the
crew's standard implants, which the fleet fits in every new body" (2.4).

### 1.2 Why each line is there (for whoever builds it)

- **One people, at peace.** (a): "Humanity is united in peaceful harmony". The five things that were
  ended are the project's own five adversaries, defined as structures, not people
  ([docs/mission/the_five_adversaries.md](../mission/the_five_adversaries.md)), whose closing line
  the page quotes: "Peaceful harmony is not the absence of conflict." Conflict between people is
  settled by governance (the signed votes already live, docs/FEATURES.md "Native Votes page"),
  never by weapons. What weapons are for is section 3.5.
- **Earth is healthy; we left by choice.** The older lore says the same:
  [docs/game/humanity_one.md](../game/humanity_one.md) ("The game takes place well after departure,
  the ship is established, lived-in, home") and the subtext of
  [docs/game/intro_sequence.md](../game/intro_sequence.md) ("No apocalypse backstory, no trauma
  motivation, just curiosity, ambition, and the deep human need to explore and create"). This design
  keeps that subtext.
- **Between the stars, by jumps, with stops on the way** (decided 2026-12-22, 10.1). Weight in a home is the drum's spin
  ([gravity-and-movement.md](gravity-and-movement.md)). The drives push only for manoeuvring, so the
  spine is weightless on the way ([mothership-master-plan.md](mothership-master-plan.md) 3.14).
- **No sun between the stars.** [closed-loop-test.md](closed-loop-test.md) already says every ship
  farm out there is lit by lamps. The ship has its own light since 2026-12-18, one shared day for
  every home on its ring (`data/ship/sunline.ron`). The game's place does not meet the story yet:
  today the ship hangs over Silverdale in a synchronous orbit (`data/stations/home.ron`). Where the
  fleet is becomes a property of each world (question 2; section 9, rung 7).
- **The experiment, and the two directions.** This is the tie (a) asked for. "Ahead" is the fleet's
  purpose. "Home" is honest either way: if the link reaches Earth through the beacons the fleet left
  behind it (question 3), designs arrive at once; if not, they travel at light speed and arrive years
  later, as signed bundles ([interplanetary.md](interplanetary.md)). Either way the page's sentence
  stays true.
- **Real for you.** The person playing is a person on Earth. [two-realities.md](two-realities.md):
  "we teach real-life skills by mirroring them in the game." The game is a door (Play); the app
  around it is the person's real life, where the real side of the same skill is tracked. There is no
  Real/Sim toggle (removed 2026-07-16).
- **Crew, and nobody goes without.** (a): "Contribute to the fleet in whatever way they enjoy/can."
  the-mothership.md: the ship runs without any one player. The fleet ledger counts what each person
  used and gave without ever refusing anyone (data/ship/fleet_ledger.ron); a new body is one more
  line in it (section 2.4).
- **The link and its edge.** Sections 2 to 4.
- **The film's canon.** The festival film's script
  ([docs/outreach/film/intro-film-script.md](../outreach/film/intro-film-script.md), v2 of
  2026-08-15) proposes story canon for a game story bible: humanity unified before going
  interstellar; the First Fleet; the expansion loop "arrive at a system, establish a permanent
  colony, light its beacon, reach for the next system"; and the main story arc's destination
  mystery, the artificial world Agartha ([artificial-planet.md](artificial-planet.md)). His Project
  Universe site told the same arc years before (10.5 gathers the canon and his answers of
  2026-12-20). This setting agrees with all of it and borrows the film's beacon for the thing
  players build to extend the link (section 3.6). It decides nothing about the arc. It does give
  the arc one useful fact: the real danger of any story lives beyond the link, where death can be
  final.
- **The soul.** (a) names soul, mind, body and source energy. The page explains only the mind's
  running and says nothing about the soul. Recommended for the Library page, a draft line: "The link
  carries your mind. What else a person is, the fleet leaves to each person." A game for billions of
  people should not claim to settle that question, and nothing in the mechanics needs it to.

---

## 2. Coming back as yourself

### 2.1 The rule: one mind on two supports, never copied

The orchestrator's answer (b), adopted whole. From the moment a person comes aboard, their mind runs
on their brain AND on the link at the same time, every moment. It is not a backup taken now and
then. When the body dies the mind loses one support and keeps running on the other; a respawner
grows a new body; the mind settles into it; the person wakes.

Three rules make it something a player can feel, and each is a rule the code can hold:

1. **Never a gap.** The first-person feed never ends. At death it dims, like the edge of sleep, and
   on waking it comes back as a burst of white light (the waking animation, below). That is the direct answer to his "does the first person camera feed
   ends for me permanently": no, because nothing stopped.
2. **Never two.** A new body is grown only after the old one has died, and only one body carries a
   mind at a time. Nothing in the game makes a second of you.
3. **Never a copy.** The fleet never starts a mind from a stored state. When a person leaves the
   link's reach, the link lets go of them and keeps nothing it could wake. If a mind ever has no
   support left, that person has died, and waking a stored copy would be making someone new and
   giving them a dead person's name. The fleet does not do it.

**The operator, 2026-12-19**, in a question about radiation (master plan, question 31): "We'll say
our specific DNA acts as the antenna for our soul. Only the most recent body can be active so only
one version of ourselves can be alive. I'm not sure what the animation for resurrection should be
yet." How it fits (a proposal, not decided): it is why the respawner grows the new body from the
genes a person was born with, and it is rule 2 in his words, only the most recent body active. The
link stays what carries a person aboard, so its reach and the field lifeline are unchanged; the
DNA is what the link reaches, so a body not grown from your genes cannot carry you. Because the
respawner works from the genes you were born with, not the dead body's damaged copy, no radiation
damage carries over to the new body. The pages keep this design's word, "mind" (the operator,
2026-12-19: "we can keep mind for now.").

**The waking animation**, his idea the same day: "What if we're an explosion of light? Instead of
being printed we burst into existence?" **DECIDED 2026-12-19**, read this way ("Yes, adopt it"):
the light is the mind arriving, not the body being made.
- **What the player sees:** the respawner grows the body out of sight. When the link catches the
  new body's genes, the feed that dimmed at death (rule 1) comes back as a burst of white light
  that clears into the room. Nobody watches a body being printed; you burst back into being.
- **What others see:** the respawner flares, and the person stands at its door (where the game
  wakes you today). In a home or general
  services that flare is how people know someone has come back.
- **Not a body made of light:** light makes matter only in pairs of matter and antimatter, and the
  energy would be about 1,500 megatons a body (worked in the record). So nothing new is made up: the
  light shows the link reaching you, which section 2.5's first item already covers. A body that grows
  in moments stays item 4.
- **Flashes:** one burst a respawn stays under the usual limit of three flashes a second. Even so,
  it gets a softer setting for people sensitive to bright flashes.
- **How it is built** (checked against the code 2026-12-25):
  - *At death* the picture dims over a second and a half to about a fifth of its light and stays so, never black; the
    shade behind the death card comes in with it. `data/effects/asleep.ron`, started by the group `you` in
    `data/effects_when.ron` for as long as you are dead (`src/engine/effects.rs`, `lasting`).
  - *On waking* white lies over the whole picture and clears in 1.6 s, with a ball and a column of light, sparkle, a lamp
    and a sound: `data/effects/awakening.ron`. How white, and how dim before, are the looks `waking` and `asleep` under
    `moments` in `data/looks.ron` (`veil` is how much white). Save any of the three files and the game has it at once.
  - *Others near by* see the same ball and column at the person who woke, and their own picture stays as it is, however
    close they stand (`own: true` on the file's look). Nothing new is sent:
    the message that somebody joined, which the server sends to whoever has them in view, says `woke` when it was after a
    death (`src/relay/handlers/msg_handlers.rs`, `src/net/sync.rs`). Somebody you blocked shows no light.
  - *Soften flashes* (Settings, Basics; off at first), or Reduce motion: no burst. The picture comes back from the dim in 2.4 s
    and the light swells once, gently. The same switch calms lightning and every other effect, and lets one flash a second
    through instead of two.

The teleporter's problem is a feed that ends here while another begins there. Under these rules no
feed ever begins, because none ever ended. And rule 3 is what makes a final death possible
without any ban (section 4.3): there is nothing to restore.

### 2.2 How a player meets it

Three places, in the order a new player reaches them.

1. **The Arrivals desk** (section 5.4, not built), the receptionist, a draft: "You were joined to the
   link when you boarded. From now on your mind runs on your brain and on the link together. If your
   body dies, you won't: it'll feel like falling asleep, and you'll wake in a respawner. Let's choose
   which one."
2. **The first death** (built, `src/gui/pages/hud.rs` `draw_death_screen`): "Your body died. You did
   not.", asleep on the lifeline, and the places you may wake, your usual place first. In Realistic it
   also says what stayed where you fell.
3. **The Library page** (built): [Coming Back as Yourself](../user/story/coming_back_as_yourself.md).

### 2.3 Why it is still you: the real ideas underneath

The lore is fiction (section 2.5), but the argument it makes is real philosophy and real biology,
and a teaching game should be able to show its working. The Library page gives it in short; the
record gives it in full with every source. What a writer must keep to:

- **The two cases this design forbids, a gap and a second, are exactly the two that make his teleporter
  question hard** (Derek Parfit, *Reasons and Persons*, 1984). Both supports run all along, so there is
  no moment of transfer at all.
- **Say the brain's molecules are replaced, never that the brain is.** Brain proteins in mice last
  about 9 days on average (Price and others, *PNAS*, 2010); most of the cells last a lifetime.
- **One support is enough** is real: adults who had one half of their brain removed as children grow up
  as themselves (Kliemann and others, *Cell Reports*, 2019). The link is the made-up part.
- **Philosophers still disagree**, and the game does not need to win the argument. It needs one rule a
  player can feel: the camera never cuts.

### 2.4 The rules this implies

| What | The rule | Today (code) | Still to build |
|---|---|---|---|
| Knowledge: skills, quests, recipes, what was learned | Kept: it is the mind. | Kept through death (death-and-your-pack.md, "What is kept") | nothing |
| What you carried | Simplified: the fleet brings it back with you. Realistic and Hardcore: one pack where you fell, 60 minutes of play to fetch it. | Exactly this for Simplified and Realistic (crates/humanity-systems/src/death_pack.rs, data/world/death.ron). A third level, Off, means you cannot die: health stops at 1 | Hardcore |
| What you wore and had equipped | Re-issued to you from the fleet's stores, as crew kit, so you never wake with nothing. | Kept on you in Realistic (death-and-your-pack.md); the operator accepted that rule. The Library page says the fleet gives it back | a ledger line for the re-issue |
| Your look | Kept. The fleet grows you from your genes and the look you keep at the mirror. This matches his arrival rule of 2026-10-04: "only their appearance is kept". | The look (name, appearance, outfit) already crosses into every world (src/engine/save_slot.rs `Look`) | nothing |
| The crew's standard implants (the alarms for dose, solar flares, gases and pressure, the body's alarms, and basic near-infrared, thermal and ultraviolet sight: docs/design/sky-spectrum-and-senses.md section 10) | Refitted in every new body as crew issue, like the kit you wore, in Simplified and Realistic; in Hardcore they are your own kit like any other implant. Operator, 2026-12-08, agreeing to exactly this: "Agreed." | No implant system exists | the standard set as data (`data/senses/implants.ron`, planned) |
| Evolved traits (sharper sight, a fourth colour cone, thin-air and breath-hold genes) | Kept: they are in the genes the new body is grown from. Operator, 2026-12-08: "Yes. With the option to gene modify to adjust aspects genes can." | No trait system exists | the traits as data |
| Body mods: specialty implants, augments, cybernetics, genetic modifications (his 2026-10-04 list), and wounds, illness, scars, conditioning | Gone. They were added to the body, not born in the genes, so a new body does not have them. A mod can be fitted again at its own cost. Rare finds are lost too: "Specialty implants could be lost. Like an alien implant that was found while on mission." (operator, 2026-12-08) | No body-mod system exists. Respawn already restores health, raises vitals to at least 60 and clears status effects (src/lib.rs, the `pending_respawn` block) | the rule, when mods exist |
| The body itself | One "body" line in the fleet ledger, Used, at a named placeholder price of 0 until body materials exist as goods (the pattern leaving-the-ship.md uses for a seat). Nobody is ever refused a body, in the red or in the black (question 8). | Exactly this, after every death in a shared world (data/ship/fleet_ledger.ron `body`) | a line `reissue` |
| Where you wake | Your home's respawner by default; General Services with no home; any respawner you are allowed to use (section 5.6). | Exactly this. With no respawner yours to use, your own front door | a friend's pod, a mission base's |
| How long it takes inside the link | At once, in every mode (recommended, question 9). The cost of a death is what it loses, never a wait for its own sake. | At once (the Respawn button) | nothing |
| Two of you | Impossible: a body is grown only for a mind whose body has died. | Respawn exists only on the death screen | a server check once respawners are shared places |

### 2.5 What is made up, said plainly

A teaching game must never teach a fiction as fact, in the spirit of the operator's 2026-09-18 rule
about saying plainly what we will not build. The Library says so on one page,
[What Is Made Up in This Game](../user/story/what_is_made_up_in_this_game.md). For the story, four
things are made up:

1. A mind can run on a machine as well as on a brain. Nobody knows how, or whether it can be done.
2. The link reaches further than light could carry it (section 3.1).
3. The jump, and the gravity limit on it (10.5.8.1).
4. A respawner grows an adult body in moments. Real bodies take about two decades.

What the main story arc adds, a world no known material could hold up and the barrier round its
system, joins that page when the arc is built (10.5.6).

Everything else (the crops, the water, the air, the power, the gravity of a spinning drum, the
distances between the stars, the dust that hits like a bomb at the fleet's speed) is as real as the
project can make it.

---

## 3. The link's range

### 3.1 Why the link has to be made up past a few thousand kilometres

("The link" is this design's working name. What people read is "the lifeline", agreed 2026-11-03,
because "link" already means a web address on the app's screens.)

Two supports of one mind have to agree quickly. Assumption: within about 10 ms, the order of time
a signal takes between the brain's two halves (an assumption, not a measured limit for a mind).
Light covers 2,998 km in 10 ms, and the Moon is 1.28 light-seconds away (computed). So a link that
obeyed the speed of light would end before the Moon. His light-year range is only possible as a
fiction, and the design should say so once (2.5) and then treat it as a rule of the world.

One property of the jump also has to be stated, because without it no mission could stop
anywhere: **a jump ends moving with whatever it jumped to.** This was written when the fleet was to
cruise at a few per cent of light speed (gravity-and-movement.md: "Getting a mothership to 0.05c")
past bodies nearly at rest. It is still needed now that motherships cross by a jump (10.1), since a
ship and a body out there move at different speeds. A craft that kept the speed it left with could
never land on anything, and could never come home.

### 3.2 The starting range, and what lies inside it

**X = 1 light-year around each mothership to start**, his number. That is 63,241 astronomical units
(AU, the Earth-Sun distance) in every direction (computed).

What a light-year sphere between the stars holds (computed; the sources are in the record's section
3.2 and Appendix B):
- **Small icy and rocky bodies, uncountably many.** Objects like 1I/'Oumuamua (a few hundred metres
  across) are estimated at about 0.1 to 0.2 per cubic AU of interstellar space (Do, Tucker and Tonry,
  2018, and a later review), so the sphere holds on the order of 1e14 of them. Water, carbon and
  metals for the fleet: the everyday mission.
- **A planet, rarely.** Free-floating planets may number about 21 for every star (Sumi and others,
  2023), though a 2024 model predicts about 2. That gives roughly one chance in four (or in forty) of
  a rogue planet. A planet inside the link is an event, the kind a server remembers.

**This is what the fleet stops for** (decided 2026-12-22, 10.1). A crossing is several hops, and at each
stop between two stars the fleet gathers material while the jump recharges. The everyday find is one of
those small bodies: the nearest is about 1 AU away, and 11 to 23 lie within the drones' 3 AU reach
([drone-mining.md](drone-mining.md) section 2). One of them 200 m across is about 4 Mt, more than drones
carry off in one stop. A stop lasts about a week (decided 2026-12-22, 10.1). How long a hop and a stop are is
data, worked through in [mothership-master-plan.md](mothership-master-plan.md) 1.23.

[closed-loop-test.md](closed-loop-test.md) says "There is no mine between the stars". That is true
without jumps, and it is the honest reason the fleet's loops are closed. With jumps, the mine is every
one of those bodies, and the closed loops become the fleet's insurance (his 2026-10-05 proposal:
ships built "to survive indefinitely" if the jump is ever lost).

### 3.3 The jump's reach, and the frontier

His sentence couples the two numbers: "The motherships broadcast X range from the ship meaning we
could only jump 1 light year out". This design keeps his coupling on day one and changes one thing,
saying why.

**Recommended: two numbers, the same at the start, upgraded separately.**
- The **link range** is how far around each mothership (and each beacon) a mind stays on two
  supports. 1 light-year to start.
- The **jump reach** is how far one jump can take a craft from where it starts. 1 light-year to
  start, and a jump starts from a mothership or a beacon. It is also how far a mothership's own hop goes:
  about 5 hops to a neighbouring star 4.2 light-years away, with 4 stops between (10.1).
- On day one they are equal, so everything a new player can reach is inside the link: no death can
  be final for anyone who has not chosen to go further. That is safe by default.
- When the crew's upgrades take the jump reach past the link range, **the band between the two is
  the frontier**: places a craft can reach but where minds are on their own. Beacons set down in the
  frontier pull the link out over it. Reach, then hold: the film's expansion loop at the scale of a
  mission.
- **Only to empty space** (decided 2026-12-20, 10.5.8): a jump starts and ends only in empty space,
  never on or near a planet. The limit is a body's pull: no jump where it exceeds 1 m/s2
  (decided the same day, 10.5.8.1).

**Why not his coupling exactly (jumps end only inside the link):** then nobody can ever be beyond the
link except when a beacon fails while people are past it, or in a story place. Flying the last
stretch past the edge under a craft's own drive is not a way out either: at 0.1 g from rest, 10 days
of thrust covers 2.45 AU, a 26,000th of a light-year (computed), and on the real-time server that
is ten real days. So the coupled rule makes the field lifeline and Hardcore nearly meaningless, which
his "How would death out there be final?" suggests he does not want. Question 4 asks.

### 3.4 The fleet's upgrades: range, reach, speed and "better guns"

| Line | What it changes | Starts at (assumptions) | Tied to |
|---|---|---|---|
| Link range | the radius around each mothership | 1 light-year | the beacons' own radius is a separate line |
| Jump reach | how far one jump goes, and how long a drive needs between jumps | 1 light-year | the frontier opens when reach passes range |
| Cruise speed | how fast the motherships cross between the stars; also craft speed inside a system | a few per cent of light speed | point defense, below |
| Point defense | how much dust and debris the fleet can clear ahead of itself | enough for the starting speed | cruise speed |

**Speed and defense are one problem.** A grain's energy grows with the square of its speed. At 0.05c
a 1 mg grain carries as much energy as about 27 kg of TNT, and a 1 g pebble about 27 tonnes; at 0.1c
the same grains carry about 108 kg and 108 tonnes (computed). So "fly faster" is only safe
with "better guns", and the fleet's top safe speed should be a function of its point-defense level,
in data. Two of his wishes become one honest piece of engineering. *Since 2026-11-07* the motherships
cross by a jump, so the plan reads "cruise speed" as their jump reach
([mothership-master-plan.md](mothership-master-plan.md) 3.14), and grains at a few per cent of light
speed are the danger to whatever still flies between the stars under its own drive.

**How an upgrade happens, all from systems that exist:**
- Anyone proposes one, and the crew votes on which comes next: signed governance proposals and
  votes are live (docs/FEATURES.md, "Native Votes page").
- The crew builds it from contributions: materials and work given to a fleet project, written as
  Contributed lines in the fleet ledger (data/ship/fleet_ledger.ron).
- Each upgrade is a data row (proposed: `data/fleet/upgrades.ron`, with id, line, level, effect,
  cost and what it needs first); a server's fleet holds its own levels in a small table; a solo
  game's fleet is the player's own.
- Progress shows on a fleet projects board in one of the ship's shared places and on a page in the
  app, so it is reachable without entering the world (the GUI-first rule; the web mirrors it).

### 3.5 What weapons are for, in a humanity at peace (agreed 2026-11-03)

His list includes "better guns". **The fleet's weapons point at things that are not people** (his
"Agreed", 10.1). His words since:

> "strictly PvE content that is humans vs nonhumans to symbolize a united humanity" (2026-11-14)

> "Just to specify there will be a PvP arena. However the lore of the story is humanity is united in peaceful harmony. We don't want humans doing anything reckless on the fleet ships but, by all means blow holes in the derelict alien station they're raiding." (2026-12-22)

- **People against people: the Arena and drills, and nowhere else.** The Arena is sport, between
  people who both chose it, and it is a simulation: "Like a holodeck or VR sim so it can appear a
  gorey/destructive as it would normally but, "not real" to the fleet" (2026-12-22). Every weapon can be
  used there and nobody is really hurt ([ship-life-support.md](ship-life-support.md) 13.7). A drill is an attack with crew playing the raiders, in bright tops with
  marker weapons ([alien-invasions.md](alien-invasions.md) section 5). There are no human enemies and
  no player war: people settle conflict by vote and by the Accord.
- **Beings that attack are not human.** An invasion "is an event that'll happen" (2026-12-22), by
  endlessly varied species made from data. They are never all enemies: some attacks end by talking or
  giving, and some kinds may become neighbours. That design holds all of it, and the rule that nobody
  can be reckless on a fleet ship (its 4.1).
- **Dust and debris.** The real reason a starship needs guns (3.4). Crews man the point-defense turrets
  through a debris storm: the turret minigame already designed
  ([docs/game/turret-defense-minigame.md](../game/turret-defense-minigame.md)) becomes the fleet's, not
  one home's. Its "raiders" are attackers that are not human, or a drill.
- **Animals and hazards on strange worlds.** Combat exists for exactly this: predators hunt the
  player and bites land as damage ([creatures-and-combat.md](creatures-and-combat.md)), behind the
  Hostile wildlife setting, which starts at Off.
- **Tools that cut and drill.** A mining laser and a cutting torch are the same machines.
- **The unknown.** The galaxy is silent, not proven safe. The main story's destination mystery,
  Agartha, is ringed by the wreckage of others' wars (the film's canon). On the story servers there are
  only drills, debris and derelict stations before the trap, so the first real attack lands as a shock
  (decided 2026-12-22, alien-invasions.md section 11).

The Arena and the Armory were districts of the hand-made ship. On the generated ship they are room
types with no place yet (`data/blueprints/zone_types.ron`).

### 3.6 Beacons, which players build

- **The name.** "Beacon", not "relay": in this project the relay is the server program, in the code
  and in the glossary (`[[relay]]` in data/i18n/en.json), and the terminology rule wants one word
  for one thing. "Beacon" is also the film's word ("light its beacon") and fits his "broadcast".
- **What it is.** A machine players build from a bill of materials, carried by a craft and set down
  inside the link or in the frontier. It holds the link around itself (assumption: 0.5 light-year to
  start, its own upgrade line) and is a starting point for jumps. It belongs to the fleet, with its
  builders credited on it and in the ledger: shared infrastructure that outlives its makers, which
  gravity-and-movement.md already called the project's thesis as a mechanic (of gates).
- **Upkeep and failure.** It needs power and service, and debris can hit it. A beacon that fails
  takes its part of the link with it, and everyone past it is suddenly beyond the link: the rescue
  mission writes itself. Service runs are a standing reason to fly.
- **The thread home** (question 3): if the fleet set down a beacon behind it every light-year since
  it left, the link reaches Earth, transports can bring new crew from Earth, designs arrive at once,
  and a trip home is a chain of jumps. The fleet stops about once a light-year anyway (10.1), so each
  stop is the natural place to set one down (J).
- **On a server:** a small table of beacons (id, position in light-years, radius, power, state),
  changed rarely and told to everyone in the world when it changes.

### 3.7 How range shows

- **The Maps page.** The Galaxy view already draws the real HYG catalogue (109,400 stars at their
  positions in light-years: docs/FEATURES.md, "Maps Galaxy View on the Real Catalog"). Added: the
  fleet's position; the link as a soft bubble around each mothership and beacon; each beacon's
  state; the jump reach as an outline; the frontier band between them; every destination marked
  inside the link or beyond it by how far.
- **The HUD.** A small link mark appears in the last tenth of the range and beyond it (strong, thin,
  none), and beyond the link it shows the field lifeline: who carries it, and in Hardcore the power
  left.
- **The departure board.** A trip that ends beyond the link says so before you board, with what a
  death there would cost in your mode.
- **The death screen.** Inside the link or not, and where you will wake, or where the field lifeline
  you sleep on is.
- **Precision.** Positions in light-years are f64 (`DVec3`) end to end, the CLAUDE.md planet-scale
  rule. "Is this point inside the link" is a union of spheres over a handful of sources, tested
  about once a second.

---

## 4. Death beyond the link

**What holds you out there is a machine a team carries.** The operator, 2026-11-03: "And any way of
bringing dead people back to life is someone bringing the heavy portable gear piece that makes it
possible but weighs a ton. Like maybe it takes all back slots while on mission. Like a backpack." So
one field lifeline goes with a team, and there is no small recorder on every collar, which is what
this design first proposed. [respawn-and-revival.md](respawn-and-revival.md) designs it, with its
numbers, what every case costs, and what Hardcore costs. He has not accepted that design yet, and its
questions are open. The recorder and its table of cases are in the record.

### 4.1 While you sleep out there

A dim view of what the field lifeline senses, faint and slow: the dark, the hum, the voices of whoever
is near it on voice chat. You cannot act; you can sign off and it carries on. In a solo game the wait
can be slept through like a night; in a shared world it is real time. What ends a character is only
the mind's last support stopping, which only Hardcore allows.

### 4.2 Every case

The table is [respawn-and-revival.md](respawn-and-revival.md) section 2.11. In every mode the person
always keeps everything they know; in Hardcore, even when the character ends, they keep their account,
name, look, friends and standing.

### 4.3 A final death without banning anyone

His questions in (c), one at a time:

- **"How would death out there be final?"** Because the fleet never wakes a copy (rule 3 of 2.1),
  and the link keeps nothing it could wake. When the last support stops there is nothing to restore.
- **"How would we enforce that?"** On a server with closed or hybrid custody
  ([characters-and-servers.md](characters-and-servers.md)), the server holds the Hardcore choice and
  the end: an ended character cannot join that world again as itself, and the person's next arrival
  is a new character (a generation number per person per world, so nothing about the person is
  deleted). On an open server and in a solo game the save is the player's own, so Hardcore there is
  the player's word, and the game should say that plainly rather than pretend.
- **"The player still wants to play on the server."** They do, at once. The next transport brings
  them in as a new crew member, and the intro plays again (skippable after the first time).
- **"Do we really want to ban people?"** No. A ban is for conduct, decided by game moderation
  (characters-and-servers.md, "Game moderation is separate from chat moderation"). Dying is play.
- **"What are our other options?"** Each was weighed:
  1. A ban: rejected; it punishes a person for playing.
  2. A cooldown before a new character: rejected; it punishes the person, not the character, and
     the next transport's wait is already a natural pause.
  3. A skill or experience penalty on respawn: rejected; it breaks "They maintain all of their
     knowledge". *Reopened by his own words of 2026-11-03* (10.1), for Hardcore:
     [respawn-and-revival.md](respawn-and-revival.md) section 3 answers it without breaking that
     rule.
  4. Waking from a backup: rejected; it is a copy, the orchestrator's corrected option 1.
  5. **The character ends and the person continues: chosen.**

**What an ended character leaves.**
- **Its home** passes to the person it named at check-in: an heir, written as a signed note naming
  another person's key (the certificate pattern the plot permits already use). One home per person
  per mothership still holds, so the heir may move in (moving house) or take the contents into their
  own storage. With no heir, the plot returns to the fleet and its contents go to the fleet's
  stores. Recommended: the heir cannot be the person's own next character, because the stake of
  Hardcore is the whole life (question 7).
- **Its memory.** If the person agreed at check-in (off by default: the safe-by-default rule), a
  memorial in one of the ship's shared places names the character, the days they lived aboard and
  what they built.
- **Its save** is set aside, never deleted, as an erased account's server save already is
  (crates/humanity-systems/src/persistence/live_save.rs, `set_aside_erased`).

**Leaving Hardcore.** Recommended: a person may take a character out of Hardcore at any time (lives
change), but a character never goes back in, and its record shows how long it was Hardcore
(question 7).

### 4.4 Two rules that keep it safe

- **Joined to the link at boarding, not at check-in.** The orchestrator's note on (e) made check-in
  the moment you join the link. Then a new arrival who walked past the desk and died inside the link
  would have no second support, and by rule 3 would be dead for good: a new player's first death
  final by accident, and "general services" a contradiction. CLAUDE.md's 2026-10-09 rule is safe by
  default, so every passenger is linked when they board the transport, and check-in records where
  they wake. The desk is still where the link is explained, as the note wanted.
- **The link keeps nothing.** No backup exists anywhere, so there is no exploit to close and no
  temptation to "just restore it this once".

---

## 5. The intro, beat by beat

The departure from Earth that plays before these beats, ending in beat 1, is in
[intro-departure.md](intro-departure.md).

### 5.0 When it plays, and when it does not

- **A new character's first arrival on a world**: a server's world, or the person's own solo home.
  That is the moment the game makes a fresh save today (src/engine/save_slot.rs `fresh_save`; in
  Characters, "A new home" or a server card's Choose).
- **Again after a Hardcore character ends**: the next transport (4.3).
- **Never for a returning character.** They wake where their save left them, as today.
- **The prologue** (proposed 2026-12-20, 10.5.8.2): on the big servers this arrival is the
  ordinary day before the tragedy. A character who starts after the tragedy begins aboard as one
  of the fleet's people instead (10.5.6), after playing the prologue's day once as their own
  memory of coming aboard, skippable (decided 2026-12-20, 10.5.9).
- **Characters (Play) stays** as the place to pick who and where
  ([play-characters.md](play-characters.md)); the ride begins after its Enter, for a new pairing.

### 5.1 The beats

| # | Beat | What the player sees and does | Underneath | About how long |
|---|---|---|---|---|
| 1 | Out of the jump | Black, then sound: the hum of a small craft coming out of its jump at the mothership's gateway (question 12), the pilot's voice naming the mothership ahead. | The ride's own small scene loads first (cabin, seats, window, stars); the world starts loading behind it. | a few seconds |
| 2 | The window seat | You sit at a window, or in the front passenger seat. The camera is yours: look around, never leave the seat. Others sit with you; cargo is strapped down behind a net. Out the window: 5.2. | The ship's meshes, the plots and homes, shader warm-up, and in a shared world the join, all behind the view. | 60 to 120 s the first time; it fits the trip and the loading |
| 3 | The approach | The mothership grows from a point of light into a city. The drums turn. The transport matches the ship's motion, lines up with its bay and passes in. | If loading is not done, the transport holds outside the doors: "waiting for a docking slot", which is true, since it is waiting for your world. | about 30 s |
| 4 | Docking | Clamps, the hiss of air, the door opens. | The server's welcome stands each passenger at the transport's door, in seat order. | about 10 s |
| 5 | Stepping off | The hangar, as the cargo comes out: loaders and crew moving crates away, other craft in their parking spots, people. **Full control from here: the first free minute starts as you step off.** A Welcomer at the bottom of the ramp greets you by the ship's name (10.3). A sign and a crew member point to Arrivals. | Cargo is drawn on your machine; the crew are the relay's ambient crew. | yours |
| 6 | The Arrivals desk | Walk up, press E: the receptionist (5.4). | The plot is claimed here, not at join. | 1 to 3 minutes, as long as you like |
| 7 | The way home | The receptionist gives the opening quest; its first step is "Go home". The HUD marks the way. The walk shows the ship's inside: the shared places and the ring's curve overhead. | The Travel objective with `OwnFrontDoor` exists already (docs/FEATURES.md, "The opening"). | a few minutes |
| 8 | Your door | Your home. The start's opening carries on (First Steps) and ends, as now, at your front door looking out. | unchanged | |

### 5.2 The ride

- **The seat.** A window seat or the front passenger seat, his two pictures. In a shared world the
  server's seat number decides which; solo, the front seat.
- **The craft.** A small transport with a dozen seats or more (his "a doze or more") and a cargo hold.
  It is a design file built with the same construction tools as homes and the ship, which is the
  leverage the-mothership.md names ("A bad building experience for player or dev means we don't get
  as good as looking spaceships"). Its look is our own (Appendix A). The departure recommends his
  later "large human transport" instead, one 72-seat craft the whole way
  ([intro-departure.md](intro-departure.md), question 9, decided 2026-12-22).
- **Out the window, by where the fleet is** (question 2):
  - *Between the stars:* the real stars as seen from the fleet's own position (the HYG catalogue in
    data/stars-map.bin, drawn by src/renderer/stars.rs; a few light-years out the near stars have
    shifted and the Sun is one bright star behind). No sun, so the mothership is lit by itself: the
    windows of homes and farms, the drum rims. Other ships of the fleet far off. A beacon's light,
    where one is near.
  - *At Earth (today's code):* the ship in its synchronous orbit over Silverdale, its disc at the Sun, Earth going round it once a day. This
    view renders now.
- **The mothership from outside.** A true-scale exterior of the ship for the ride is new work (rung 6).
  The generated ring has its own structure and look; nothing draws the whole ship from far off yet.
- **The people beside you.** Other players on the same trip sit in their seats with their own look;
  their idle movement is drawn on each machine and never sent; names show only as each person's
  nameplate choice allows. A solo game fills the seats with crew figures, the cosmetic tier
  the-mothership.md welcomes.
- **The pilot's lines** name the mothership you are arriving at (the server's name) and where the
  fleet is. Arriving somewhere is never silent, which answers the first-hour audit's first blocker
  (the first session that quietly joined the shared world).
- **The Captain speaks once** and a Welcomer greets you in person (10.3). The Captain is called
  Captain until a name is chosen (his words, 2026-12-20: "We'll just call him Captain for now."), and
  he is a person you can later find aboard ([crowd-simulation.md](crowd-simulation.md)).
- **Loading, hidden.** The ride is a timeline that ends at the trip's docking time. Its scene loads
  first; everything else loads behind it. If loading finishes early, the ride plays at its natural
  length; if it is late, the transport holds outside the bay until your world is ready. No loading
  bar is ever shown during the ride.

### 5.3 Stepping off

- **The hangar.** New: a bay you can walk, with an Arrivals hall beside it and a way from there to the
  homes. The generated ship has a hangar under each pair of facing homes (`data/ship/gen_rules.ron`,
  `hangar_m`), for the people who live over it. Where transports dock is the mothership plan's: the
  still disc at the stern, with its docks, Arrivals and the gateway
  ([mothership-master-plan.md](mothership-master-plan.md) 1.18).
- **The cargo.** First, client-local animation: crates onto loaders, carried away (cosmetic, no
  network). Later, once shipments exist (ship-homes increment 9), the hold carries the arrivals'
  own things: each new home's starting storage arrives as a real shipment, so "goods always sit in
  exactly one place" (ship-homes section 0) is true from the first minute.
- **Seen from outside.** Players already in the hangar see the transport come in: a small note to
  players in view of the bay (the trip, the bay, the docking time, how many aboard) lets each
  machine draw the craft's approach itself.

### 5.4 Check-in: the Arrivals desk

The receptionist (his "admin guy like a receptionist") is a crew member at a desk. The relay's
ambient crew already work chores at sites, with nameplates (docs/FEATURES.md, "Crew Chore AI"); a
desk is one more site. The conversation is a panel on each player's own screen, so nobody queues
behind anybody, however many arrive at once.

What the desk does, in order. Every card has its default, so pressing on through it is quick:

1. **Welcome, and the link** (the lines in 2.2). Often this is the first time the person has pressed
   E in the world, so the desk says so, and shows the keys the first-hour audit found nobody is
   told: I for the inventory, E to use things, F1 for every key, and the help button.
2. **A bedroom of your own.** "Everyone aboard has a room of their own." This is the reading of his
   "Start the player off with a bedroom of their own" (question 10): every start includes a place to
   sleep that is yours alone, given here.
3. **Where you live**, his "play style (simple home, advanced, or whatever)". The existing "Choose
   where you live" cards (`src/gui/pages/where_you_live.rs`, the same widget Characters and Settings >
   Gameplay use), read from `data/homes/starts.ron`:
   - today there is one, the **Homestead**: one person, one plot, one lift. The Cabin ("simple home")
     and the Apartment went with the hand-made ship on his yes of 2026-12-18 ("Yes, delete them"). A
     simpler start is a new row, never new code;
   - the server claims the plot here, through the message that already lets a player choose while
     holding none (`game_choose_home`, `src/relay/handlers/home_plots.rs`), and no longer at join;
   - if that kind of home is full, the waiting list of ship-homes 1.5, and General Services meanwhile.
4. **How hard the world pushes back:** Simplified (the default), Realistic, or Hardcore for this
   character (the rules of 4.3: leave it any time, never go back; name an heir; a memorial only if
   you say yes). Settings > Gameplay > Death keeps its own levels (Off, Simplified, Realistic,
   `data/gameplay/levels.json`); Hardcore shows there as a fact with its "leave Hardcore" button. For
   children the desk suggests Simplified.
5. **Where you wake:** your home's respawner (the default) or general services; more places later
   (5.6).
6. **What others see of you.** The privacy choice, a real one, and this is the natural moment. (Until
   2027-01-01 it opened as a window mid-screen in the world; now nobody is asked before they are here,
   nobody is seen online until they choose it, and Settings > Privacy has the choice.)
7. **The way home:** the opening quest, its first step "Go home".

**GUI-first.** Every choice made at the desk also lives in the app outside the world (Settings >
Gameplay, Characters), so nobody has to walk to a desk to change it, and a later visit to the desk
changes the same settings. The receptionist's lines and the desk's cards are data, never code.

### 5.5 Never checked in: General Services

- **Who:** anyone who walked past the desk, and anyone whose kind of home is full (a guest).
- **Where (built):** General Services, in the ship's town centre since 2026-12-22
  (`data/ship/shared_places.ron`; home-grid.md section 11), halfway along the ring's homes: its hall with the ship's public respawner, a barracks of bunks you
  can sleep in, and a medbay.
- **What they can do:** everything shared (meals in the mess hall, recreation, the market, missions
  inside the link). Not building, since there is no home; not Hardcore, which is chosen at the desk.
- **If they die:** they wake at the public respawner and a bunk is theirs for the night. Never
  final, because they were linked when they boarded (4.4).
- **Reminders:** once on stepping off ("Arrivals is this way") and once after a first death ("Check
  in at Arrivals for a room of your own"). Never more.
- **A guest is told so** (built, `src/engine/home_plot.rs` `guest_arrival`: "You cannot build, and the
  ship's shared places are open to you."). A guest arrives in the Commons and wakes in General Services
  after a death.

### 5.6 Choosing where you wake

- **Respawners are places, in data (built).** A respawner is a machine whose type says
  `provides: Some("respawn")` (`respawn_pod` in `data/machines/catalog.ron`): in the Homestead, one in
  the warm greenhouse, near the lift (`data/machines/home_cell.ron`); the public pod in General
  Services (`data/machines/ship.ron`); later one in a planet field's shelter (leaving-the-ship.md
  question 8) and at a mission's base (10.5.3).
- **Allowed places:** your own pod; General Services, always. Still to build: a friend's pod if they
  gave you a permit (the certificate pattern of plot permits); a mission base's pod while you are on
  that mission.
- **The choice (built):** a default in the save (`wake_at`), changed by pressing E at a respawner; the
  death screen lists the allowed places with the default first. Still to build: the same choice at the
  desk and in Settings.
- **In a shared world (built)** the server checks the choice (a permit, a place that exists) and stands
  you there: the join a respawn causes carries `wake`
  (`src/relay/handlers/game_state.rs`, `wake_spawn`).

### 5.7 Skipping it after the first time

- The first ride a person ever takes plays whole. After that (a flag in the person's config, not per
  world) a hint offers to skip: holding a key jumps to docking as soon as the world is loaded, and if
  it is not loaded yet the approach simply plays on.
- A Hardcore end's new arrival is skippable like any other.
- The desk always appears, but a returning person sees "Same as last time?" (their last start, mode
  and wake place) as one press, and walking past it is allowed.
- Settings > Gameplay > the arrival: first time only (the default), always, or never. Dev mode and
  the rigs pin it off with a showcase verb (proposed `{"arrive":"skip"}`), permanent dev tooling.

### 5.8 How it fits the first ten minutes and the first-hour audit

- **The opening quests start at home today** (docs/FEATURES.md, "The opening: the first ten
  minutes"): First Steps is check your vitals, eat, plant, craft a tool, get rock with the drone, refine iron out of it,
  build a storage chest, step out of your own front door. The intro adds one step in front, "Go home"
  (Travel to `OwnFrontDoor`, an objective kind that exists), handed over by the receptionist. Nothing
  else in it changes. The opening then begins and ends at your door: you reach it from outside, and
  you finish looking out from it.
- **The first-hour audit's findings** ([first-hour-audit-2026-10-04.md](first-hour-audit-2026-10-04.md)):
  - Blocker 1, the first session silently joined the shared world: fixed since by onboarding's
    pairing; the pilot's lines now also name where you are arriving.
  - Friction 1, no guidance in the world: the desk teaches E and shows I, F1 and the help button.
  - Becoming a guest said nothing: general services and the desk say it.
  - The privacy window mid-screen with the mouse captured: gone 2027-01-01; the desk may ask it (5.4, item 6).
  - Death was free: Simplified stays free by his decision; the lore gives every death a meaning and
    the wake place is a real choice.
  - The spawn just inside the front door (and data/world/spawn.ron saying "bedroom", read by
    nothing): replaced by an arrival.
- **The onboarding tour's "world" step** (data/onboarding/tour.json, done when `entered_world`)
  ticks when the transport docks.

---

## 6. Multiplayer

### 6.1 A dozen arriving on one transport

- **A trip is computed, never stored.** Arrivals are a line in data, the same shape as the departures
  ship-homes designed (its section 5.10: lines shaped after GTFS, the next trip computed from a start
  time plus the headway). Proposed `data/ship/arrivals.ron`: the bays, the craft and its seats (12 to
  start), the headway (assumption: 2 minutes on a busy server), the ride's natural length, and how
  long a trip waits for late boarders.
- **A seat.** A joining new character is given the next trip whose docking time is at least a ride
  away, and a seat on it; if it is full, the next trip, or the same minute's trip at another bay.
- **Together.** Everyone on a trip shares its docking time. Someone who joins later in the boarding
  window starts their ride further along the same timeline, so all of them step off together.
  Friends who join as a party are seated together; otherwise seats go in join order.
- **Nothing streams during the ride.** The server holds each passenger as "aboard trip T, seat S",
  not as a position. At docking its welcome stands each at the transport's door in seat order, and
  the normal position stream begins under data/ship/shared_world.ron's in-view rules.
- **Each machine loads at its own pace.** A slow one holds outside the bay on its own screen while
  the others step off; everyone else sees that person step off a little later. The transport leaves
  when its last passenger is out.
- **Privacy.** The server keeps no record of who arrived with whom: a trip's seats live in memory and
  are gone at docking (the house pattern of ship-homes 5.10, "Privacy"). Co-passengers see names only
  as each person's nameplate choice allows.

### 6.2 At MMO scale

- More arrivals an hour means more trips and more bays, never a longer ride.
- The server's work for one arrival: a seat answer of a few hundred bytes, one docking note to the
  players in view of that bay, and the welcome that exists. Nothing per frame.
- Check-in is a panel on each player's own screen, so a thousand arrivals an hour never queue; each
  plot claim is one `game_choose_home` transaction, as now.
- The ride costs the server nothing: it is drawn entirely on each player's machine.

### 6.3 A private server of a handful

- **On demand.** With the headway at 0 (a Server Settings row), a trip is made when someone joins,
  and anyone else who joins in the next 30 seconds (assumption) shares it. A dozen friends signing in
  on a Friday evening arrive together.
- The admin sets the seats, the headway, the bays and whether Hardcore is offered, in Server
  Settings (the GUI-first rule).

### 6.4 Solo

- Your own transport, on demand, with crew figures in the other seats. Your own fleet, beacons and
  upgrades; the recovery run is the crew's. Hardcore alone is the player's word (4.3).

---

## 7. What exists and what is new

| Piece | Exists today (where) | New in this design |
|---|---|---|
| Death and the death screen | `src/gui/pages/hud.rs` `draw_death_screen`, with the lore's words and the places to wake | inside or beyond the link; the dim view |
| Respawners, General Services, `wake_at` | 5.5 and 5.6 | a friend's pod, a mission base's pod |
| The death pack and the death levels | crates/humanity-systems/src/death_pack.rs, src/engine/death_pack.rs, data/world/death.ron; Off, Simplified and Realistic in data/gameplay/levels.json | Hardcore, per character, chosen at the desk, leave-only |
| Starts and "Choose where you live" | data/homes/starts.ron (one start); crates/humanity-ship/src/starts.rs; src/gui/pages/where_you_live.rs; Characters; the relay's `assign_home` (src/relay/handlers/game_state.rs) and `game_choose_home` (src/relay/handlers/home_plots.rs) | the same cards at the desk; the plot claimed at check-in instead of at join |
| One save per world; the look crosses | src/engine/save_slot.rs (`Look`, `fresh_save`); crates/humanity-systems/src/persistence/live_save.rs (`set_aside_erased`) | save fields: checked in, Hardcore, heir, a generation per person per world; the person's "arrival seen" flag |
| The opening quest | data/quests/getting_started.ron (`gs_first_steps`); destinations `OwnFrontDoor` and `NearestVolume` | a "Go home" step in front |
| The onboarding tour | data/onboarding/tour.json, src/gui/first_minutes.rs | its world step ticks at docking |
| The ship's shared places | the Commons, the town centre (General Services among its rooms), the mall and the South Commons (data/ship/shared_places.ron) | a bay you can walk, an Arrivals hall, the way to the homes |
| Ambient crew | relay-side crew working chores at sites, with nameplates (docs/FEATURES.md, "Crew Chore AI") | the receptionist's desk; the Welcomer; crew in the hangar |
| Mission departures | designed (ship-homes-and-logistics.md sections 3 and 5.10), not built | arrivals in the same shape |
| The fleet ledger | data/ship/fleet_ledger.ron; src/relay/handlers/fleet_ledger.rs (meal, item, power, body) | a kind `reissue`; contributions to fleet projects |
| Governance | live: signed proposals and votes (docs/FEATURES.md, "Native Votes page") | votes on the fleet's next upgrade |
| The galaxy and the stars | the Maps Galaxy view on the HYG catalogue (data/stars-map.bin); src/renderer/stars.rs | the fleet's position, the link's bubbles, beacons, the frontier |
| Positions between the stars | `ContainerRef::Deep` designed (cosmos-architecture.md sections 4d and 10), with no call sites (gravity-and-movement.md) | the fleet between the stars, in light-years, f64 |
| Where the ship is | a synchronous orbit over Silverdale (data/stations/home.ron); the ship lights its own ring (data/ship/sunline.ron) | where the fleet is, per world |
| Combat | [creatures-and-combat.md](creatures-and-combat.md): predators, bites; the Hostile wildlife setting | point defense; the turret minigame |
| The jump, the link, beacons, field lifelines, body mods | none | all new |
| Rig verbs | `{"die":...}` and `{"respawn":...}` (src/engine/ipc.rs) | `{"arrive":"skip"}`; verbs to stand a rig beyond the link and to switch a beacon off |

---

## 8. Budgets

Per CLAUDE.md, each effect states its per-frame budget and its network footprint before it is
built. The target is the operator's machine at his display's 2560x1440 and 120 fps, where a frame is
8.3 ms. These are budgets to measure against, not measurements.

| Effect | Runs where | Per-frame budget | Network |
|---|---|---|---|
| The ride: cabin, seats, people, window, stars, the mothership far off, the drive's glow | each player's machine | GPU 4 ms and main-thread CPU 3 ms, leaving the loading threads the rest and the frame under 8.3 ms | none during the ride; one seat answer, a few hundred bytes, per arrival |
| Co-passengers' idle movement | each machine | inside the ride's budget | none |
| The approach and docking | each machine | inside the ride's budget | the welcome, as today |
| A transport docking, seen from the hangar | each machine | 0.3 ms | one small note per trip, to players in view of the bay |
| Cargo coming out (crates, loaders) | each machine, instanced | CPU 0.3 ms, GPU 0.5 ms | none |
| Crew in the hangar and at the desk | the relay's ambient crew | the crowd's own budget ([crowd-simulation.md](crowd-simulation.md)) | the existing crew updates, to players in view |
| The desk's panel | each machine | 0.5 ms while open | the plot claim (an existing message); the mode and wake choices, a few bytes |
| The link mark and the inside test | each machine | 0.05 ms; the sphere test once a second | beacon changes only, rare |
| The dim view while asleep | each machine, a post-process | 0.3 ms | none (voice as today) |
| Waking in a pod | each machine | 0.3 ms | the existing respawn path |
| The map's bubbles, beacons and frontier | each machine, on the Maps page | 1 ms on that page | the beacon table once on joining, then changes |
| Recovery runs and field lifelines' clocks | the server | nothing per frame: a sweep once a second, like ship-homes 5.10's deliveries | a row for each one waiting; one message when it comes home or the character ends |
| The fleet's upgrades | the server | nothing per frame | a row per line, told on change |

Everything cosmetic (the ride, the cargo, the people's idle movement, the dim view) is drawn on each
machine and never networked; only gameplay state (a seat, a plot, a wake place, a field lifeline's
fate) is synced, at a low rate. Rung 4's gate measures the ride's frame time while the world loads, on
his PC, with his share of it kept (no raised priorities).

---

## 9. The rungs to build it

Each rung is playable and is a rung of the real thing, not a throwaway (the realistic-first rule).

0. **His answers.** Done: section 10 says which are given.
1. **The words. BUILT 2026-11-21:** the Library shelf "The Game's Story", the glossary's terms
   (lifeline, field lifeline, beacon, respawner, general services, frontier) and the respawner's
   purpose by key.
2. **Respawners as places, and General Services. BUILT 2026-11-21** (docs/FEATURES.md, "Respawners as
   places, and General Services"; rig `just verify-respawn`), moved onto the generated ship on
   2026-12-18.
3. **Arrivals and the desk.** A bay you can walk, with an Arrivals hall and a way to the homes; the
   desk and its panel (welcome and keys, where you live, the death mode, where you wake, privacy, the
   opening); the plot claimed at check-in; "Go home" in front of the opening; a new arrival who walks
   past the desk lives in General Services. Gate: relay tests (no plot until check-in; check-in claims
   one; a full kind waits); the opening tests (src/engine/crossing_tests/quests_opening.rs) walk the
   opening with the new step; the shared widget's tests; a copresence run where two arrivals check in,
   in both orders; a snapshot of the desk at 2560x1440.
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
   sweep vantages from the transport and from a home looking up; `just verify-runtime`; frame costs.
7. **Where the fleet is, per world.** "At Earth" and "Between the stars" as rows; the sky drawn from
   the fleet's real position. The default flips to between the stars before release, once the basics
   work in our own solar system (question 2). Gate: both rows boot and enter the world; the planet
   trips of leaving-the-ship.md are offered only to a world at a planet; vantage screenshots of a
   home and a farm under each row.
8. **Death beyond the link.** Needs a way past the link: the jump and missions from the hangar. The
   field lifeline and Hardcore's costs are rungs 4 to 6 of
   [respawn-and-revival.md](respawn-and-revival.md); here: the dim view; Hardcore at the desk; ended
   characters held by the server, the heir, the memorial. Gate: relay tests (an ended character cannot
   join as itself; the next arrival is new; the heir receives the home); rig verbs to stand beyond the
   link and to switch a beacon off.
9. **The fleet's upgrades and beacons.** The four lines as data; votes; contributions; the projects
   board and page in both apps; beacons with upkeep and failure; the turret minigame on point
   defense. Gate: relay tests (a vote picks the next upgrade; contributions complete it; a failed
   beacon puts the players past it beyond the link); snapshots of the projects page on both apps.
10. **The story arc** (10.5): the prologue's date in a server's story schedule, a start aboard for a
    player who begins after the tragedy (10.5.6, 4), the cinematic, the planet's server and the base.
    Each part has its own document; of all of it, only the planet's data file exists.

---

## 10. Questions only the operator can answer

The questions as first asked are in the record. Where each one stands:

| Question | Where it stands |
|---|---|
| 1. The jump | "Agreed" 2026-11-03: small craft jump. (On 2026-12-25, for the players' own shuttle: "Combat worthy but, no teleportation"; [vehicles-and-flight.md](vehicles-and-flight.md) section 8.) His 2026-11-07 answer let the motherships cross without thrust (10.1), and on 2026-12-22 he settled how: the ships' discs jump and tow the rings, which cannot, in several hops with stops between the stars (10.1; [mothership-master-plan.md](mothership-master-plan.md) 1.23) |
| 2. Where is the fleet now? | Answered 2026-12-20 (10.5): between the stars before release, once the basics work in our own solar system; at v1.0, sealed in Agartha's system. "At Earth" stays a row a world can choose |
| 3. Does the link reach Earth? | Open, below |
| 4. Can a jump end beyond the link? | Open, below |
| 5. What are weapons for? | "Agreed" 2026-11-03 (3.5), and narrower since: 2026-11-14 and 2026-12-22 |
| 6. The recorder's numbers | Gone with the recorder: [respawn-and-revival.md](respawn-and-revival.md) questions 2 and 3 |
| 7. Hardcore's rules | Open, below. On its costs he has spoken (10.1) |
| 8. A body in the ledger | Built as recommended (2026-11-21): a Used line at 0, and nobody is ever refused a body. Not confirmed by him |
| 9. How long does waking take inside the link? | Built as recommended: at once, in every mode. A death's cost is what it loses, never a wait for its own sake. Not confirmed by him |
| 10. "Start the player off with a bedroom of their own." | Open: read here as a place to sleep that is yours alone in every start, given at the desk (5.4) |
| 11. What do people call the link? | "Agreed" 2026-11-03: "the lifeline" |
| 12. The gateway | Open, below; [intro-departure.md](intro-departure.md) questions 6 and 13 go with it |
| 13. The older intro, "The Dream" | Waits. His 2026-12-09 answer: the collision effect first, then whether the strike is a dream (intro-departure.md, question 12) |

The open ones, each with a recommendation:

3. **Does the link reach Earth?** If the fleet set down a beacon behind it every light-year since it
   left, Earth is inside the link: new crew can come from Earth, designs arrive at once, and a trip
   home is a chain of jumps. Recommend yes; it is the strongest tie between the fleet and Earth's
   homesteads. *Since 2026-12-20 (10.5): after the tragedy the barrier stops all transmission out,
   so this thread holds only before it.*
4. **Can a jump end beyond the link?** Recommend yes: the jump's reach and the link's range start
   equal (your 1 light-year, so nothing a new player can reach is beyond the link) and are upgraded
   separately, so a frontier can open and beacons can close it (3.3). The other way, jumps that end
   only inside the link, leaves almost no way for a death to be final.
7. **Hardcore's rules.** Recommend: a character may leave Hardcore at any time and never go back;
   the heir cannot be the person's own next character; the memorial only with a yes at check-in, off
   by default.
12. **The gateway.** The journal's summary of your 2026-10-04 answers records one gateway per
    mothership, like a stargate, not one per player, which at first only lets players arrive.
    Recommend: the gateway is the point outside each mothership where transports come out of their
    jump; you arrive through it on the transport, not by walking through a door.

---

## Appendix A. The touchstones: what is borrowed as a form, and that nothing else is

His three touchstones are for a FEELING. This design takes the general forms below and nothing else:
no names, characters, places, ships, art, music, words or story beats. The craft, the ship, the
people and the lore are original.

| Touchstone | The form taken | Not taken |
|---|---|---|
| Half-Life (1998) | an opening ride seen in first person, the player in their own eyes and free to look around, the world going on outside, the ride covering the loading, no cutscene | its tram, its facility, its people, its words, its art, its music, its story |
| Star Trek | a small passenger craft with a front seat and a window; a humanity at peace that explores | every name (the craft is not called a runabout), ship design, uniform, insignia, organisation, species, device and story |
| Battlestar Galactica | a people who come back after death, as a fact of their lives | the Cylons, their ships, their "download", every name, character, design and story. Our mechanism is the opposite of theirs in the one point that matters: it never carries a mind across to a new body, because the mind never stops where it is |
| Stargate (the journal's summary of his 2026-10-04 answers: a gateway "like a stargate") | one fixed arrival point per mothership | the ring, its look, every name |
| The aviation flight recorder | a hardened unit that survives what its carrier does not, as a form | nothing else |

Parfit, Moravec, Plutarch and the hemispherectomy research are cited as real thought and real
science, not as borrowed fiction. The beacon and the expansion loop are the project's own, from its
film. When this is built, references for the look come from real engineering (the fidelity-expert's
brief), never from another work's assets.

## 10.1 His answers (2026-11-03)

Quoted exactly. Questions not listed here are still open, and their recommendations stand until he
answers.

- **Questions 1, 5 and 11** (the jump for small craft only; weapons for things that are not
  people, and sport by consent; "the lifeline" as the word people read): "Agreed".
- **Bringing someone back, beyond the lifeline.** "And any way of bringing dead people back to life
  is someone bringing the heavy portable gear piece that makes it possible but weighs a ton. Like
  maybe it takes all back slots while on mission. Like a backpack." So what keeps a mind going out
  there is not a small recorder every crew member wears: it is a heavy piece of gear someone on the
  mission chooses to carry, taking every back slot. Section 4 is reworked in the respawn design
  (below).
- **Hardcore.** "I like the idea. It's brutal. We'll have to keep playing with it. Maybe hardcore is
  losing all gear and experience gained during the mission. Could also make death make the highest
  leveled skill lose the previous full level's worth of experience. Just any skill, whichever is
  highest. We'll have to put together a doc specific for infinitely respawning lore mechanics or
  maybe revives use magic, since I kinda want to include magic."

The respawn and revival mechanics get their own design document, as he asks, collecting the
options (the heavy carried gear, Hardcore's costs, the highest skill's lost level, and magic) for
him to play with.

**2026-11-07, the motherships' part of question 1 changed.** Asked whether the motherships burn all
the time or coast, he answered: "We can introduce some sort of mechanic that requires no thrusting.
Like a teleportation tech requires no thrusting." So the mothership plan now writes the cruise
between stars as a jump with no thrust, named as made up, and thrust only for manoeuvring
([mothership-master-plan.md](mothership-master-plan.md) 3.14; he confirmed it on 2026-12-22, below). On drones he said: "Maybe not jump between stars but, at least jump
to discovered nearby asteroids/comets/whatever." ([drone-mining.md](drone-mining.md)).

**2026-12-22, how the motherships jump.** Asked which part of a ship jumps, since his two answers above
differ, he said: "The discs were what allowed the jumping. The rings don't have jump ability themselves.
The discs are kinda like tow trucks with habitats on them for the crew. They wouldn't make the full jump
in one go. It'd be some arbitrary distance so that we have stops between stars for gathering material and
a recharge time for the jump."

So the still disc at a ship's stern makes the jump and tows the turning rings, and a crossing is
several hops. A stop between the stars has two jobs: gathering (3.2 says what is out there) and
recharging. The hop's length and the recharge are data rows, planned in the ship's drive file
([mothership-master-plan.md](mothership-master-plan.md) 1.23). Asked the same day whether a disc can
leave its rings behind and jump alone, he said "Yes, it can". Asked how long the ship should stop between
stars before its next jump, he said "About a week"; his server runs in real time, so that is a real week, and
the way to a neighbouring star has about four. One thing follows that he has not said (J):
the homes on the disc are its crew's.

- **Designed 2026-11-03: [respawn-and-revival.md](respawn-and-revival.md)** (the field lifeline,
  Hardcore's costs side by side, magic's options, everything respawning costs and gives; twelve
  questions for him in its section 9).

## 10.2 His words on the greeting and talking (2026-11-11)

Asked for a video of the big crowd test, he went on, verbatim: "Let's figure out how the player
talks (without coding it) to the AI. Do we offer a selection of like trade, or quests, or something
else? What if we have them talk about something? What if we have it be like... The intro? The player
flies as a passenger in on a transport ship and disembarks. They're greeted by like a welcomer? Maybe
the Captain or something? Like, hey, thank you for joining us on the main mothership we don't have a
name for yet. Then we can say like... Project Universe (the name for HumanityOS from 2019 to 2025) is
lucky to have another volunteer. That way we can put the AI TTS a shot. Maybe the entire crew of the
transport ship is new volunteers for the cause of exploring, colonizing, defending, etc. our galaxy."

This adds a greeting at beat 5 (stepping off) before the Arrivals desk (beat 6), makes the fellow
passengers new volunteers like the player, and names "Project Universe" in the welcome as the
project's own history. The coordinator's proposal (not his decision): see the reply of 2026-11-11 in
the journal; the talk card's shape is embeddable-ai.md section 5.1 and rung 3. Written lines carry
the whole intro without AI (CLAUDE.md: AI is optional); AI answers questions beyond them and the
computer voice reads lines only when the person installed them.

## 10.3 His answers on the greeting, the name and the programme (2026-11-11)

- **Who greets you:** the Captain once over the transport's address system, and a Welcomer in person at the bottom of the ramp: "Agreed."
- **Project Universe** is the in-world name of the volunteer programme, so the project's real history (Project Universe, 2019 to 2025) becomes the story's: "Agreed." On 2026-12-14 it became the game's title too, with HumanityOS as the app around it: "Let's keep Project Universe for now." (See [base-service.md](base-service.md), section 9, and the dated name check, [2026-12-14-project-universe-game-title.md](../reference/findings/2026-12-14-project-universe-game-title.md).)
- **Naming the mothership by vote**, with the signed voting already built: "I like this idea. We can use it as a way of testing a long form poll essentially. Though we may want to choose a placeholder name for simplicity sake."
- **The placeholder name and its prefix:** "You and I want to figure out the name. Also, we need to figure out the correct "USS" like thing for the name. I was thinking something like the USS Crown of Thorns or some other name with heavy symbolic meaning." Chosen the same day from the coordinator's options: "We'll go with your recommendation for now. The UHS Kintsugi with the motto Ne Obliviscaris." **UHS** is United Humanity Ship (matching united-humanity.us); **Kintsugi** is the Japanese art of mending broken pottery with gold so the repair becomes the most beautiful part (a broken world mended by people, made better for it); **Ne Obliviscaris** ("forget not", his clan's motto) is the ship's motto: remember Earth, the people before us, and why we left. A placeholder until the long-form poll keeps or replaces it. The Welcomer's line, as proposed: "Welcome aboard the Kintsugi. Project Universe is lucky to have another volunteer."

## 10.4 His thoughts on why the ship is so big, and limited teleportation (2026-11-12, open)

Verbatim: "I guess it's kind of like what responsibilities do we want. If we just want combat, the barracks makes sense. A proper homestead is required for the full educational experience. The ability to survive alone anywhere in the universe. What if our homestead itself is a ship and we link up to form a super structure. OR there is a fixed super structure for the giant mothership with billions of people. Maybe the static not drum part of the ship is what allows for teleportation between Earth and the fleet is like a stargate. Or maybe it's what allows for FTL and teleportation tech is small gateways. Like, maybe a battlemech or ammo for an infinite ammo magazine or bullet/missile rack only because, the power requirement goes insane to teleport larger stuff. Unless we go with something like Homeworld or Battletech. I kinda want teleportation to be limited. Like it requires a physical object to act as a gate. Other ideas for justifying such a massive spaceship?"

**Coordinator's proposal (not decided):** the mothership is the fleet's GATE-LAYER: gates (the beacons of 3.6, grown into true gates) can only stand where a ship has physically carried one, and a gate's size and power grow with what it can pass, so small gates move small things (ammunition, parcels, a person) and only the mothership's spine, with its reactors, holds a gate big enough for people in numbers and the link home to Earth. The ship is huge because it carries the industry to build and power gates, a city to crew them, and the farms to feed that city for the years between stars. Homesteads that are themselves small ships docking into the superstructure (his first idea) fit beside it: a homestead can leave as a ship and survive alone anywhere, the "full educational experience" he named.

**His follow-up the same day:**

- "So we want to design the mothership to have a gate AND produce more gates onboard. An infinite resource/time sink for players wanting to engage in it. Part of the colonization process includes a teleporter AND a colony module full of humans. We could justify AI NPCs leaving permanently through that. Maybe the process of using the teleporter requires no longer thrusting or something."
- "The appeal of the homestead ships docking with the mothership is the rotational gravity."

**Coordinator's notes (proposals):** gate-building as an open-ended fleet project (bills of materials, power, crews), colonisation sending a gate plus a colony module, and crew NPCs leaving for colonies for good (with new volunteers arriving on transports) so the crowd turns over naturally; the gate opens only while the ship is not thrusting, which matches the decided "the cruise is a jump with no thrust" (mothership-master-plan.md 3.14). Homestead ships docking for gravity: a craft cannot dock at the spinning rim (Drum 1's rim moves at about 50 m/s), so it docks at the hub where nothing is moving and rides a rail down a spoke to a berth at the rim, where it sits under 1 g with its floors facing outward.

## 10.5 His main story arc: the fleet trapped in Agartha's system (years old; restated 2026-12-20)

**The story is his, and years old.** The project first wrote it up as new and asked questions its
sources already answer. His words on that: "That's
peculiar, I thought we had the lore transferred from the old website. That story has been around
for years, I'm not sure why you lost it." The lore was in the repo all along. Search for the
canon before writing any story as new.

**The arc as it stands, in order:**
1. Before release the fleet flies between the stars, colonising system after system.
2. At v1.0 the big servers open on an ordinary day: you arrive as an immigrant (section 5, the
   prologue).
3. The same day or days later the whole fleet meets an invisible barrier. It slows them without
   killing everyone, some ships collide, and they are inside a manufactured system that lets nothing
   out.
4. At its heart is Agartha: 4 times Earth's width, 1.5 g, hollow, a storm-bound desert wrapped in the
   wreckage of a war lasting millennia. Players go down, which is an ordeal, and build a colony in a
   lava tube, under regular attack by beings that are not human.
5. Others have found the way out, a secret that lets a ship pass the barrier. Finding it is the story.

### 10.5.1 The canon, from its sources

- **The Project Universe site** (his site before HumanityOS; the game page as archived, dated
  2024-02-11: [game.txt](../history/project-universe-site/pages/game.txt), "The Main Story Arc").
  It says: "The story truly begins with the release of the game", as the fleet goes system to
  system. Then: "The adventure takes an unexpected turn when the fleet encounters a mysterious Dyson
  sphere and signs of ancient, long-forgotten civilizations."
- **The festival film's script** ([intro-film-script.md](../outreach/film/intro-film-script.md),
  "Story canon this film establishes", v2 of 2026-08-15):
  - Humanity is united. The First Fleet expands by a loop: arrive at a system, found a permanent
    colony, light its beacon, reach for the next. The first three systems are empty.
  - The fourth system is a decoy. A cloak barrier round it shows an ordinary star from outside.
  - The barrier slows whatever crosses it (inertial dampening), so the lead ships are caught gently
    and live. The ships behind crash into them.
  - Inside, a Dyson lattice encloses the star, in a manufactured system. At its heart is Agartha, an
    engineered world twice Earth's size, wrapped in shells of wreckage from species that fought
    over it for millennia.
  - The fleet is sealed in. The way out, if one exists, is on or in Agartha.
- **Agartha** ([artificial-planet.md](artificial-planet.md), 2026-08-12, and
  `data/planets/agartha.ron`):
  - 2.0 times Earth's radius, exactly 1 g at the surface, 4 times Earth's mass.
  - Half Earth's density, which tells anyone doing the physics that the world was made.
  - Hollow. Machine gravity inside, with a weightless band through the middle of the shell.
  - Parked in Sol at 57 AU in the data until its own system is written.
  - [terrain-detail.md](terrain-detail.md) (2026-07-17) reserves it for "the main story arc
    artificial planet". It also names lava tubes among the caves built as voxel volumes behind a
    portal in the heightmap.
  - *Its size and gravity changed on 2026-12-20* (10.5.9): 4 times Earth's radius at 1.5 g. The
    figures above are the first canon, of 2026-08-12, and the film's "twice Earth's size" follows
    them.
- **This document, 1.2**, which already agreed with the film and borrowed its beacon. Also
  [respawn-and-revival.md](respawn-and-revival.md) M2: "magic" is the crew's word for the devices
  of Agartha's makers.
- **Older still:** [educational-gameplay.md](educational-gameplay.md) teaches welding by
  "reinforcing a bunker against alien hordes with friends".

### 10.5.2 His words on 2026-12-20 (quoted exactly)

First, as the orchestrator relayed them:

> "In the game upon launch players get trapped in a solar system system dyson sphere swarm and have to land on a massive desert planet to setup a foothold and explore to find a way out of the system."

> "It'd be a place people could respawn but, not the homestead ship. It'd probably be a barracks or something packed tight as to fit all the "humans" inhabiting the base."

Then, the story restated:

> "The general idea is pre-launch the players are just flying through space colonizing the galaxy. Then on one fateful day the collide with the energy wall that slows them down without killing everyone via inertia slowdown, the pass through, some ships collide with others that are following directly behind, They try to leave, find out their trap, and the battle for survival begins."

His answers to the ten questions this section first asked, each beside its question:

1. *"Upon launch": the release, or every new character's start?* "Yeah, I figure the game would
   launch as v1.0 and then maybe same day or days later we'd begin the tragedy. It'd be like a
   cinematic experience to start and then as things play out the story unfolds on the MMORPG
   servers and what happens becomes the single player offline story."
2. *Who is trapped?* "The whole fleet. The sphere and its planets/stars inside were cloaked until
   the fleet enters the sphere."
3. *Does the intro still arrive at the mothership first?* "They'll arrive on the mothership first
   so that it's not too hectic. The planet surface will be highly hostile."
4. *What traps them?* "We'll go with the dyson sphere energy shield seems to stop all transmission
   out of the bubble."
5. *What is the swarm, who built it, does it still work?* "No one knows. It's still working cause
   it is cloaking the system. The swarm stations are shielded so no one can get to them. Ships can
   fly into the field on the inside but, it doesn't let them pass. If they fly too fast they just
   explode like hitting a concrete wall."
6. *Where does the planet sit?* "The star and the planets are all contained within the system. I
   was thinking multiple planets but, I only have the main one designed partly. I want it to be
   like a super Earth, larger than Earth but, I don't want the mass much higher. Maybe 1.5x Earth
   and like 3-5x Earth. It's a manufactured war torn planet that is encapsulated in a debris field
   of millennia of aliens fighting over the planet. Many are dead ships but, many are still alive
   just trying to figure out how to get out, and some are able to leave since they found the
   secret."
7. *How massive?* Answered within 6.
8. *Can players go back up to the ship, and where do they wake?* "I want to allow them to return
   to the homeship when they die. However I want arriving and leaving the planet to be an ordeal.
   The war torn desert covered in a perpetual heavy storm that makes seeing anything difficult (I
   want to prevent people from just landing anywhere on the planet.) I was thinking they find a
   seeming dead volcano with a long lava tube to build the FOB in."
9. *Colony or camp?* "We'll say a colony. Starting from scratch and building up as the players
   work things out. We should probably plan a basic layout so that people can build accordingly.
   I'm not sure what we'd restrict people to building. They'd need defenses at the very least.
   Walls, towers, turrets, perpetual patrols. Aliens will regularly attack the FOB so, it'll be a
   constant fight."
10. *Solo and private servers too?* "I was thinking the story would play out on our big servers.
    We'd record what players do so that when the story gets converted to offline singleplayer the
    players in the MMO get their recognition for doing cool things. A way of rewarding emergent
    gameplay and playing on the MMO servers."

On where the fleet is before that (section 10's question 2), he answered: "For pre-release the
fleet is in interstellar space after we get all the basic gameplay working in our solar system. I
want to get traversing around the solar system working for the fleet. I want to get mining
working, finding asteroids. We could even do mock exploration missions of derelict stations to
start testing combat."

And on the servers: "Each server presently is technically a mothership. However a mothership is
just a data block. Would the FOB (forward operating base) be a new server? What about having
multiple people from multiple motherships end up at the FOB on the planet they have to
investigate?"

### 10.5.3 What his words add to the canon

- **The timeline.** Before release, the fleet flies between the stars colonising: the film's
  expansion loop. Development first gets the basics working in our own solar system: the fleet
  moving round it, mining, finding asteroids, and mock missions to derelict stations to test
  combat. Then the fleet is in interstellar space. The trap comes at v1.0 or days after, as a
  cinematic. This answers section 10's question 2, which is closed.
- **The trap** is the film's barrier, unchanged: it slows the fleet "without killing everyone",
  and the ships following crash into those ahead. What is new is what happens next:
  - The shield stops "all transmission out of the bubble".
  - It stops ships that try to leave. Fly into it too fast and a ship explodes "like hitting a
    concrete wall".
  - Nobody knows who built it. Its stations are shielded beyond reach.
  - So the barrier is gentle going in and deadly going out, on purpose (10.5.6, 2).
- **The link and the jump** (section 3). The whole system lies inside a mothership's
  1 light-year link, so a death there is never final by section 4's rules. That is what lets
  players "return to the homeship when they die". What the shield cuts is everything beyond:
  - the beacons behind the fleet, and with them question 3's thread to Earth;
  - any jump out, since the jump is the fleet's made-up way of crossing space and leaving is
    what fails.
- **The planet.** His main planet is the canon's Agartha by every mark the canon gives it: made,
  at the system's heart, and wrapped in the wreckage of a war lasting millennia. This section uses
  the name, which stands unless he renames it.
  - New on the surface: a desert under a perpetual heavy storm, which stops people landing
    anywhere, and "a seeming dead volcano with a long lava tube" for the base.
  - New in orbit: among the dead ships, many aliens are alive and trying to get out, and some have
    left "since they found the secret". So there is a way out, and others have found it.
  - Its size: 4 times Earth's width at 1.5 g (10.5.9).
  - "Multiple planets" may come later; only this one is partly designed.
- **Arriving and waking.**
  - Players arrive on the mothership first, as section 5 has it, "so that it's not too hectic".
  - The descent to the planet and the climb back are an ordeal.
  - On the planet the base's barracks is a respawner: 5.6's "a mission base's pod while you are
    on that mission", packed tight.
  - A death there may also wake you at home on the ship. The way back down is then the ordeal
    again, which is the price of the choice.
  - Homes stay on the ship, as do General Services' bunks (5.5).
- **The base is a colony,** built up from scratch by players under regular alien attack. Its
  layout is a proposal of its own:
  [forward-operating-base.md](forward-operating-base.md).
- **Who it is for.** The story plays out live on the big servers. What players do there is
  recorded, so that the offline single-player story made from it credits them.
  [characters-and-servers.md](characters-and-servers.md) already sets the closed net aside "when
  they want to experience the main story arc as it happens". There the server holds the character,
  so a story world's record is the server's, not a forgeable save.
- **Weapons** (3.5). Aliens attacking the base are among the "things that are not people" that
  section allows. There are still no human enemies and no player war.

### 10.5.4 The servers: the planet as a server of its own (proposal, 2026-12-20)

The orchestrator's answer to his question. Checked here against
[federation-ux.md](federation-ux.md), [characters-and-servers.md](characters-and-servers.md),
[eight-billion.md](eight-billion.md) and [identity.md](identity.md); it fits all four.

- **The planet is a server of its own,** a place in federation-ux.md's sense, and every mothership
  server links to it. As federation does today, the link is a bridge opted into by both operators.
  Today, in eight-billion.md's words, "Each server runs its own mothership", and a mothership is a
  block of data a server holds. A server for the planet is the same pattern again: one more place.
- **Identity travels.** A person's key is made on their own device and "works on any server"
  (eight-billion.md); identity.md: "No home server, your profile lives everywhere you've been". So
  a player from any mothership plays on the planet. Their
  home stays on their mothership's server, and a death on the planet can wake them there.
- **The descent hides the hand-off.** The apps already stay connected to several servers at once
  (federation-ux.md decision 1, and eight-billion.md's rule that nothing stores "the" server). So
  the client connects to the planet's server during the storm-blind descent and lets go of the
  ship's on landing. The ordeal he asked for is where that time goes.
- **Every mothership meets at one foothold,** which puts the MMO's crowd where the fight is.
- **It splits into regions as it grows.** Each region is a server, handing over at its borders the
  same way as the descent.
- **Offline, the planet runs locally,** with the story recorded from the MMO.
- **What a player carries between servers** follows the certificate pattern (client-held, statelessly
  verified), and his answer the same day settled it as his dual net (10.5.6, 5):
  - On the story servers (the closed net), the mothership's server signs a manifest of what you
    carry down.
  - The planet's server accepts manifests only from the mothership servers it peers with, and
    alone writes what you gain on the planet.
  - When you go back up, the planet's server signs a manifest for the return.
  - Open-net visitors bring only their name and look. This keeps the dual-net rule that the two
    economies never mix.

### 10.5.6 His answers (2026-12-20, quoted exactly)

The five questions as asked (10.5.5) are in the record.

1. **The planet's size.** To the orchestrator's one-line question: "I meant like 1.5x gravity with
   3-5x size. Since it's manufactured we could have it be kind of hollow. I'm not sure, I want it
   to be unique, not just a standard planet." And to reading (b): "Maybe more like this? Larger
   but, some how lighter. I'm not sure on the exact values. What do you think?"

   Decided the same day (10.5.9): **4 times Earth's width, 1.5 g at the surface, a hollow shell.** The
   three widths side by side are in the record, and the spec is in
   [artificial-planet.md](artificial-planet.md). What follows from it:

   - **Why it reads as made.** Neptune is 3.9 times Earth's width and 17 times its mass, a giant
     of gas and ice with no ground to stand on
     ([NASA's Neptune fact sheet](https://nssdc.gsfc.nasa.gov/planetary/factsheet/neptunefact.html)).
     A world as wide as Neptune with a solid desert, 1.5 g and a hollow inside is one that nature
     does not make. That is a stronger clue than the canon's half density, and it is "not just a
     standard planet".
   - **The hollow inside.** The shell theorem makes it weightless (artificial-planet.md), and the
     canon's machine gravity takes over there. The canon also says "The way out, if one exists, is
     on or in Agartha". The inside of the shell is the natural place for it.
   - **Said plainly** (2.5). No known material holds a hollow world up. A shell this size is
     squeezed by its own weight at about a quarter of density times gravity times radius: about
     280 GPa at 4 widths even if it were only as dense as rock. The strongest steels hold under
     about 1 GPa (J). The canon's own hollow world of 2 widths already needs about 94 GPa. The
     makers' materials do it, which is what the crew call magic (respawn-and-revival.md M2).
   - **Leaving is the ordeal.** A low orbit at 4 widths needs 19.4 km/s, 2.5 times Earth's.
     - A hydrogen-oxygen rocket would have to weigh about 140 times what reaches orbit, against
       about 8 from Earth. So nothing climbs out on a chemical rocket. The landers are the fleet's
       own high-thrust craft, and a launch track up the volcano is a late goal for the colony.
   - **On the body.** 1.5 g is half as much weight again, so the realistic and simplified modes
     both need it.
   - **The horizon.** At 4 widths a standing person sees 9.3 km, against Earth's 4.7, where the
     storm lets them see at all.
2. **The barrier.** "Only merciful on entry. No one can leave without like a tech upgrade that
   grants a ship the ability to pass through. Kind of like the system was intentionally made a
   trap." Closed. Read with his "some are able to leave since they found the secret", the secret is
   that upgrade.
3. **Jumps.** "Yes, only inside the bubble." Closed: jumps carry craft between places in the
   system, never through the barrier. One thing follows. A jump starts from a mothership or a
   beacon (3.3), so a jump that could end on the planet's surface would skip the descent he wants
   to be an ordeal. Decided the same day: a jump ends only in empty space (10.5.8).
4. **Players who start after the tragedy.** "We can just treat them as one of the unnamed NPCs
   already inhabiting the fleet." Closed. A player who starts after the trap begins as one of the
   fleet's people already aboard the mothership. So the intro's transport ride (5.1 to 5.3) is for
   players who start before the tragedy, and a start aboard replaces it after (a rung for
   section 9).
5. **What people carry between servers.** His words in full:

   > "For MMO servers I figured the inventories would be fixed. Like the open net vs closed battle net discussion we had a long while ago in a different chat. Open net is like people playing from their own computer and able to join some servers. Like joining a different world with your character inventory/skills still intact. Though for a MMO the transferring to a different world could be the point where the player is stripped of their open net gear and gets locked to their closed net gear on the MMO server (ours or a private one, I think we have a toggle for it.) We don't want people cheating while switching between MMO servers. I'd probably only allow people's inventories from servers in our network. Any server/character from outside starts fresh or whatever they had last time they played. Like if we have players transferring servers via a stargate like thing then the transitioning through the worm hole would be the inventory/character management step. I'm not sure, what do you think?"

   This is the dual net as [characters-and-servers.md](characters-and-servers.md) designed it
   (2026-06-16 and 2026-07-10). Closed.
   - **On MMO servers the server holds the character.** An MMO server, ours or a private one that
     chooses it, is closed net: it holds each character and its inventory itself, so a modified
     app cannot invent gear.
   - **Inside our network, transfers are signed.** A character moves between closed-net servers
     by a transfer the sending server signs and the receiving server checks: 10.5.4's manifest,
     passed between the servers themselves.
   - **From outside, a fresh start.** A character from outside the network starts fresh, or with
     what it had when it last played on that server. Today's per-server saves already start
     everyone fresh by default (characters-and-servers.md, "Per-server saves"). They come from his
     rule of 2026-10-04: "I don't want people cheating in MMO servers by loading homes fully
     kitted out and cheated inventory."
   - **The gate is the crossing.** Passing through a gate or a wormhole between worlds is where a
     character changes from its open-net self (its own save) to its closed-net self, as the storm
     descent is for the planet.
   - **The toggle he remembers does not exist yet.** It is designed as a server's
     `character_policy` (open, closed or hybrid, characters-and-servers.md), but `character_policy`,
     the signed `character_v1` object and server-held characters are not built. What exists:
     - the Open Net and Closed Net cards in the Showroom (`src/gui/pages/showroom.rs`, the words
       `characters.open_net` and `characters.closed_net`);
     - the reserved `character_mode` field every join carries, always "local" today;
     - per-server saves, kept on each player's own device.

     Inventories held by the server are ship homes increment 8.

### 10.5.8 Jumps, our network, and the prologue (2026-12-20, quoted exactly)

His answers to the three questions of 10.5.7, which are in the record. The first, the planet's exact
values, is in 10.5.9.

2. **Jumps.** "Agreed, the jump is only allowed to empty space. Maybe we add like a limit to
   gravity wells. Only allowed within X distance of a gravity field that's at X strength?"
   Decided: a jump starts and ends only in empty space. His limit is worked out below
   (10.5.8.1), and he chose its value the same day: "Yes, 1 m/s²".
3. **Our network.** "Agreed. They may just be our servers but, I'm open to other servers if I can
   trust the owners." Decided: the closed-net servers whose operators both opt in to trust each
   other's transfers. Ours come first, and others join when he trusts their owners.

And a new thought of his, on how the story opens:

> "We could have a prologue period that happens before the tragedy. Like just a standard day of someone immigrating to the new colony ship or whatever."

The prologue is worked out below as a proposal (10.5.8.2).

#### 10.5.8.1 The gravity limit on jumps (decided 2026-12-20: 1 m/s2)

**Decided the same day.** His words, to the recommendation below: "Yes, 1 m/s²". What follows is
the proposal he accepted. `data/jump.ron` (planned) stays unwritten until the jump is built.

- **The rule:** no jump may start or end where any one body's pull is stronger than a set value.
  The pull is the local gravitational acceleration, GM/r2: what a body's gravity does at that
  distance, whatever the body's size.
  - Each body is checked on its own, so each no-jump zone is a sphere round its body, which the
    Maps page can draw.
  - Like the jump itself, the limit is made up, and said so (2.5).
- **Strength, not distance, is the knob.** One number covers every body, real or modded, and each
  body's no-jump distance follows from its mass: the square root of GM over the limit. A distance
  knob would need a number for every body, and would give a pebble the same berth as a giant.
  - So the answer to his "X distance ... X strength" is both: the strength sets the distance.
  - Distance stays as an override, for a story place that needs a wider berth than the pull
    gives. An example is the debris shells round Agartha, if they lie farther out than its
    sphere.
- **What it means.** The distance from each body's centre within which no jump may end, with the
  height above its surface in brackets (the other two values weighed, 0.1 and 3 m/s2, are in the
  record):

  | Body | Surface pull | No jump within |
  |---|---|---|
  | Earth | 9.8 m/s2 | 20,000 km (13,600 up) |
  | The Moon | 1.6 m/s2 | 2,200 km (480 up) |
  | Agartha, 4 widths, 1.5 g (10.5.6) | 14.7 m/s2 | 97,800 km (72,300 up) |
  | A star like the Sun (Agartha's star is not designed yet) | 274 m/s2 | 11.5 million km (0.077 AU) |
  | Ceres, the largest asteroid | 0.28 m/s2 | none |
  | A mothership, 0.82 Gt | 0.00001 m/s2 | none |

  A mothership holding a one-day orbit feels Earth's pull at 0.22 m/s2 and Agartha's at 0.64.
  Computed from GM/r2.
- **Decided: 1 m/s2, about a tenth of Earth's gravity.** Why it was recommended:
  - Every planet's and every large moon's surface and low orbit lie inside a no-jump sphere, so
    every landing is flown. On Agartha the descent then starts at least 72,300 km up, and takes
    about an hour and a half for a craft burning at 1 g and turning over halfway (ignoring the
    planet's pull). That is honest time, as leaving-the-ship.md's 7 to 8 hour shuttle already is
    on the real-time server: ride along, or sign off and keep the seat.
  - A mothership in a one-day orbit, at Earth or at Agartha, stays a place jumps start and end,
    so transports still come out of a jump at its gateway (5.1).
  - Asteroids, comets and small moons pull less than 1 m/s2 even at their surfaces, so a jump can
    end right beside one. That is his "at least jump to discovered nearby asteroids/comets"
    (10.1, [drone-mining.md](drone-mining.md)).
  - A star's sphere is small: only its close neighbourhood is shut.
- **In data, editable in Notepad:** `data/jump.ron` (planned), reloaded live, with a row on the
  Server Settings page for a server's world and on the Dev page for a solo one, each writing the
  file (the moddable rule and the GUI-first rule). A sketch:

  ```ron
  // The jump's limits (game-setting-and-intro.md 3.3 and 10.5.8.1). Made up, said plainly.
  (
      // No jump may start or end where one body's pull is stronger than this, in m/s2.
      // 1.0 is about a tenth of Earth's surface gravity.
      max_pull_m_s2: 1.0,
      // Story places that need a wider berth than the pull gives: a body id and the least
      // distance from its centre, in km. Empty by default.
      keep_out_km: {},
  )
  ```

#### 10.5.8.2 The prologue: an ordinary day before the tragedy (proposal, 2026-12-20; its open question decided the same day)

- **The prologue is section 5.** His "a standard day of someone immigrating to the new colony
  ship" is the intro as already designed: the transport, stepping off, the Arrivals desk, the walk
  to a home of your own, and General Services for anyone who walks past (5.1 to 5.6). Nothing in
  it changes. It is simply the time before the tragedy. Building section 5 now builds the
  prologue.
- **At v1.0** the big servers open in the prologue. Everyone who joins arrives as an immigrant on
  an ordinary day, settles in, and learns the ship. He said the tragedy comes "maybe same day or
  days later" (10.5.2, question 1), so the prologue's length is a date in the server's story
  schedule (J: one row in its data), set by the server's operator. Then the tragedy plays as the
  cinematic for everyone aboard.
- **Players who are away when it strikes** see the cinematic when they next sign in, then wake
  in the fleet after it (J).
- **Late starters** begin as one of the fleet's unnamed people already aboard (10.5.6,
  question 4), so the immigrant's arrival belongs to the prologue alone. Section 5 is also where a
  new player first learns the ship (5.8), so a late starter needs the same lessons another way:
  the prologue's day as their own memory of coming aboard (decided, 10.5.9).
- **Offline,** the single-player story made from the MMO's record starts with the prologue too.
- **Before release** the fleet is between the stars (10.5.6), and the intro that exists then is
  the same prologue day, with no tragedy after it yet.

### 10.5.9 Open on 2026-12-20, all decided the same day

His words, to the two left open: "Let's go with your recs for the open questions."

1. **The planet's exact values** (10.5.6). *Decided:* 4 times Earth's width at 1.5 g, a hollow
   shell: 25,484 km in radius, 24 Earth masses, a third of Earth's density, 16 Earths of
   surface. Now the spec in [artificial-planet.md](artificial-planet.md), and the planet's data
   file follows it since the same day, its surface a desert.
2. **A late starter's first hour.** *Decided:* the prologue's day is offered as the late
   starter's own memory of coming aboard, played once and skippable, before they wake in the
   fleet after the tragedy. It teaches the ship as section 5 does for everyone else.
3. **The gravity limit's value** (10.5.8.1). *Decided the same day:* "Yes, 1 m/s²".

Nothing in the main story arc's list is open now. Still proposals, not put to him as questions:
the planet as a server of its own (10.5.4) and the base's layout
([forward-operating-base.md](forward-operating-base.md), whose four questions he decided the
same way).
