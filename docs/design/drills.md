# Drills: practice for when something goes wrong aboard

**Status, 2026-12-23: two of the four are built, the attack drill** ([alien-invasions.md](alien-invasions.md), rungs 3c and 5a) **and the fire drill
(rung D1, section 7), with their clock, setting and buttons. The air leak and the light are a plan.**

> "The fleet should probably be healthy and safe majority of the time. We could add drills as like a test but, make it lore
> appropriate. Nothing actually damaged but, it's simulated. Like drills on a real submarine." (the operator, 2026-12-23)

**In short.** Now and then the ship practises: something burns, the light fails, the air leaks, or something tries to get
in. The captain says that it is a drill, crew in bright tops mark what is pretended, and you join or carry on with what
you were doing. Nothing is broken, used up or lost. Real trouble stays rare. (J) marks a judgement, not a measurement.

## 1. How every drill runs

1. **It is said first.** "This is a drill. This is a drill. Fire in the market, by the north door. Crew to their stations,
   everybody else out by the nearest way. This is a drill." It is on the screen, and spoken once the ship has a voice.
2. **It is practised**, 3 to 8 minutes (J), on the same card an attack uses: the jobs there are, and who has done what.
3. **It is said to be over.** "The drill is over. Everything is as it was." One line says how it went, and one what it is worth at home.

**How you can tell.** The word DRILL is on the card and in front of every pretended reading. Whoever plays a part wears a bright top.
A red flag with a lamp stands where it "burns" or "leaks". What is not said to be a drill is real.

**"Stop the drill. This is real."** The moment something real happens the captain says so, and the drill is gone.

**Rules that must stay true**
- **A drill changes nothing.** The real air, power, heat, plants, doors and everybody's things go on as if there were none. The
  check: a world saved after a drill is the same as one that had none, but for what people practised and the time to the next.
- **A real instrument tells the truth.** Your wrist meter shows the real air. What is pretended is on the card alone.
- **None starts** during something real, or for somebody who is hurt or asleep.
- **Nothing flashes.** The light fades over ten seconds (J), and the alarm has its own volume.
- It is the same in Peaceful and in Combat.

## 2. The four

| Drill | What is pretended | What you do | True at home, too |
|---|---|---|---|
| **Fire** | A flag and a lamp where it burns. The card says which way out the smoke has closed | Leave by the other way, shut the door behind you, go to the meeting place and be counted. Who likes puts it out: a small one, with the way out behind them | Know two ways out of every room, and where you all meet. After the alarm you may have less than two minutes |
| **Power and light** | Only 14 of the ring's reactors run. The streets fall to a tenth of their light, the trees and beds keep theirs ([ship-lamps.md](ship-lamps.md) section 4). The light is dimmed only by day and between the stars: near a star the day does not come from the lamps, and there it is a drill for power alone | Say on the card what in your home could wait, then help the crew bring the lines back one by one | A shut fridge stays cold about 4 hours, a full freezer 48. Switch things off. Use a torch. Never heat with a gas stove, and never run a generator indoors |
| **Air leak** | A hole 10 cm wide and 10 cm high in the underside, in the tram station's hall (section 8). The card reads the air going out: "5 tonnes an hour, out of 25,000 to spare. The pressure is holding." No gauge falls, because the ring feeds the hall ([ship-life-support.md](ship-life-support.md) 13.3) | Walk out and be counted. The card names the bay. There you find it with a strip of paper, which leans toward it from half a metre away, and lay a plate over it from the box on the wall. The plate weighs 1 kg, and the air holds it on with about 100 kg | A strip of tissue shows where a draught comes in. A big room gives you time: count people first, then mend |
| **Attack** | Crew play the raiders | What is built: the door, the hurt, the horn, or keeping away | First aid, and where to go |

## 3. Who takes part, and how often

- **The crew always do.** Later you can watch each go to their own station ([crowd-simulation.md](crowd-simulation.md)).
- **Nobody is asked, and nobody has to.** This plan first had a question on the card, Join or Not this time. Building the first drill showed
  that it does nothing: whoever does something takes part, and the card says that nobody has to. Nothing is lost by staying out: doors, lifts and
  shops go on, and your own street keeps its light.
- **The first after about 2 hours played, then one about every 8 to 14** (J). The kinds take turns, and the first is a fire, the
  simplest. At sea every crew member has at least one fire drill and one abandon-ship drill a month.
- **Settings > Gameplay** has one row, "Drills": Off, Now and then, or Often (one every 2 to 4 hours, for whoever wants the practice), with a button under it for each kind. An attack drill comes
  only where Attacks is not Off.
- **On a server** it is one drill for everybody. Its owner can start and stop one (Admin).

**Not yet:** a gauge that falls while people watch needs a small shut room that nothing feeds. In one of 1,000 m3 the same hole takes five minutes to
reach the air of a 3,000 m mountain. The disc's rooms are like that, for later (fleet design, 2026-12-23).

**Why a flag alone is not enough:** an article of 1991 says that the old submarine fire drills, an engineer holding a red flag, were mainly
play acting, and that an extinguisher was seldom let off. So every drill here has something to do with your hands.

## 4. As data, and what it costs

How often there is one is `drill` in `data/attacks/schedule.ron`, and each drill is a row of that file's `attacks`: a second kind of row and a second
clock would only have done the same twice. Where a fire can be pretended is `data/drills/fires.ron`, and the jobs are rows of
`data/attacks/jobs.ron`. So another place to have one, or another step of putting it out, needs a text editor and no code. A server sends which drill, where and when it began: under 200 bytes, when it changes. Nothing runs each frame but the card and,
in the light drill, the dimming that ship-lamps.md has paid for (0.2 ms at most).

## 5. The rungs, and who builds them

| Rung | What | Whose | Waits for |
|---|---|---|---|
| D1 | **Built 2026-12-23** (section 7). The rows, the one clock, the captain's words, the card, the setting, the owner's button. The attack drill becomes one of the rows. With it the **fire drill**, the first new one | alien invasions | nothing |
| D2 | **Air leak.** The pretended reading comes from the real sums, and never touches the ship's list of failures. The owner's own actions `air.fail`, `air.mend` and `air.hole` do change the air, so they stop being called drills | alien invasions; fleet design for the sums and those names | D1 |
| D3 | **Power and light.** The picture reads the drill's number of reactors; plants, air and heat always read the real one | the ship generator's lane draws it, alien invasions calls it | D1, and rung 2 of ship-lamps.md |
| D4 | Crew at stations of their own, and a voice | with the crew's own plan, crowd-simulation.md | D1 |

## 6. Where the facts come from (read 2026-12-23)

- How often at sea, and "as if there were an actual emergency": US rules for ships, [46 CFR 199.180](https://www.law.cornell.edu/cfr/text/46/199.180).
- The red flag: G. M. Hughes in [The Submarine Review, 1991](https://archive.navalsubleague.org/?p=1699).
- Fire: the US Fire Administration on [getting out](https://www.usfa.fema.gov/prevention/home-fires/prepare-for-fire/home-fire-escape-plans/) (two
  ways out of every room, one meeting place, less than two minutes) and on [fire extinguishers](https://www.usfa.fema.gov/prevention/home-fires/prepare-for-fire/fire-extinguishers/)
  (only a small fire, with the others warned and a way out; pull, aim low, squeeze, sweep). It names no distance to stand at, so 2.8 m is a judgement.
- Power: [Ready.gov](https://www.ready.gov/power-outages).

## 7. The fire drill, as it is built (D1, 2026-12-23)

**What happens.** The captain says over the speakers: "Fire drill! Pretend there is a fire in the provisions market, and smoke at the arcade door by
the tills. Go out another way and meet in the food hall, just inside its middle door. Nothing is really burning." A red flag stands where it
"burns", and a grey one before the door with the smoke. Whoever is in there goes out another way and is counted at the meeting place; the card and
the rings on the screen say what comes next. Whoever likes takes the fire extinguisher from its stand and puts it out: one job on Forgiving, and pull the
pin, aim low, squeeze and sweep on Realistic.

- **It is small for two minutes**, then the crew's; they have it out half a minute later (J). It is over once it is out and everybody who was in
  there is counted, or after five minutes.
- **Whoever goes out where the smoke is** is told so, and is counted all the same. That door opens as ever: nobody is ever shut in.
- **One that comes by itself waits until somebody is in the market**, so there is always somebody to do it. After an hour with nobody there, another
  kind has its turn. One that is asked for begins at once if somebody is there, and else after a minute, with words for where to go.
- **It leaves nothing.** No door is held, no lamp changes, no till shuts, nobody is hurt and nothing is paid. It teaches firefighting, as the real work
  would, and ends with one line for home: two ways out of every room, and one place to meet.
- **None comes by itself** for somebody who is dead or below half their health, while anything real is under way, where a door is really broken, or
  while nests are left. A server does not know how well anybody is, so there only the last three count.
- **A real attack is never the first anybody meets**, while Drills are on: when one is due and no attack drill was ever held, that drill is held instead.
- **Attacks Off** means no attack drill either; a fire drill comes all the same, because it is no attack. That is what Drills Off is for.

**What it does not do yet.** The crew neither run nor stand at the meeting place (D4). Nothing is seen in your hands while you hold the
extinguisher, because no held thing is drawn yet. The flag has no lamp. It is held in one place, the market. "Shut the door behind you" is not asked,
because the ship's doors shut by themselves.

**What it costs.** One look at a list each frame while there is none; with one, six thin boxes for its two flags. A server sends it as part of what it
says of an attack, when something but a clock has changed.

**Code:** `crates/humanity-systems/src/drill_fire.rs` (the rules), `src/engine/drill_fire.rs` (the flags, the rings and where to stand), and the clock in
`crates/humanity-systems/src/attacks.rs` (`Drill`, `Practice`).

## 8. The air leak drill, as it will be built (D2, planned 2026-12-23)

**Where.** In the tram station's hall under the square, 8.6 by 21.5 m. It is the one part of the underside that everybody can reach: nobody can walk
into a hangar hall yet, and a pod is one household's. It lies in a works strip, so the ship's own list of parts already knows whose air it has.

**What happens**
1. "Air leak drill! Pretend there is a hole in the tram station's hall, somewhere by the platform. Go up by the stair or a lift, and meet at the glass
   head on the square. No air is really going out." Whoever is down there goes up and is counted, as in the fire drill.
2. The card reads what would be true of a real one, by the ship's own sums: about 5 tonnes an hour, out of the ring's spare, and "The pressure is holding."
   The spare air, about 26,000 tonnes, would last some 200 days, and the card says so, because that is the point of it: there is time. So it is never a
   countdown. A drill that should feel urgent gets a bigger hole, never a faster number.
3. **Whoever likes finds it.** With the Use key, anywhere in the hall, you hold up a strip of paper, and it leans toward the hole. How far it leans is
   the wind there (`sealing::wind_m_s`): 3 m off it hangs still, at 1 m it just stirs, at half a metre it leans, and at a hand's breadth it points.
   Where the hole is, is drawn anew for each drill from a list of places on the walls and the floor.
4. **Then they mend it.** Take a plate from the box on the wall, and lay it over the hole. It weighs 1 kg, and in a real leak the air would hold it on
   with about 100 kg. On Realistic two steps more: wipe the edge clean, and press sealant round the plate.

**What it shares with the fire drill.** The place to leave, the meeting place and the counting (`drill_fire::Site`), which becomes the part of a drill
that every "get out" one has: its meeting place gets a height of its own, because here it is 18 m up. The clock, the card, the setting and the buttons
are there. New are the strip of paper, the two or four jobs and the reading.

**Where the reading comes from** (the calls are Fleet design's, 2026-12-23; none of them writes anything). A copy of the ring's air, cloned out of
`ship_air`'s `STATE_KEY`, never `for_save`, which gives an empty air while something has really failed. The hole goes into the copy as `working.hole_m2`:
its area, times what the part it is in would lose (`Hull::share_left`, the part found with `Sealing::part_name`), over the speed of the ship's clock, as
`Hole::open_now` does it. Then `ShipAirModel::status` of the copy gives the pressure, the tonnes an hour and the spare air left. It looks ahead day by
day, so it is asked once when the drill begins, and never every frame. Its list of parts comes back empty: the card names the hall itself.

**What must stay true.** The ship's list of what has failed (`ShipAir::events`) and its list of holes (`Sealing`) are never written. The check: both are
the same, byte for byte, before, during and after a drill, and the wrist meter reads the hall's real air all the while.

**True at home.** A strip of tissue finds a draught at a window or a door. In a big room there is time: count people first, then mend.
