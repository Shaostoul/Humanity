# Drills: practice for when something goes wrong aboard

**Status: a plan, 2026-12-23. Only the attack drill is built** ([alien-invasions.md](alien-invasions.md), rungs 3c and 5a).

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
| **Air leak** | A hole 10 cm wide and 10 cm high in a hangar hall. The card reads the air going out: "5 tonnes an hour, out of 25,000 to spare. The pressure is holding." No gauge falls, because the ring feeds the hall ([ship-life-support.md](ship-life-support.md) 13.3) | Walk out and be counted. The card names the bay. There you find it with a strip of paper, which leans toward it from half a metre away, and lay a plate over it from the box on the wall. The plate weighs 1 kg, and the air holds it on with about 100 kg | A strip of tissue shows where a draught comes in. A big room gives you time: count people first, then mend |
| **Attack** | Crew play the raiders | What is built: the door, the hurt, the horn, or keeping away | First aid, and where to go |

## 3. Who takes part, and how often

- **The crew always do.** Later you can watch each go to their own station ([crowd-simulation.md](crowd-simulation.md)).
- **You are asked once**, on the card: Join, or Not this time. Nothing is lost by staying out: doors, lifts and shops go on, nobody
  asks again, and your own street keeps its light.
- **One about every 8 to 14 hours played** (J), as attack drills come today. The kinds take turns, and the first is a fire, the
  simplest. At sea every crew member has at least one fire drill and one abandon-ship drill a month.
- **Settings > Gameplay** gets one row, "Drills": Off, or Now and then. "Hold a drill now" lets you pick which. An attack drill comes
  only where Attacks is not Off.
- **On a server** it is one drill for everybody, held only while enough people are on. Its owner can start and stop one (Admin).

**Not yet:** a gauge that falls while people watch needs a small shut room that nothing feeds. In one of 1,000 m3 the same hole takes five minutes to
reach the air of a 3,000 m mountain. The disc's rooms are like that, for later (fleet design, 2026-12-23).

**Why a flag alone is not enough:** an article of 1991 says that the old submarine fire drills, an engineer holding a red flag, were mainly
play acting, and that an extinguisher was seldom let off. So every drill here has something to do with your hands.

## 4. As data, and what it costs

`data/drills/drills.ron` (planned): a row for each (its place, words, jobs, lengths and what the card pretends), so a new drill needs a text editor and no
code. A server sends which drill, where and when it began: under 200 bytes, when it changes. Nothing runs each frame but the card and,
in the light drill, the dimming that ship-lamps.md has paid for (0.2 ms at most).

## 5. The rungs, and who builds them

| Rung | What | Whose | Waits for |
|---|---|---|---|
| D1 | The rows, the one clock, the captain's words, the card, the setting, the owner's button. The attack drill becomes one of the rows. With it the **fire drill**, the first new one | alien invasions | nothing |
| D2 | **Air leak.** The pretended reading comes from the real sums, and never touches the ship's list of failures. The owner's own actions `air.fail`, `air.mend` and `air.hole` do change the air, so they stop being called drills | alien invasions; fleet design for the sums and those names | D1 |
| D3 | **Power and light.** The picture reads the drill's number of reactors; plants, air and heat always read the real one | the ship generator's lane draws it, alien invasions calls it | D1, and rung 2 of ship-lamps.md |
| D4 | Crew at stations of their own, and a voice | with the crew's own plan, crowd-simulation.md | D1 |

## 6. Where the facts come from (read 2026-12-23)

- How often at sea, and "as if there were an actual emergency": US rules for ships, [46 CFR 199.180](https://www.law.cornell.edu/cfr/text/46/199.180).
- The red flag: G. M. Hughes in [The Submarine Review, 1991](https://archive.navalsubleague.org/?p=1699).
- Fire: [US Fire Administration](https://usfa.fema.gov/prevention/home-fires/prepare-for-fire/home-fire-escape-plans).
- Power: [Ready.gov](https://www.ready.gov/power-outages).
