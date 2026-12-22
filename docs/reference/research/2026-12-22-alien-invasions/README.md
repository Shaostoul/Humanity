# Alien invasions: the species test and the sums (2026-12-22)

The arithmetic behind [the plan for alien invasions](../../../design/alien-invasions.md). Two scripts,
neither of them game code:

- `species.js`: 117 test parts in twelve slots and five families, drawn from a seed by tags. A second
  set of 144 parts makes the plan's five other forms of existence (its section 2.8), kept apart so that
  the first five draw exactly what they drew before. It
  checks that no seed gets stuck, that every species has at least two kinds of answer, counts every
  legal part list, and tries 5,000 attacks in a row under the "not like the last five" rule.
  `node species.js 100000 3,17,21,26,41 1,2,6,8,11` prints the plan's five examples, then one of each
  other form.
- `figures.js`: how fast air leaves through a hole, the spinning hull, bytes for each player, two
  crews fighting, the size of a species sheet, and what a hole does to raiders on a dead station.

Results on 2026-12-22:

| What | Result |
|---|---|
| Seeds that got stuck, of 100,000 | 0 (365 before a plain "pain" was added to the fears for species nothing else fitted) |
| Kinds of answer (fight, hide, place, end) | two: 2.9%; three: 29.1%; all four: 68.0% |
| Species with only an emptied lock or a cold room for their second kind of answer | 279, drawn again (the ship cannot empty a hall: ship-life-support.md 13.3) |
| Every legal part list | 71,657,558, of which animal-like 61.6 million and the other four 1.9 to 3.0 million each |
| Different at a glance (body, skin, movement, weapon, mind) in 100,000 seeds | 7,824 |
| Draws thrown away by the "not like the last five" rule | 0.19 an attack, 4 at worst |
| A species sheet as JSON | 1,154 bytes in the middle, 1,272 the largest |
| Air through a hole at 20 C and one atmosphere | 239 kg a second a square metre, 119 m3 with 0.6 for a rough edge |

The other forms of existence, by the same tests:

| What | The five other forms | All ten together |
|---|---|---|
| Seeds that got stuck, of 100,000 | 0 | 0 |
| Kinds of answer: two, three, all four | 8.3%, 21.5%, 70.2% | 5.5%, 25.3%, 69.2% |
| Every legal part list | 94,804 | 71,752,362 |
| Different at a glance in 100,000 seeds | 296 | 7,294 |
| Draws thrown away by the "not like the last five" rule | 0.53 an attack, 10 at worst | 0.14, 4 at worst |

So the other forms add rules, not numbers, and the plan makes them rare. "All ten together" draws every
family equally often, which is why it shows fewer looks than the five bodies alone.

What the test does not show: whether a species looks right, moves right or is any fun. Its parts,
weights and the shares taken off speed are this note's own judgement.

Sources, with what was read of each: the plan's
[section 12](../../../design/alien-invasions.md#12-where-the-numbers-come-from).
