# What a hole does to the ship's air, and what should shut (2026-12-22)

The sums behind [ship-life-support.md](../../../design/ship-life-support.md) section 13. The operator,
2026-12-22: "I guess we should plan for that in the ship design. Like shutters or something that can seal
the area in the event of decompression?"

Run them: `node docs/reference/research/2026-12-22-ship-sealing/sealing.js`

## What was found

1. **The ring is its own tank.** 2.09 billion m3 lose their air to a 1 m2 hole in 75 days (to 70 kPa).
2. **A shut hangar is the dangerous place.** 39,325 m3 with a 16 m2 hole is at 70 kPa in 8 seconds. Left
   open to the hall and the ring, it stays within a few kPa of normal.
3. **A deck cannot have a vacuum under it.** One atmosphere is 101 kN/m2, and the deck's ordinary load is
   31. Two DC-10 floors failed this way in 1972 and 1974.
4. **Openings of 2.2 times the hole's area** keep the difference under 5 kPa.
5. **The wind is dangerous only near the hole:** 15 m/s or more within 1 m of a 1 m2 hole, 4.5 m of a 16 m2
   one, 11 m of a 100 m2 one.

## How it is worked out

- Air leaving to space goes as fast as it can (choked flow, the NASA Glenn equation), times 0.6 for a
  rough edge (a judgement, the same as the invasion plan's). It comes to 119 m3 a second through each m2.
- The air is taken to stay at 20 C. Fast emptying really cools it, so small rooms last a little longer than
  the table says.
- The wind near a hole assumes air drawn evenly from a half sphere. It means nothing closer than about the
  hole's own width, where the script's figures pass the speed of sound.
- The pressure left in a fed hall is the ordinary flow of air through an opening, without the small
  correction for its getting thinner on the way.
- Sizes: the ring's from the generator (section 12.2 of the design), the halls' from home-grid.md section 7
  and 12.5, the lock's from master plan 3.22.16. 473 homes over a hall is 17,055 over 36 halls.

## Checked against

The invasion plan's own sums ([figures.js](../2026-12-22-alien-invasions/figures.js), written apart from
these) give the same 119 m3 a second and the same times for the ring, the hall and the hangar.

## Not found, or not read

- The FAA's pages (its lessons-learned page on the 1974 crash, and AC 61-107B on time of useful
  consciousness) refuse automated reading. Wikipedia's pages, which cite them, were read instead.
- The SOLAS regulation itself was not read, only the IMO circular whose checklist restates it.
- NASA's own pages on Mir's 1997 collision had moved or did not mention the cables.
- No source was found for how hard the air's rush is on a crowd in a doorway; the wind figures are derived.
