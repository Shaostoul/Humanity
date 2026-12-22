# Alien invasions: the species test and the sums (2026-12-22)

The arithmetic behind [the plan for alien invasions](../../../design/alien-invasions.md). Two scripts,
neither of them game code:

- `species.js`: 117 test parts in twelve slots and five families, drawn from a seed by tags. It
  checks that no seed gets stuck, that every species has at least two kinds of answer, counts every
  legal part list, and tries 5,000 attacks in a row under the "not like the last five" rule.
  `node species.js 100000 3,17,21,26,41` prints the plan's five examples.
- `figures.js`: how fast air leaves through a hole, the spinning hull, bytes for each player, two
  crews fighting, and the size of a species sheet.

Results on 2026-12-22:

| What | Result |
|---|---|
| Seeds that got stuck, of 100,000 | 0 (365 before a plain "pain" was added to the fears for species nothing else fitted) |
| Kinds of answer (fight, hide, place, end) | two: 2.9%; three: 29.1%; all four: 68.0% |
| Every legal part list | 71,657,558, of which animal-like 61.6 million and the other four 1.9 to 3.0 million each |
| Different at a glance (body, skin, movement, weapon, mind) in 100,000 seeds | 7,824 |
| Draws thrown away by the "not like the last five" rule | 0.19 an attack, 4 at worst |
| A species sheet as JSON | 1,154 bytes in the middle, 1,272 the largest |
| Air through a hole at 20 C and one atmosphere | 239 kg a second a square metre, 119 m3 with 0.6 for a rough edge |

What the test does not show: whether a species looks right, moves right or is any fun. Its parts,
weights and the shares taken off speed are this note's own judgement.

Sources, with what was read of each: the plan's
[section 12](../../../design/alien-invasions.md#12-where-the-numbers-come-from).
