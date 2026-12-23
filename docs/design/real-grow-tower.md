# The real grow tower: printed slots that stack, water inside, cables on a dry side

<!-- planned files: data/real_towers/joint.ron data/real_towers/modules.ron data/real_towers/designs.ron data/real_towers/crops.ron data/real_towers/warnings.ron data/sensors/kinds.ron data/sensors/boards.ron data/how_to/food/still_water_salad_box.json data/how_to/food/print_the_tower_test_pieces.json data/how_to/food/wash_a_tower_slot.json src/sensors/ -->

Status: a PLAN, written 2026-12-23. Nothing here is printed, built or tested yet. Every size and weight of
our own parts is a target worked out on paper until section 3.10's test pieces say otherwise. The plan is
about a real tower in a real home. The game's towers are described in
[self-sufficiency.md](self-sufficiency.md) and `data/towers/aeroponic_configs.ron`.

How to read the numbers: a linked name is a source that was opened and read on 2026-12-23. **(ours)** marks
our own arithmetic or design target. **(practice)** marks something growers say that we found no published
measurement for.

## 0. In short

- **The design is the operator's: one slot is one printed module, the modules stack and lock, the water runs
  inside, and the cables have a dry place of their own** (section 1).
- **One change makes it liveable: the plant sits in a small drawer that slides out of the front.** In a
  plain stack, reaching the lowest slot means lifting about 4.8 kg (10.6 lb) of wet leafy tower first. With
  a drawer, the most anyone lifts is 0.4 kg (0.9 lb) and the stack stays standing (section 3.2).
- **The modules drop straight down and click. They do not twist.** A twist needs a grip and a turn of the
  wrist, and it drags the water and cable paths out of line (section 3.3).
- **The water comes down like his DNA strand**: a short open slide in each module, a quarter turn at a time.
  The same two printed parts stack as a tower that faces one person, or as a full spiral (section 3.6).
- **No rubber seals between modules.** The joints overlap like roof tiles, so water never has to be held
  back, only led inward (section 3.4).
- **The first tower is not a mist (aeroponic) tower.** A trickle fills a small pool in each drawer. If the
  pump stops, each plant still has about two days of water. Mist roots have an hour or two (section 4).
- **The very first thing to grow in needs no printer, pump or electricity**: a lidded box of still water
  with two to four lettuces. It feeds someone while the first slot is being proved.
- **Six slots is the right height** for someone sitting: every opening is between 0.52 and 1.12 m (20 and 44
  in) above the floor.
- **Honest harvest: six slots give about two bowls of salad a week.** That is about 3 kcal a day. It is
  fresh greens, not a way to live (section 7.4).
- **HumanityOS warns before the plants suffer**, in plain words with one thing to do, over the person's own
  network, with no cloud. The tower also works with no electronics at all.

## 1. The operator's words, and who it is for

He asked for it on 2026-12-23, naming "the modular hydro/aeroponic towers with 3D printable parts and all
the other features we want to add for automation and monitoring", and set the first requirement:

> The towers need to be as easy as possible to handle.

The same day he described how he pictures it, and later added "What about a spiral like a DNA strand?":

> I was thinking each slot on the tower could be printed individually and then they stack and lock
> together somehow. Ideally we incorporate as much internal channeling as possible so we don't need
> hoses and sensors/monitors/cables have a dedicated place.

**Who it is for.** Someone who is weak, tired, sitting down, or in bed for part of the day. Somebody may
help sometimes, and at other times nobody is there. If it works for them it works for everyone. So every
choice below is judged in this order:

1. Can a weak person do it with one hand, sitting?
2. What happens when nobody does anything for two days?
3. Is it safe beside a bed?
4. Only then: how much it grows, how it looks, how clever it is.

## 2. What already exists

Checked against the code 2026-12-23.

- **The game has two towers**, `nutrition` and `apothecary`, in `data/towers/aeroponic_configs.ron`: 50 cups
  each, 1.9 and 2.4 m (6.2 and 7.9 ft) tall, misted, 32 varieties in one tower. Each row already has
  `slots`, `plantings` and `parts` (with `3d_print` as a source). The real tower keeps that shape and
  differs in almost every number (section 10.4).
- **The roadmap already wants this** ([ROADMAP.md](../ROADMAP.md)): the real-hardware control layer, an open
  sensor protocol, and "Parts-list-to-real". This tower is the first real use of all three.
- **Where a real thing lives in the app:** [Stuff](stuff.md) lists what a person owns; its rung 7 is
  "Looking after what lasts". [How-to](how-to.md) holds step-by-step guides with timers.
  [Notifications](notifications.md) has kinds raised by the device itself. The [base
  service](base-service.md) can run small duties while the app is closed.
- **Nothing reads a real sensor yet.** The app has no code for it. The HTTP client it needs (`ureq`) is
  already in the build.

## 3. The design: his picture, worked through

### 3.1 The parts, by name

```
   one slot, seen from above             the stack, seen from the front

             back                                  .-------.
               S                                   |  cap  |
            /     \                                |    \__|__ 6
         /  slide    \                           __|__/    |
       /   .-----.     \                      5    |  \    |
     P     |plant|=>     C                         |    \__|__ 4
       \   '-----'     /                         __|__/    |
         \  drawer   /                        3    |  \    |
            \     /                                |    \__|__ 2
               F                                 __|__/    |
             front                            1    |_______|
          (the person)                               base
                                               tank, wide feet
   P  corner for the water pipe, going up
   C  corner for the cables, dry            The slide swings left and right:
   S  corner for the strap                  a DNA strand seen from the side.
   F  corner that points at the person
```

- **A slot** is two printed parts. The **frame** is the piece that stacks and locks. The **drawer** is a
  small tray that holds one plant and its pool of water.
- **The frame is a square with its four corners cut into open grooves**, about 140 x 140 mm and 120 mm tall
  (5.5 x 5.5 x 4.7 in) (ours). It fits common printers, down to the small 180 mm (7.1 in) beds.
- **One corner points at the person.** The drawers sit on the two near faces, left and right in turn, so
  every plant is within reach and none is behind. Two plants on the same side are 240 mm (9.4 in) apart.
- **The four corners run straight up the whole tower**, whichever way each module is turned. Water goes up
  the left corner, cables up the right one, and the module's full width is between them.
- **Inside each frame a short open slide carries the water a quarter turn round** to the next drawer down.
  That is his DNA strand, and section 3.6 works it through.

### 3.2 Taking one slot out of the middle

This decides more than the lock does. The weights are ours, to be checked with a scale:

| Part | Weight |
|---|---|
| Frame, dry | 0.21 kg (0.47 lb) |
| Drawer, empty | 0.09 kg (0.2 lb) |
| Its pool of water, 0.3 L (10 fl oz) | 0.30 kg (0.66 lb) |
| A grown lettuce in its cup, with wet roots | 0.30 kg (0.66 lb) |
| **One slot, planted and full** | **0.90 kg (2.0 lb)** |

**In a plain stack**, reaching the lowest slot of six means lifting the five above and the cap: 5 x 0.9 +
0.3 = **4.8 kg (10.6 lb)**, all at once or one wet slot at a time, at arm's length, without crushing leaves.
The UK's filter for seated lifting is 3 kg for women and 5 kg for men, with two hands and close to the body
([HSE](https://www.hse.gov.uk/pubns/indg143.pdf)), and HSE says a person with a health problem needs a
closer look than that. So a plain stack fails for the person this is for.

Four ways round it:

| | A. Plain stack | **B. Stack with a drawer** | C. Ring of four cups | D. Slots hung on a post |
|---|---|---|---|---|
| What it is | His picture, everything in one part | His picture, with the plant's part sliding out | One wide ring holds four plants | Each slot hooks on a post and comes off by itself |
| Heaviest thing to reach the lowest plant | 4.8 kg (10.6 lb) | **0.4 kg (0.9 lb)** | 0.3 kg (0.7 lb), cup only | 0.9 kg (2 lb) |
| To wash the part the roots grew in | Take the stack down | **Carry one 0.09 kg (0.2 lb) drawer to a table** | Take the stack down, in rings of 1.7 to 2.7 kg (3.7 to 6 lb) | Unhook 0.9 kg (2 lb) |
| Plants within a sitting reach | 6 | 6 | **16** | 6 |
| Every plant faces the person | Yes | Yes | No, it must be turned | Yes |
| Plastic for each plant | about 0.27 kg (0.6 lb) | 0.30 kg (0.66 lb) | **0.12 kg (0.26 lb)** | about 0.3 kg and a strong post |
| Printing time for each plant | 5 to 10 h | 6 to 11 h | **2 to 4 h** | 6 to 11 h |
| A dry side for cables | Yes | Yes | Hard: the middle is wet and plants are all round | Yes |

(All ours, from section 6's arithmetic.)

**Recommended: B.** It is his picture with one part made separate. The price is honest: it uses more than
twice the plastic and time per plant of a ring of four, and holds fewer plants at a height someone sitting
can reach. The ring is the better tower for a strong person who wants the most salad. B is the better one to
live with.

B has a second gift. **Cleaning day almost disappears.** Each time a plant is eaten, its one drawer is
washed at a table and planted again. That is one small part a week, not a whole tower at once.

**How the drawer moves (targets, ours):**

- It slides straight out on two rails, over a small bump that holds it shut. The pull is 10 N (2.2 lbf) at
  most. The US rule for things a hand must work is 22.2 N (5 lbf), with one hand and no "tight grasping,
  pinching, or twisting of the wrist" ([ADA Standards,
  309.4](https://www.access-board.gov/files/ada/ADA-Standards.pdf)). We aim for half.
- A loop big enough for a whole finger, or for the side of a hand that cannot pinch.
- The plant's cup lifts out first (0.3 kg, 0.7 lb), then the drawer with its water (0.4 kg, 0.9 lb).
- **With a drawer out, the water keeps to its path.** Under each drawer the frame's floor slopes into its
  own slide. It catches what falls from above and sends it on to the next drawer.
- **If roots block a drawer's overflow, the water rises and spills backward into the frame.** The drawer's
  front lip is 10 mm (0.4 in) higher than its back.

### 3.3 The lock

First, what the lock must do. Six planted slots and the cap weigh about 5.7 kg (12.6 lb). With no lock, a
sideways push of only **5 N (1.2 lbf) at the cap opens the lowest joint** (ours: 5.7 kg x 9.81 x 0.07 m of
half width, over 0.77 m of height). Pulling a sticky top drawer is a stronger pull than that. So the modules
must lock, as he said.

| | Quarter turn (bayonet) | **Drop on and click** | One rod or band down the stack |
|---|---|---|---|
| The hand's job | Grip the body with two hands and turn the wrist. A study of jar lids proposes at most 1 N·m so that 97 to 98 of 100 people can do it ([Janson 2007](https://etheses.whiterose.ac.uk/id/eprint/14919/)): about 14 N (3.2 lbf) at this module's edge | Lower 0.2 kg onto a guiding pin. To undo, lift one tab with a finger, 10 N (2.2 lbf) or less | Close one lever at the top. Thread the rod or band first, which is fiddly |
| Water and cable paths | They slide past each other and must end exactly in line | They meet straight on | Not affected |
| Undoing a middle joint | Everything above must turn, cables too | Lift off what is above | Undo the whole stack |
| What holds it when knocked | Printed tabs, pulled across their layers, the weak way | A latch, printed lying flat so its layers run along it | The band. The strongest of the three |
| How it fails | The person stops short of the end and thinks it is locked | The latch tires and snaps. It is a separate part, so only the latch is printed again | The band stretches, or was never tightened |

**Recommended: drop on and click**, one latch on each side. The latch is a small separate part so it can be
printed flat and replaced alone.

**One pin makes the wrong way impossible.** A module goes onto the one below in only one position, so its
slide always ends over the next drawer. The person never has to line anything up by eye.

**The lock does not hold the tower up if someone falls against it. The strap does.** With wide feet the
whole tower tips at about 67 N (15 lbf) at the cap. By then the lowest joint would be pulling its latches
with about 340 N (76 lbf), which is a lot for a printed hook. So the cap has a strap to the wall or to heavy
furniture, and the latches are sized for 100 N (22 lbf), an ordinary bump. **Where there is nothing to strap
to, the tower stops at three slots.** If the latches fail their test, a band up the back corner becomes the
lock, because in arrangement B the frames come apart only a few times a year.

A useful detail from the open guide for printed assistive devices ([OpenAT Design Guide, Twist
Lock](https://makersmakingchange.github.io/OpenAT_Design_Guide/Design_Elements_For_3D_Printed_Parts/Twist-Lock.html)):
it warns that people meet the first resistance and "may assume they have properly assembled the parts". Our
latch must be seen and heard to be shut: a coloured mark disappears when it is home.

### 3.4 The seal is a shape, not a part

| | Ready-made rubber ring | Printed flexible ring | **Overlap, like roof tiles** |
|---|---|---|---|
| How it works | Squeezed hard between two smooth faces | The same, in soft printed plastic | The upper part's skirt hangs inside the lower part's rim. Water runs down and inward and never meets the gap |
| Force to close | Hundreds of newtons for a ring round the whole module (below) | Less, not known | None. Gravity |
| How it fails | A groove from printing or one grain of dirt lets water by, and it drips outside | It takes a set and loosens; hard to print well | If the way down is blocked, water backs up over the overlap |
| Cleaning | A groove that traps slime | Worse: layer lines in a soft part | Both faces are open and wipe clean |

Why not rubber: a common 1.8 mm (0.070 in) ring squeezed by a fifth needs roughly 5 to 18 pounds of force
for each inch of its length. (Parker's figure, read in a search summary because their page would not open
for us.) A ring round our module is about 50 cm (20 in) long, so 440 N (100 lbf) or more. No weak hand does
that, and a stack this light would lift itself open.

**The overlap has one trap: thin gaps climb.** Water creeps up a narrow gap by itself. Between two wetted
faces 0.3 mm (0.012 in) apart it can climb about 49 mm (1.9 in). At 3 mm (0.12 in) it climbs 5 mm (0.2 in)
(ours, from water's surface tension). So the joint has **two separate jobs in two separate places**:

- a **snug fit of 0.3 mm (0.012 in) on the outside**, dry, which lines the parts up. Prusa's advice for
  parts that move is "at least 0.3 mm"
  ([Prusa](https://help.prusa3d.com/article/modeling-with-3d-printing-in-mind_164135));
- a **loose skirt inside**, 15 mm (0.6 in) long with a 3 mm (0.12 in) gap and a drip edge, which leads the
  water.

### 3.5 Water inside the parts: the walls, and the way up

**What the walls must hold is small.** From the pump to the cap is about 1.1 m (3.6 ft), so the most
pressure anywhere is 11 kPa (0.11 bar, 1.6 psi). The pool in a drawer is 60 mm (2.4 in) deep and presses
with 0.6 kPa (0.09 psi) (ours).

**What is known about printed parts seeping:**

- It happens. Prusa's own test found "PETG leaked really quickly through the seams and contact points
  between perimeters and solid infill" ([Prusa
  blog](https://blog.prusa3d.com/watertight-3d-printing-part-2_53638/)).
- It can be printed out. Of 27 PETG vessels only one lost nothing in seven hours; wall count and flow
  mattered most (abstract only, [Springer 2020](https://link.springer.com/chapter/10.1007/978-3-030-68024-4_19)). PLA
  cylinders held at 96 to 102% flow with wall lines of 0.64 mm or more, and failed along the seam and where
  wall meets floor ([Irimia and others,
  2025](https://reference-global.com/download/article/10.2478/bipcm-2025-0023.pdf)).
- Pressure finds the gaps. Untreated printed fittings, PETG included, "do not meet hydraulic leak tightness
  requirements at pressures exceeding 0.5 bar" ([Backiel and others,
  2026](https://www.mdpi.com/1996-1944/19/4/799)). We are at a fifth of that.
- Hollow walls are worse. Water "may leak into the void between the inner and outer walls, creating a place
  where all kinds of nasty stuff can grow"
  ([Prusa](https://help.prusa3d.com/article/watertight-prints_112324)).

So three rules:

1. **Assume every printed wall may weep, and put it where a weep falls back inside.** A drawer sits inside
   its frame, over the sloping floor. A slow leak is then a drip in the right place, not a puddle.
2. **Walls that hold water are solid**: four lines, about 1.8 mm (0.07 in), no hollow filling, the seam
   turned inward.
3. **Print every part the way up it stands.** The walls are then unbroken rings. Floors slope at 45 degrees
   and need no supports; Prusa gives 45 to 60 degrees as what prints cleanly.

**Up: one smooth pipe, hidden.** Three places it could go:

| | In the printed walls | One pipe down the middle | **One pipe in a covered corner** |
|---|---|---|---|
| Joints under pressure | Six, each needing a squeezed seal | None, or two if it is made in pieces | **None.** Both ends are above the tank |
| Inside surface | Layer lines, a hold for slime | Smooth | Smooth |
| Cleaning | Take the tower down and brush six bores | Pull it **straight up**, 1 m (3.3 ft) above a tower already at the limit of a sitting reach | Open the cover and take it out **sideways** |
| If it leaks | Into the wall | **Into the tower, always** | Down the corner, onto the base's tray and into the tank |
| Goes with | Nothing in particular | A spiral that turns round a still pole | A tower that faces the person |

**Recommended: the corner.** His goal, no loose hoses, is kept: a snap cover hides it. The middle pipe is
the better one for a turning spiral (section 3.6), and the printed bore is still tested (section 3.10, piece
2). If that holds and stays clean it can replace the pipe later without changing the outline.

**The smallest width.** No published minimum for tower channels was found. What is published is that they
clog: in the closest design to ours, roots reached the pump's filter and intake in every tank within five
weeks ([Shaw and others, 2026](https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0346497)).
Our rule: **nothing that water falls through is narrower than 25 mm (1 in)**; an overflow edge is at least
40 mm (1.6 in) wide; the pipe's bore is at least 12 mm (0.5 in) with a strainer before the pump. And **every
wet surface is either reached by a plain bottle brush or is on a part one hand can carry to a sink.**

### 3.6 The way down: a spiral like DNA

The operator, 2026-12-23: "What about a spiral like a DNA strand?" Worked through as a real candidate: two
strands round the tower, one wet and one dry, with a straight pipe taking the water up.

**In short: the spiral earns its place in the way down, one quarter turn in every module. It does not earn
it for the cables, and for someone sitting it does not earn it for the plants.** The same printed parts
still stack as a full spiral for anyone who wants one.

**1. The slope decides what the spiral can be.** A hydroponic channel that roots live in is almost flat:
Oregon State asks for at least a 2% slope, 2 cm a metre ([EM
9457](https://extension.oregonstate.edu/catalog/pub/em9457)). Our water must drop 70 mm (2.8 in) from one
pool to the next, with the rest of the module's height used by the pool and an air gap. At 2% that would
take a slide 3.5 m (11.5 ft) long, about twelve turns between two plants. In the space there is:

| Turn from one slot to the next | Length of slide at 45 mm (1.8 in) from the centre | Slope |
|---|---|---|
| **90 degrees** | 71 mm (2.8 in) | **45 degrees** |
| 120 degrees | 94 mm (3.7 in) | 37 degrees |
| 137.5 degrees (golden angle) | 108 mm (4.3 in) | 33 degrees |
| A full turn | 283 mm (11.1 in) | 14 degrees |

(All ours.) So it is a **slide, not a stream**. At 1 L (0.26 gal) a minute on a slide 40 mm (1.6 in) wide,
the water is a film 0.6 mm (0.02 in) thick moving at 0.7 m/s (2.4 ft/s). All six slides together hold 14 mL
(half a fluid ounce). They would be dry seconds after the pump stops. **Roots cannot live from the slide.
The pools feed the plants, and the slide carries water from pool to pool.**

**2. Open or closed?**

| | **Open slide, a short piece in each module** | Closed spiral channel |
|---|---|---|
| Slime | Seen at once, wiped or brushed | Out of sight. No brush goes round the bends |
| Roots | They can creep along it, so the slide ends in a 25 mm (1 in) fall that they do not bridge easily (to be tested) | They fill it, and it has to be thrown away |
| Splashing | Needs a high outer edge (below) | None |
| Noise | Quieter than water falling free, because it is laid into the pool from 25 mm (1 in) (to be judged by ear) | Quietest |
| Evaporation | Almost none to the room: it is open inside the tower, and the tower's walls are closed | None |

Open wins, on cleaning alone.

**3. The flow.** The pump gives 1 to 2 L a minute (60 to 120 L, 16 to 32 gal, an hour) while it runs.
Minnesota found 8 to 10 fluid ounces a minute, about 16 L (4 gal) an hour, ideal for lettuce in flat
channels ([UMN](https://extension.umn.edu/how/small-scale-hydroponics)); we need more because each run must
freshen six pools in a few minutes. Two things follow from the speed:

- **Water swings outward on a bend**, here by about 32 degrees at 1 L (0.26 gal) a minute and perhaps 55 at
  2 L. The slide's floor rises outward at 45 degrees and ends in an upright lip 15 mm (0.6 in) high. The pump
  starts at 1 L a minute, and test piece 2 tries 2 L.
- **At the end of a slide the water jumps** about 20 mm (0.8 in) forward while it falls the 25 mm (1 in) gap.
  The place it lands is 40 mm (1.6 in) long.

**Air:** the film takes back only about 8% of the water's missing oxygen on one trip down (ours, from
textbook diffusion). The six small falls add more. It helps. It is not a reason to choose a spiral.

**4. At each joint** the slide stays inside one module, start to finish. Only the falling water crosses from
one module to the next. That is the best kind of joint: nothing has to meet, and nothing can leak.

**5. Printing it.** A gentle spiral floor hangs in the air and needs supports. Ours does not, for a reason
that does not depend on the slope: **its floor rises from the centre outward at 45 degrees**, like the
inside of a funnel cut into a spiral. Every layer then rests on the one below. The same shape is what holds
the water in on the bend.

**6. Two strands: can wet and dry be kept apart?** Not by height. In a double spiral each strand is above
the other in turn, all the way up, so below the top turn **a dry strand always has a wet one over it**. They can only
be kept apart sideways: wet inside, dry outside, a full wall between, and the overlap of section 3.4 at
every joint. That works. But a cable laid in a spiral goes round the tower one and a half times, and
somebody has to walk round to press it in or take it out. **A straight dry corner does the same job, is
opened from one side, and never has a wet joint over it.** So the dry strand stays straight.

**7. Where the plants sit.** Six plants, 120 mm (4.7 in) of height between each and the next:

| Turn each step | Nearest two plants | Plants a seated person can face at once | Which slots line up exactly |
|---|---|---|---|
| **Left and right, near side only** | 240 mm (9.4 in) | **6 of 6** | Every second one |
| 90 degrees, a square spiral | 336 mm (13.2 in) | 4 of 6 | Every fourth |
| 120 degrees | 360 mm (14.2 in) | 4 of 6 | Every third |
| 137.5 degrees, golden | **382 mm (15 in)** | 3 of 6 | None, ever |

(Ours. Measured round a circle of leaves 400 mm (16 in) across. "Face" means within 60 degrees of straight
ahead.)

- **The golden angle does give the most room**, but only 6% more than equal steps of 120 degrees. A lettuce
  here needs about 200 mm (8 in), so with six plants every row of the table is roomy enough.
- **What the golden angle does in nature is a different job**: many leaves on one stem, lit from above. Even
  there, a 2020 study with computer models found that "other angles generated by Fibonacci-like series found
  in nature are equally optimal for light capture" ([Strauss and
  others](https://algorithmicbotany.org/papers/Strauss2019pit.html)). Our lamps stand at the side.
- **It costs the straight corners.** With 137.5 degrees no part of one module is ever above the same part of
  another, so nothing can run straight up except in the very middle: no side pipe, no straight dry channel,
  and a round body. The ship home's Fibonacci plan ([minimum-home.md](minimum-home.md)) sets sizes on a
  floor, where nothing has to line up overhead.
- **Plants all round mean turning the tower, or lamps on two sides.** By hand it takes about 10 N (2.3 lbf)
  at the edge on plain plastic. That is within our limit, but it twists the pipe and cables, so it stops
  after half a turn each way.

**Recommended: quarter turns.** They are what lets one tower be two:

- **Every frame is printed as a "left" or a "right"**, named for the way its slide turns. The pin allows
  only the position that belongs to it.
- **Left, right, left, right** gives the near-side tower for someone sitting or in bed. Seen from the front,
  the water swings from side to side as it goes down, which is what a DNA strand looks like from the side.
- **All rights** gives a true spiral staircase of plants, one and a half turns in six slots, for the middle
  of a room and someone who can walk round it. The four corners still run straight.

Nobody has to choose before printing, and the game can show both.

### 3.7 The dry side

- **The cable channel is a closed tube in the corner opposite the water pipe**, with its own wall and a gap
  before the wet wall. It opens outward, with a snap cover.
- **It is never below a joint that can drip into it.** At each joint the upper channel's lip hangs outside
  the lower one, so a drop runs down the outside. Where cables enter the base they rise over a 20 mm (0.8
  in) collar, and hang in a loop below it first, so water drips off the loop.
- **Low voltage only.** Nothing on the tower carries more than 24 V (section 8.1).

**How the electrical link crosses from module to module:**

| | Contacts that meet as the modules lock | **One cable in the open channel** |
|---|---|---|
| To assemble | Nothing to do | Press the cable in, close the cover |
| Damp and fertiliser | Six sets of bare contacts beside salty water, live all day. They corrode (practice) | No bare metal along the tower |
| One bad joint | Everything above it goes dark | There are no joints |
| Printing accuracy | Contacts must line up within the printer's error, about 0.2 to 0.3 mm (0.01 in) | Does not matter |

**Recommended: one cable.** With drawers, the frames rarely come apart, so contacts would save almost no
work. They stay a later experiment.

**Where each thing sits, so each can be changed without draining the tower:**

| Thing | Where | How it comes out |
|---|---|---|
| Pump and its root screen | A cartridge on a tall handle through a hatch in the base | Lift by the handle, about 0.5 kg (1.1 lb) |
| Water level, water temperature, later strength | One stick through the base | Lift the stick out |
| "Water has arrived" | A float with a magnet in the cap. Its switch is on the dry side of the wall | Unclip the switch. It is never wet |
| Air temperature and dampness | A clip in the cable channel, shaded, at mid height | Unclip |
| Light | A clip facing the plants | Unclip |
| Leak | A flat pad on the floor by the feet | Pick it up, by a cord |
| Small screen and one big button | A box clipped to the dry corner at about 0.9 m (35 in) | Unclip. It may also hang by the bed |

**The big button pauses the pump for ten minutes**, so nothing drips while a drawer is open. The pump starts
again by itself. Nobody has to remember.

### 3.8 One joint, many modules, written as data

Every module has the same outline and the same joint, so any module fits on any other. The set:

| Module | What it does | When |
|---|---|---|
| **Base** | Sits on the tank's own lid. Pump cartridge, level stick, first joint | First tower |
| **Slot, left and right** | Frame, slide and drawer, one plant | First tower |
| **Cap** | Turns the rising water down into the top drawer. Strap point. "Water has arrived" | First tower |
| **Blank drawer** | Closes an empty slot against light and splash | First tower |
| **Light holder** | An arm each side for an upright lamp, 250 to 300 mm (10 to 12 in) from the plants | Second step |
| **Screen box** | Screen, big button, the small computer | With monitoring |
| **Sensor ring** | A 30 mm (1.2 in) spacer with clips, for a sensor that must sit in the air | With monitoring |
| **Seedling drawer** | Six small starts in place of one plant | Later |
| **Turning ring** | Lets an all-round spiral be turned half a turn each way by hand | Only for a spiral |
| **Spray drawer** | Mist instead of trickle (section 4) | Last, optional |

The joint is a file, not something buried in a drawing, so anyone can design a module for it
([infinite-of-x.md](infinite-of-x.md)). The shape of `data/real_towers/joint.ron`:

```ron
(
    id: "slot_joint_1",
    outline_mm: (width: 140.0, depth: 140.0, corner_cut: 30.0),
    pitch_mm: 120.0,                 // height each module adds
    corners: 4,                      // straight grooves: pipe, cables, strap, front
    key: (positions: 1),             // one pin: only the right turn fits
    fit_gap_mm: 0.3,                 // dry, outside: lines the parts up
    skirt: (length_mm: 15.0, gap_mm: 3.0),   // wet, inside: leads the water
    min_fall_mm: 25.0,               // nothing water falls through is narrower
    latch: (open_force_max_n: 10.0, hold_n: 100.0),
    max_slots: (strapped: 6, free_standing: 3),
)
```

A module is a row that names the joint it uses, its sizes, its print files, its weight dry and full, and
what it does: `turn_deg: 90.0` or `-90.0` for a slot's slide, `plants: 1`, `reads: ["air_temp"]`. A
**design** is a list of modules from the bottom up, so the near-side tower and the spiral are two lists of
the same parts. The game draws its tower from the same list, so a tower on the ship and the one beside
someone's bed are the same thing.

### 3.9 The other half of the honesty

What gets harder because each slot is its own module:

- **More joints.** Six where a ring tower has four. Overlaps make a joint cheap, but each is a place to get
  wrong.
- **More plastic and hours per plant** (section 3.2).
- **Fewer plants in reach.** Six, not sixteen. A second tower beside the first is the answer, not a taller
  one.
- **In return**: every print is small, so a failed one costs an evening, not a day; one broken part is one
  small print; a person can start with a single slot and add one a month.

### 3.10 What one print must prove first

Before anybody prints a whole tower. Each piece is small, and each test can fail.

| # | Piece | Print time (ours) | It passes when |
|---|---|---|---|
| 1 | **The joint**: two collars 30 mm (1.2 in) tall, full outline, with pin and latches | 2 to 3 h | They go together one way only, with no filing. The latch opens at 10 N (2.2 lbf) or less on a luggage scale. The joint holds a 10 kg (22 lb) hanging weight, and still does after 200 openings |
| 2 | **The way down and up**: one frame section with its slide, a pipe corner, and a printed bore beside it for comparison | 3 to 4 h | It prints with no supports. At 2 L (0.5 gal) a minute nothing leaves the slide. A bottle brush reaches every wet face. The bore, filled 1.1 m (3.6 ft) deep through a tube for 24 h, leaves dry paper dry |
| 3 | **The drawer and cup** | 2 to 3 h | Full of water it stands 48 h on dry paper with no mark. It pulls out at 10 N (2.2 lbf) or less with one finger. With the overflow blocked by a thumb, the water spills to the back and not the front |
| 4 | **The dry side**: pieces 1 and 2 joined, paper strips in the cable channel, coloured water poured down the inside for 10 minutes, then for 10 more with the way down half blocked | none | The paper is dry both times |
| 5 | **One real slot** on a tank, with one lettuce, for five weeks | 6 to 11 h | The plant is ready. The roots have not blocked the overflow or crossed the air gap. The drawer still slides. The person it is for has done every step sitting, and says which one was annoying |

If piece 1 fails, the band replaces the latch. If piece 3 cannot be made dry in three tries, a small
ready-made food tub sits inside a printed drawer shell, and the plan goes on.

## 4. How the plants are fed

| | Still water (Kratky) | **Trickle with a pool (this tower)** | Deep water with bubbles | Wick | Mist (aeroponic) |
|---|---|---|---|---|---|
| Moving parts | None | One pump | One air pump | None | Pump, fine nozzles, a fast timer |
| Pump or power stops | Nothing happens | **About two days** of water in each drawer (ours) | Water stays, oxygen falls | Nothing happens | Roots dry in 1 to 2 hours (practice) |
| Attention | Fill once, look now and then | A look every few days, top up about weekly | Weekly | Keep the reservoir topped up | Daily eyes on it. Nozzles block |
| Cleaning | The box, after each crop or up to every third | One drawer per harvest; the tank every 6 to 7 weeks | The tank and air stone | Tray and wick | Nozzles, chamber, tank |
| Handling | Plants in a lid over a box that stays put | Small drawers at sitting height | Like still water | Good, small | Good, until something blocks |
| Main weakness | Low and flat, not a tower | A pump to watch | Noise, another machine | Weak for big thirsty plants (practice) | Unforgiving. Makes breathable droplets |

What the sources say:

- **Still water works, and asks for nothing.** The University of Hawaii: "The entire crop of lettuce is
  grown with a single initial application of water and nutrients. Electricity and pumps are not needed."
  ([Kratky 2010](https://www.ctahr.hawaii.edu/oc/freepubs/pdf/vc-1.pdf)).
- **Without stored water, a power cut kills.** The University of Minnesota on pumped systems: "the plants
  cannot access water, and they can dry out quickly"
  ([UMN](https://extension.umn.edu/how/small-scale-hydroponics)). Oregon State on thin-film channels: pump
  failure "can lead to immediate plant wilting" ([EM
  9457](https://extension.oregonstate.edu/catalog/pub/em9457)). The pool in each drawer is our answer.
  Oregon State describes the same trick in buckets: outlets raised "to create a minimum reservoir within the
  bucket" ([EM 9456](https://extension.oregonstate.edu/catalog/pub/em-9456-hydro-hints-buckets)).
- **Mist did not grow more lettuce.** In a direct comparison it grew more root, but "the greater root growth
  did not lead to greater shoot growth": shoots of 37.8 g against 88.8 g, and 50.9 g against 96.1 g, in
  still-fed hydroponics ([Li and others, 2018](https://www.mdpi.com/2311-7524/4/4/35)). One study, one mist
  timing, but it is the reverse of the usual claim.

**So the answer, plainly: the easiest and most forgiving way to start is not aeroponic, and it is not even a
tower.** It is a still-water box. The easiest *tower* is his stack, trickle-fed, with a pool in every
drawer.

**How the same modules become aeroponic later.** Only two things change: the drawer (a spray drawer with a
low-pressure nozzle over the roots) and the timer. The frame, joint, corners, tank and dry side stay. The
pool stays under the spray, so a blocked nozzle is a nuisance and not a dead plant. It comes last, and never
for someone with weak lungs or a weak immune system without a doctor's word (section 8.4).

## 5. Handling

### 5.1 Reach

- US accessibility rules put what a seated person must reach between 380 and 1,220 mm (15 and 48 in) above
  the floor ([ADA Standards, 308](https://www.access-board.gov/files/ada/ADA-Standards.pdf)). Six slots on a
  20 L (5 gal) tank put the drawers at **520 to 1,120 mm (20 to 44 in)** and the top of the cap at 1,210 mm
  (48 in) (ours). A seventh slot would pass the limit.
- **Lying down:** no published reach limits for a person in bed were found. Our working rule: the drawers
  wanted from bed are the middle ones, between the mattress and about 0.9 m (35 in), with the tower beside
  the shoulder. This must be tried with real people, and the plan changes if it is wrong.
- A table for washing and planting: 710 to 865 mm (28 to 34 in) high suits a wheelchair ([ADA,
  902.3](https://www.access-board.gov/files/ada/ADA-Standards.pdf)). A tray across the bed works for
  planting.

### 5.2 What is lifted, and what never is

| Thing | Weight | Who, how |
|---|---|---|
| Plant in its cup | 0.3 kg (0.66 lb) | One hand, sitting |
| Drawer with its water | 0.4 kg (0.9 lb) | One hand, sitting |
| Pump cartridge | about 0.5 kg (1.1 lb) | One hand, by a tall handle |
| One frame, when washing the tower | 0.2 kg (0.4 lb) | One hand, from the top down, drawers out first |
| 1 L jug, if there is no hose | 1 kg (2.2 lb) | One or two hands |
| **Full tank** | 20 kg (44 lb) | **Nobody, ever.** It is filled and emptied where it stands |

Our limits: **0.5 kg (1.1 lb) for a one-hand job, 1.5 kg (3.3 lb) for a rare two-hand job.** Both are far
below HSE's filter, because that filter is for healthy workers.

### 5.3 Filling and emptying

- **Fill:** a hose from the nearest tap to a funnel on the base, at 0.45 m (18 in), with a float valve so it
  cannot overfill. With no tap near: a helper leaves a covered bucket of water, and a small low-voltage pump
  moves it over. With no pump: a 1 L jug, about five trips a week.
- **Empty:** the tower's own pump sends the water out through the same hose to a sink. No bending, no
  carrying.
- **Nothing is done at floor level.** The feet and strap are set once, by a helper.

### 5.4 Minutes a week

Our estimate for six slots, to be timed with a real person at rung 3:

| Job | How often | Minutes a week |
|---|---|---|
| Look (or read the app) | Most days | 3 |
| Top up by hose | Weekly | 5 |
| Check acidity with drops | Weekly | 3 |
| Harvest a plant, wash its drawer, plant the next | Once or twice a week | 9 |
| **Total** | | **about 20** |

Every 6 to 7 weeks: empty the tank, wipe it, rinse the pipe and pump, about 40 minutes. **This is the one
job to keep for a helper.** It can wait a week or two if nobody comes.

## 6. Printing it

**Sizes and time (ours).** Plastic at 1.27 g/cm3. Prusa lists 8 to 15 mm3 a second for PETG
([Prusa](https://help.prusa3d.com/article/max-volumetric-speed_127176)); 30% is added for travel and slow
layers.

| Part | Plastic | Time |
|---|---|---|
| Frame, with its slide | 167 cm3, 0.21 kg (0.47 lb) | 4 to 7.5 h |
| Drawer | 70 cm3, 0.09 kg (0.2 lb) | 1.7 to 3.2 h |
| **One slot** | **0.30 kg (0.66 lb)** | **6 to 11 h, one night** |
| Six slots | 1.8 kg (4 lb) | 34 to 64 h, about six nights |

For comparison, a published four-plant printed module weighs 216 g and a whole single tower about 2 kg
([Shaw and others, 2026](https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0346497)). It is
lighter per plant because each module holds four and the seams are filled with silicone.

**Material.**

| | Good for | Against |
|---|---|---|
| **PETG** | The choice. Takes warmth and damp ([Prusa](https://help.prusa3d.com/article/petg_2059)) | Seeps if badly printed (section 3.5) |
| PLA | Test pieces | "Low UV and temperature resistance" ([Prusa](https://help.prusa3d.com/article/pla_2062)). It can sag by a warm window |
| ASA | Outdoors in sun | "Potentially dangerous fumes (styrene)" while printing ([Prusa](https://help.prusa3d.com/article/asa_1809)). Never print it in the room where someone rests |

Use a dark or fully opaque colour: light on wet roots grows algae.

**Food contact: what is known and not known.**

- Known: the grooves between layers "are a seedbed for bacteria as they are almost impossible to clean
  properly", and Prusa does not recommend printed food containers
  ([Prusa](https://help.prusa3d.com/article/food-safe-prints_112313)). Brass nozzles can contain lead; use a
  stainless one.
- In our favour: the leaves people eat never touch the plastic. Roots and water do.
- The USDA-funded team ran its parts for two years and reports "minimal wear, signs of damage, or biofilm
  accumulation". They also say long-term food safety is not proven and that shed plastic is unstudied.
- Not found: any official study of what printed PETG gives off into plant water over years.
- So we say so on the page, and offer a way out: a ready-made food tub inside the printed shell.

**Never printed:** the tank, the water pipe and its ends, anything carrying mains power, a lamp's housing or
power supply, and the wall strap.

**Fit without tools or glue.** Every joint is overlap, key and click. The tank lid needs two or three holes
once. A printed template shows where; a helper cuts them.

## 7. Water, feeding, light and harvest

### 7.1 Water

- A lettuce uses about 3 to 4 L (0.8 to 1 gal) by the time it weighs 200 g ([Kratky
  2009](https://www.ctahr.hawaii.edu/Hawaii/downloads/Three_Non-circulating_Hydroponic_Methods_for_Growing_lettuce.pdf)).
  Spread over five weeks that is 0.1 L (3.4 fl oz) a day on average (ours). A grown one drinks more: a NASA
  chamber measured about 4 L per square metre a day at harvest (Wheeler and others, 1994, read in summary
  only), about 0.15 L for each plant at our spacing. Our own crop data says 0.18 L.
- **Six plants: 0.6 L (20 fl oz) a day, up to 0.9 to 1.1 L when all are grown.** That is 4 to 7.5 L (1.1 to
  2 gal) a week.
- **A 20 L (5 gal) tank, filled to 18 L and used down to 5 L, lasts 12 to 21 days** (ours). A week away is
  safe, and so are two weeks if the sowing is staggered. The last 5 L stay as weight and to keep the pump
  wet.
- **If the pump stops, 0.3 L in a drawer lasts 40 hours for the thirstiest plant and 72 for an average one**
  (ours). We promise 24 until the test at rung 3 shows more.
- The pump runs about four times a day for five minutes and rests at night. Each run changes the water in
  every drawer several times.

### 7.2 Feeding

- **Strength** (EC): 1.2 to 1.8 mS/cm for lettuce ([Oklahoma State
  HLA-6722](https://extension.okstate.edu/fact-sheets/electrical-conductivity-and-ph-guide-for-hydroponics.html)).
  In practice, about 1.25 g of complete dry plant food per litre (5 g in 4 L, Kratky), so roughly 5 g (0.2
  oz) a week for six plants (ours). A helper can weigh out a month of small packets in one go.
- **Acidity** (pH): aim for 6.0, and anywhere from 5.5 to 6.5 is fine for leafy plants (Kratky; Oklahoma
  State gives 6.0 to 7.0 for lettuce).
- **Drops, not a probe, to begin with.** Hawaii warns that a bad meter "can wrongly direct a grower to alter
  the pH of the growing solution, with disastrous results", and calls a drop kit "good enough for most
  growers and hobbyists".
- **No machine doses acid.** A stuck valve would kill the plants and leave a strong acid beside a bed. A
  person does it, or nobody does.
- **Plants that share a tank must like the same water.** Lettuce, basil and pak choi get along. Spinach and
  parsley want it stronger.
- No compost tea and no manure in water that feeds raw salad.

### 7.3 Light

- Lettuce needs about 12 mol of light per square metre a day in still room air. More only helps with a fan:
  "Without the air flow, we were not able to go over 12 mol/m2/d."
  ([Cornell](https://cpb-us-e1.wpmucdn.com/blogs.cornell.edu/dist/8/8824/files/2019/06/Cornell-CEA-Lettuce-Handbook-.pdf)).
  Our findings agree:
  [2026-09-26-crop-daily-light-integrals.md](../reference/findings/2026-09-26-crop-daily-light-integrals.md).
- **Energy (ours):** six plants x 0.04 m2 x 12 mol, from a grow lamp at 2.5 µmol/J (the least the
  [DesignLights
  Consortium](https://designlights.org/our-work/horticultural-lighting/technical-requirements/hort-v4-0/)
  lists), with half the light landing on leaves: **0.64 kWh a day, a 40 W lamp for 16 hours, about 235 kWh a
  year.** At 0.20 a kWh that is about 47 a year. An ordinary white bulb needs about 1.7 times as much. The
  pump adds less than 0.01 kWh a day.
- **A bright window** does part of the work for free in summer and little of it in winter. The app asks
  which one is used and never pretends.
- **Lamps stand upright beside the tower**, not above it. In the USDA-funded tower, plants at the bottom got
  15.3 mol against 19.7 at the top, and were smaller.
- **For the person:** lamps are shaded on the side facing the bed, and the eight dark hours are set to their
  sleep.

### 7.4 What it really gives

- Six plants, each ready in five weeks: 1.2 heads a week. At 150 g (5 oz) a head and 70% eaten, **126 g (4.4
  oz) a week, two bowls of salad** (ours; a serving of raw leaves is "2 cups (60 grams)",
  [MedlinePlus](https://medlineplus.gov/ency/article/002093.htm)).
- That is 0.3 of a serving a day and **about 3 kcal a day** (lettuce is 15 kcal per 100 g in
  `data/food/crop_nutrition.ron`). One full serving of salad every day takes about 20 plants.
- Herbs earn their place better: a few leaves change a meal.
- Picking outer leaves and letting the plant grow on gives more. Minnesota says leaf lettuce and herbs can
  be cut three to five times. Not counted above.
- It costs about 25 kWh per kg of lettuce under lamps (ours). A published estimate for hydroponic lettuce is
  the same: 90,000 kJ/kg, 82 times the field's ([Barbosa and others,
  2015](https://pmc.ncbi.nlm.nih.gov/articles/PMC4483736/)). The gain is freshness, trust and something
  green in the room, not energy.

## 8. Safety

### 8.1 Electricity near water

- **Nothing on the tower is above 24 V DC.** The US code's low-voltage limit for water contact is 30 V for
  steady DC (NEC 680.2, read in [IAEI
  Magazine](https://iaeimagazine.org/2013/septemberoctober-2013/fountains-and-reflection-pools/)).
- **The power supply is a certified ready-made one, high on the wall side, never under the tower.** Its cord
  hangs in a loop below the socket, so drips fall off.
- **The socket has shock protection**: a GFCI, which trips at "as little as 0.006 amperes"
  ([CPSC](https://www.cpsc.gov/s3fs-public/099_0.pdf)), or an RCD of "no more than 30 mA"
  ([HSE](https://www.hse.gov.uk/electricity/faq.htm)). Plug-in ones exist. Press its test button monthly.
- **Not sure about a socket, or it trips twice? Ask an electrician.** See [electricity and how it
  flows](../user/skills/electricity_and_how_it_flows.md) and [where your electrical work
  stops](../user/skills/where_your_electrical_work_stops.md).

### 8.2 Tipping, leaks and the floor

- **Wide feet, 0.6 m (24 in) across, and a strap at the cap.** It is not a handrail, and says so on the cap.
  A nearly empty tank tips twice as easily as a full one, so the app asks for water at 5 L.
- **The whole tower weighs about 27 kg (60 lb), less than half a person.** On its feet it loads the floor
  with 0.75 kPa (16 lb/ft2). Homes are designed for 1.44 kPa (30 lb/ft2) in bedrooms (IRC table R301.5, in
  [Washington's
  code](https://lawfilesext.leg.wa.gov/Law/WACArchive/2024/pdf/WAC%20%2051%20-%2051%20%20CHAPTER/WAC%20%2051%20-%2051%20-0301.pdf)).
  One or two are fine. A row of many is a question for a builder.
- **Every leak we can design falls into the tank.** The worst case left is a split tank: up to 18 L on the
  floor. So: a tray under it, and a leak pad that stops the pump.
- **The filling hose is never left running alone.** The float valve is a second defence, not the first.

### 8.3 Damp and mould

This was the surprise. **Nearly all the water the plants drink goes into the room's air** (practice).

| In a closed 30 m3 (1,060 ft3) bedroom | Water a day | Dampness added (ours) |
|---|---|---|
| 2 to 3 plants | 0.3 L | about 5 points |
| **Six plants** | 0.6 L | **about 10 points, 14 when all are grown** |
| Sixteen plants | 1.6 L | about 26 points |

(Air changing once every two hours, 20 °C. Real rooms do better or worse.) The US EPA says to stay "below 60
percent (ideally between 30 and 50 percent)"
([EPA](https://www.epa.gov/mold/brief-guide-mold-moisture-and-your-home)). So **a bedroom starts with two or
three slots**, the room's dampness is one of the first readings we show, and six go in a room with an opened
window or a fan. See [ventilation, damp and mould](../user/skills/ventilation_damp_and_mould.md).

### 8.4 Breathing: mist and Legionella

- Legionella bacteria grow best at 25 to 45 °C (77 to 113 °F) in standing water and slime, and reach people
  in droplets small enough to breathe. Most at risk: people over 50, smokers, and people with lung disease,
  weak immunity, diabetes, kidney or liver failure, or cancer
  ([CDC](https://www.cdc.gov/legionella/causes/index.html)).
- It has happened with food misting: an outbreak in 1989 was traced to a grocery store's mist machine
  ([CDC](https://www.cdc.gov/mmwr/preview/mmwrhtml/00001563.htm)).
- We found no study of Legionella in home hydroponic towers. That means nobody looked where we could see,
  not that it is safe.
- **So this tower trickles inside closed walls and makes no mist.** Water is kept under 25 °C (77 °F), which
  lettuce wants too.
- **The spray drawer is not published until a dated finding is written** in `docs/reference/findings/`.
- **Anyone with weak lungs or a weak immune system asks their doctor before having any water-growing system
  in the room they sleep in.** CDC's hospital guidance keeps plants away from such patients
  ([CDC](https://www.cdc.gov/infection-control/hcp/environmental-control/environmental-services.html)).

### 8.5 Eating the leaves

- **Indoors is not automatically clean.** A 2021 Salmonella outbreak was traced to greens from an indoor
  hydroponic greenhouse
  ([FDA](https://www.fda.gov/food/outbreaks-foodborne-illness/factors-potentially-contributing-contamination-packaged-leafy-greens-implicated-outbreak-salmonella)).
- Wash hands before touching plants. Keep root water off the leaves. Rinse the leaves. Do not grow raw
  sprouts in it.
- With weak immunity, CDC says greens that are "washed and then cooked are safest"
  ([CDC](https://www.cdc.gov/food-safety/foods/weakened-immune-systems.html)).
- **On warfarin, keep vitamin K about the same every day**
  ([NIH](https://ods.od.nih.gov/factsheets/VitaminK-Consumer/)). Ask the doctor before eating many more
  greens. Ask too with kidney disease.

### 8.6 Cleaning

- Soap, a brush, a rinse. Then 1 tablespoon of household bleach in 1 gallon of water (15 mL in 3.8 L), and
  let it dry ([UMN](https://extension.umn.edu/how/small-scale-hydroponics)). Cool water only: hot water
  bends PETG.
- **The bottle that lowers pH is an acid. Acid and bleach together make a poisonous gas.** They are kept in
  different rooms, and never used on the same day. See [soap, lye and
  cleaning](../user/skills/soap_lye_and_cleaning.md).

## 9. Automation and monitoring

**Everything here is optional.** With no electronics the tower is a pump on a plain plug-in timer, a clear
strip in the tank to see the level, and a weekly reminder in HumanityOS. That is the simplified mode, and it
is complete. No AI is used anywhere in this plan.

### 9.1 Which readings matter

| Order | Reading | Why | Simplest way |
|---|---|---|---|
| 1 | **Water reached the top** | Catches a dead pump, a blocked pipe, an empty tank and a pulled plug, all in one | A float in the cap |
| 2 | **Water left in the tank** | The most common job | One float switch at 8 L. Later a scale under the tank, which also shows how much the plants drink |
| 3 | **Leak on the floor** | Stops the pump | A pad |
| 4 | **Dampness and warmth of the room** | Mould, and the person's comfort | One small sensor |
| 5 | Water temperature | Over 25 °C is bad for roots and good for germs | On the level stick |
| Later | Strength (EC) | Useful, slow to change | On the level stick |
| Later | Light | The timer already knows | A clip |
| Last | Acidity (pH) | Probes drift and need care. Drops are better at first | Drops, typed into the app |

"Pump running" is not on the list because it can lie: a pump can run with nothing reaching the plants.
Reading 1 tells the truth.

### 9.2 Open hardware and firmware compared

| Option | Publisher | Licence, as quoted | Fit |
|---|---|---|---|
| **ESPHome** | ESPHome, listed by the [Open Home Foundation](https://www.openhomefoundation.org/projects/) | "The C++/runtime codebase ... are published under the GPLv3 license. The python codebase and all other parts of this codebase are published under the MIT license." ([LICENSE](https://raw.githubusercontent.com/esphome/esphome/dev/LICENSE)) | **Best first choice.** A tower is one text file. Its web interface gives plain readings with no cloud |
| Tasmota | arendst | GPL-3.0 | Good for smart plugs. Less natural for our own rules |
| ESPEasy | letscontrolit | "either version 3 of the License, or (at your option) any later version" (GPL) | Works. Set up by hand in a web page |
| Mycodo | kizniche | GPL-3.0 | A whole growing system on a small Linux computer. More than one tower needs |
| Home Assistant | home-assistant | Apache-2.0 | A bridge for people who already run it. Never required |
| Our own, on esp-hal | esp-rs | MIT or Apache-2.0 | Smallest, all ours. Later, only if ESPHome gets in the way |

Boards: any small Wi-Fi board of the ESP32 kind. Some are open hardware. One example is Olimex's ESP32-POE:
"Hardware is released under Apache 2.0 License" ([README](https://github.com/OLIMEX/ESP32-POE)). The plan
never depends on one maker: boards are rows in `data/sensors/boards.ron`.

**A trap already found.** ESPHome restarts the board after 15 minutes when nothing is connected to it:
`reboot_timeout` is 15 minutes for both the network link and Wi-Fi
([ESPHome](https://esphome.io/components/wifi/)). A tower must not care whether HumanityOS is open. Our file
sets both to zero, and **the pump's timetable lives on the board and never waits for a network.**

### 9.3 How a reading reaches HumanityOS

- **HumanityOS asks; the board answers.** On the person's own network, by a plain local web request. Nothing
  leaves the home. Because the app never listens, Windows Firewall has nothing to ask.
- The board needs a password for anything beyond reading. ESPHome's `digest` sign-in "Sends only hashes,
  keeping the password off the network" ([ESPHome](https://esphome.io/components/web_server/)).
- **The open format:** the roadmap's sensor protocol should not be invented. [SenML, RFC
  8428](https://www.rfc-editor.org/rfc/rfc8428.txt) is an existing internet standard for exactly this: small
  JSON readings with names and units. We read SenML and ESPHome's own format, and any other maker's as a
  data row.
- **Setting it up is one button.** The board plugs into the computer by USB, HumanityOS writes the program
  and the Wi-Fi name onto it, and nobody types a command.
- **The phone and the website.** Two platform rules apply, and the screen says so: Android 17 makes an app
  ask permission before it may reach devices at home
  ([Android](https://developer.android.com/privacy-and-security/local-network-permission)), and Chrome asks
  before a website may ([Chrome](https://developer.chrome.com/blog/local-network-access)). So the computer
  at home reads the tower and passes readings to the person's other devices as sealed notes to themselves
  ([device-mesh.md](device-mesh.md)). The website shows those.

### 9.4 Warnings that come in time

Each is a row in `data/real_towers/warnings.ron`: a condition, plain words, and **one** thing to do. The app
works out the hours left from the pool and how fast the plants have been drinking.

| What happened | What the person reads | Time left |
|---|---|---|
| No water at the top when expected | "The tower's pump did not run at 14:00. The plants are fine until about tomorrow evening. Check that the plug is in." | about a day, or more |
| Tank at 8 L | "The tower needs water in the next two days. Open the filling hose until it stops." | 3 to 5 days |
| Tank at 5 L | "Fill the tower today." | 1 day, then the pump rests |
| Leak pad wet | "There is water on the floor by the tower. The pump has stopped. The plants are fine until tomorrow. Mind your step." | about a day |
| Room above 60% damp for 6 hours | "The bedroom is getting damp. Open a window for a while." | days |
| Water above 25 °C | "The tower's water is warm. Move the lamp back or shade the tank." | days |
| Nothing heard for an hour | "HumanityOS cannot see the tower. It keeps running by itself. Check it when you can." | not urgent |

Rules: no warning without something to do. Quiet hours are kept, because all of these can wait until morning
except water on the floor, which is told at once. With consent, the same line goes to one chosen helper as a sealed message, so a person who cannot
get up does not have to explain it.

## 10. In HumanityOS

### 10.1 Where it lives

**A tower is a thing in [Stuff](stuff.md), not a new page.** Its card shows one tile per slot (the app's
tile grid): what is growing, days to harvest, and one line at the top that says "All well" or the one thing
to do. Below: water left in days, last run, room dampness. It is a real thing and sits with a person's real
life; the game's towers stay under Play ([two-realities.md](two-realities.md)).

### 10.2 What must work from bed

Everything in the app can be done one-handed from a phone: read the state, pause the pump, mark a slot
harvested, ask a helper. Large targets and few words. Nothing that needs two fingers.

### 10.3 Data, not code

| File (planned) | Holds |
|---|---|
| `data/real_towers/joint.ron` | The joint (section 3.8) |
| `data/real_towers/modules.ron` | Every module: size, weight, print files, what it carries |
| `data/real_towers/designs.ron` | Towers as lists of modules, and their parts, each marked printed, scavenged, ready-made or homemade, with what works without it |
| `data/real_towers/crops.ron` | Which plants suit it, by id from `data/plants.csv`: spacing, light, strength, acidity, days |
| `data/real_towers/warnings.ron` | Section 9.4 |
| `data/sensors/kinds.ron` | Kinds of reading: name, unit, sensible range |
| `data/sensors/boards.ron` | Boards and how to read each |

Words go in `data/i18n/en.json`. The print files travel as a downloadable pack
([downloadable-packs.md](downloadable-packs.md)) and open in the app's model viewer
([model-viewer.md](model-viewer.md)). Native first; the website mirrors it.

### 10.4 The game uses the same modules

Once the real slot works, the game gets a third tower made from the same design file. How it differs from
the two there now:

| | Game towers now | The real one |
|---|---|---|
| Height | 1.9 and 2.4 m (6.2 and 7.9 ft) | about 1.2 m (4 ft) with its tank |
| Shape | A smooth spiral, 6 and 2.5 turns (`helix_turns`) | Quarter turns: side to side, or a square spiral of 1.5 turns |
| Plants | 50 | 6 |
| Feeding | Mist | Trickle with pools |
| Crops together | 32 varieties | Those that share one strength and acidity |
| Medicinal plants | Yes | No. Several interact with medicines |

The game's two may stay as the ship's own kind. Whether they should become honest about sharing one tank
among 32 crops is for [self-sufficiency.md](self-sufficiency.md).

## 11. The rungs

Each is useful alone and is checked before the next.

| Rung | What a person has | What HumanityOS needs | How we know it works |
|---|---|---|---|
| **0. The still-water box** | Two to four lettuces in the lid of a dark box. No printer, pump or power beyond a window or lamp. Filled once | A how-to with its timers. A "salad box" added as a thing in Stuff with a harvest date and a reminder | Someone who never grew anything eats a salad from it in 6 to 7 weeks |
| **1. The test pieces** | Proof of the joint, channel, drawer and dry side | A how-to for each piece, a place to record results | Section 3.10, pieces 1 to 4 |
| **2. One slot** | One plant in a real slot on a tank, fed by a pump on a plug-in timer | `joint.ron`, `modules.ron`, the print files as a pack | Piece 5: five weeks, one lettuce, one honest person sitting down |
| **3. The tower** | Three slots, then six. Lamp, feet, strap. The pump runs only about 20 minutes a day, so drawers are opened between runs | The tower's card in Stuff: slots, dates, weekly jobs. No electronics | **Pump off for 24 h on purpose, no wilting, then 48.** Weights, forces and minutes measured against section 5 |
| **4. Watching** | Warnings on the phone before anything wilts. The screen box and its big pause button | Reading a board, sensor kinds, warnings, notices, the watch duty in the base service, USB setup | Each warning is caused on purpose (plug pulled, tank low, pad wet) and must arrive with the right words and time |
| **5. Helping** | Pause and run from the app. A chosen helper gets the same line. How much the plants drink, week by week | Commands with a password; the sealed helper message; the scale under the tank | With HumanityOS shut for a week the tower runs unchanged |
| **6. More kinds** | The full spiral, stacked from the same prints, with its turning ring. Other people's modules and designs. The game's tower from the same file | Sharing of designs; the game mirror | A stranger's module fits a tower it was never tried on |
| **7. Mist, if wanted** | The spray drawer | One more module row | Only after the dated health finding. Nozzle blocked on purpose: the pool carries the plant |

If a person has no printer: rung 0 is complete without one. A library, school or neighbour with one can
print a slot in a night.

## 12. Other people's work, licences and patents

- **The closest design is Shaw and others, 2026**: printed, stackable, four plants a module. The paper is
  CC0, free for any use. **Its print files are not**: they carry the [CC BY-NC-SA
  4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/) licence on [NIH
  3D](https://3d.nih.gov/entries/3DPX-021941), and "NC" (no commercial use) does not fit this project's
  licences. We learn from the paper and draw every part ourselves.
- **Printed towers with bayonet joints already exist** on model sites. We could not read their pages or
  licences, so nothing is taken from them.
- **The OpenAT Design Guide** is "licensed under the CC BY SA 4.0 License". We quote it and credit Neil
  Squire / Makers Making Change.
- **Patents found so far** (Google Patents; its status line is an assumption, not a legal conclusion, and
  neither is this):

| Patent | About | Status shown |
|---|---|---|
| US 10,136,594 B2 | Aeroponic column hung from above on a turning shaft | **Active, to 2036-05-03.** Ours stands on its tank and hangs from nothing. The optional turning ring is checked against it first |
| US 9,968,039 B2 | Tower tube with clip-in cups | Expired, fee related |
| US 10,791,688 B2 | Net cup holder for vertical towers | Expired, fee related |
| US 9,468,154 B2 | Tower planter on a support pipe | Expired, fee related |
| US 6,840,008 B1 | Self-aligning stacked growing containers | Expired, lifetime |
| US 8,505,238 and US 8,250,809 | Aeroponic growing systems | Expired, fee related |

**Gate: before any print file is published, a dated finding in `docs/reference/findings/`** covers patents
and the health question, read from the primary sources.

## 13. Questions for the operator

1. **May the plant sit in a drawer that slides out, so the module itself stays in the stack?** It is your
   design with one part made separate. Recommended: yes. Without it, reaching the lowest plant means lifting
   4.8 kg (10.6 lb).
2. **The spiral: the water slides down a quarter turn in each module, and the plants stay on the near
   side?** The same parts also stack as a full spiral with plants all round, for someone who can walk round
   it or turn it. Recommended: build the near-side one first, then stack the spiral from the same prints.
3. **Water up through one smooth pipe hidden in a covered corner, not through the printed walls or the
   middle?** No hose shows any of the three ways. Recommended: the corner, because the pipe comes out
   sideways to be washed.
4. **Trickle with a small pool first, mist last and only as an extra?** Recommended: yes. A stopped pump
   then costs nothing for a day or more.
5. **Should the print files be free for anyone to use, change and sell, with no conditions?** That is CC0,
   the rule for everything in `data/` ([LICENSING.md](../../LICENSING.md)). Recommended: yes. A village or a
   small shop could then make towers for others.

## 14. What we do not know yet

- Every weight, force and time of our own parts. Section 3.10 is how we find out.
- How far a person lying down can comfortably reach. No published figure was found.
- How long roots last without mist. Growers say an hour or two; nobody we found measured it.
- The narrowest safe channel for roots. Ours is a rule of thumb.
- What printed PETG gives off into plant water over years.
- Whether home towers of any kind carry a Legionella risk.
- Whether refilling a drawer after a long stop harms the air roots. Hawaii warns that raising the water in
  still systems "will cause the plant to 'drown'". The 48-hour test at rung 3 looks for exactly this.
