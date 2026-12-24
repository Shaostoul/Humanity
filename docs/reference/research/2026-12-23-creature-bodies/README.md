# Bodies for species made from parts: shape, skin, steps (2026-12-23)

Asked before rung 6b of [the plan for alien invasions](../../../design/alien-invasions.md) (section 10) was begun: what would a
2030 release use for endless animals of one body plan, and what of it can this project make well? Answered by the
fidelity-expert agent from the code and from papers. Nothing was started in the game for it, so nobody has seen the figures
on the screen. What was only read in part is said below, and a number marked (J) is judgement.

## Fix first: the legs are too short for the speeds

(Done the same day: `data/species/rules.ron`, and the test `its_legs_carry_it_as_fast_as_it_goes`.)

- In 6a a four-legged body stands on legs of half a body size. Real mammals' hind limbs are far longer: 0.151 x M^0.37 metres
  (Kilbourne and Hoffman 2013, their fit turned into metres and kilograms), 0.69 m at 60 kg.
- An attacker moves at up to the player's running speed. By the rule for steps below, a crawler of 35 kg at 4 m/s would have
  0.8 feet on the ground on average, and 0.4 at 9.5 m/s. No way of placing feet can hide that.

## Shape

- **A body grown round a skeleton, with hard parts on sockets.** The sheet gives the skeleton; tapered capsules for bone, muscle and
  fat are laid round it, blended as a distance field, and turned into one mesh for each species, once, beside the game
  (surface nets). That has no seams at any number of legs, and gives the skinning weights and the coarser meshes for far off. Skull, jaw,
  eyes, teeth, claws and plates are made by script and sit on sockets.
- Stretching ready-made meshes breaks at the joints. Infinigen (BSD-3) builds many animal parts from tubes with numbers, and warns
  that random shapes come out lumpy: vary proportions that have a name, nothing else.
- All of one attack are one species, so thirty of them share one mesh.

## Skin

One colour picture and one surface picture (openness, relief, roughness) for each species, 1024 across, drawn with the material models use
already (type 30), so probably with no new shader (J). There is no sheen, no light through skin and no clear coat in the renderer yet.

| Skin | What makes it read |
|---|---|
| All | a darker back and a paler belly, dark creases, dirt on the feet |
| Bare hide | creases across the joints; roughness 0.45 to 0.65 |
| Scales | overlapping rows, small on legs and face, large on the back; glossy middles, dark gaps |
| Horn plates | real shapes, each fixed to one joint so that it never bends |
| Slime | darker colour, roughness 0.08 to 0.2, broad soft relief |
| Fur | 300 to 600 tufts on cards over a shaded undercoat, with the hair shading there is (type 26). A broken outline with a lit rim is the cue. Not shells: 16 layers run the surface shader 16 times |

## Steps, one rule for any number of legs

M in kilograms, v in metres a second, L the reach of a leg in metres:

```
swing_s = 0.149 * M^0.13
S       = 2 * L * sin(28 deg)       ground covered while a foot is down
duty    = S / (S + v * swing_s)     share of the time a foot is down
freq    = v * duty / S
left and right are half a step apart; each leg follows the one behind it by
          min(0.5, 1 - duty) with 2 or 3 pairs, by 0.14 with 7
```

- With real leg lengths at 12, 60 and 300 kg this comes within 5% of Heglund and Taylor 1988 at a trot (3.35 x M^-0.13 a second at
  1.09 x M^0.222 m/s) and within 9% where a trot becomes a gallop. Their abstract and others' quotations were read, not the paper.
  The 28 degrees and the swing are fitted (J).
- A swing of one length, a stance that varies, and a wave from the back to the front: DeAngelis and others 2019 (flies). The
  scheme for any number of legs: Chong and others 2021. Many legs: Diaz and others 2023 measured a foot down half the time, each 0.14
  of a step after the next, which shows one whole wave along seven pairs. Six legs: a cockroach steps about as often as a mammal of its
  mass would (Full and Tu 1990, the abstract); up to 200 kg is a guess (J).
- Four legs gallop above about 1.67 x M^0.216 m/s, which is 1.7 x sqrt(g x the hips' height) within a twelfth from 12 to 300 kg. In a transverse
  gallop the second foot of a pair lands less than half a step after the first, and the first hind foot more than half a step after the first
  forefoot (Maes and Abourachid 2013, the text; their measured figures are in pictures that were not read). Used: hind feet at 0 and
  0.2, forefeet at 0.35 and 0.55 (J).
- **A top speed the legs can do:** v at most S (1 - d) / (d x swing_s), with d the least share of the time a foot is down: 0.3 on four legs,
  0.4 on more (J). That gives 5.9 m/s to a prowler of 60 kg with real legs, and 2.7 to a crawler of 35 kg.
- **Where a foot is put:** where the hip will be half a stance from now, and a little further when it is speeding up (Raibert's rule), on the
  ground that is there. It stays in that place of the world until its turn comes, and steps early if the leg cannot reach.
- **Speeding up and turning:** heavier land animals do both more slowly. Acceleration goes as M^-0.139 in running animals, and the
  fastest turn as M^-0.244 over 46 species of every kind (Cloyed and others 2021, read; their theory says -0.33). Most of those they had
  turning figures for swim, so only the powers are used. 8 m/s in a second and 5 radians a second at 60 kg are judgement (J).
- **The body** bobs 2 to 4 cm, pitches as it speeds up and slows, leans into turns, and its back waves with the legs.
- **Struck:** a push at the joint and one step to catch itself. **Dead:** the feet let go, the joints fall for about a second, then it lies still.

## What looks false, worst first

1. Feet that slide or whirr. 2. No weight. 3. A stiff trunk with a head bolted on: the head keeps steady and looks at what it is after, tail
and belly lag. 4. Thirty that step together: each its own moment, 8% of size either way, tint and scars.

## What it costs (estimated from what the people cost, measured)

Thirty near: 0.4 to 0.7 ms on the processor; on the graphics card under 0.1 ms to move the skins and 0.3 to 0.6 ms to draw; fur close
up may be over 1 ms and has to be measured. About 7 MB of pictures a species. Built while the attack's warning runs.

| Distance | Mesh | Movement |
|---|---|---|
| 0 to 15 m, the nearest 16 | 8,000 points, all tufts | everything, every frame |
| 15 to 40 m | 2,500, a third of the tufts | the same steps, 15 to 30 times a second |
| 40 to 150 m | 600, no tufts | a recorded cycle |

## Licences and patents

- SMAL+ is for non-commercial use, and base SMAL's terms were not settled: use neither. AI4Animation's dog recordings are CC BY-NC: not usable.
- US patent 7,789,758 (Electronic Arts) is about sharing creatures that players made, not about animating them. It and six others:
  [the finding of 2026-12-23](../../findings/2026-12-23-creature-patents.md). None is used by this plan, with four lines not to cross.

## Sources

[Kilbourne and Hoffman 2013](https://pmc.ncbi.nlm.nih.gov/articles/PMC3832634),
[DeAngelis 2019](https://pmc.ncbi.nlm.nih.gov/articles/PMC6598772),
[Chong 2021](https://arxiv.org/pdf/2112.00662),
[Diaz 2023](https://crablab.gatech.edu/pages/publications/pdf/Diaz_et_al_2023_JEB.pdf),
[Heglund and Taylor 1988, a summary](https://www.originalwisdom.com/tracking-literature/1988-heglund-taylor-speed-stride-frequency-energy/),
[the gallop's numbers](https://journals.physiology.org/doi/full/10.1152/advan.00045.2013),
[Maes and Abourachid 2013](https://journals.biologists.com/jeb/article/216/12/2257/11423/Gait-transitions-and-modular-organization-of),
[Cloyed 2021](https://doi.org/10.1002/ecy.3369),
[Raibert's rule, as quoted](https://arxiv.org/pdf/1909.06586),
[Infinigen](https://arxiv.org/pdf/2306.09310),
[the patent](https://uspto.report/patent/grant/7,789,758).
