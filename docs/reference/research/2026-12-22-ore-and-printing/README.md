# Ore and printing: the sums (2026-12-22)

The arithmetic behind [ore-to-parts.md](../../../design/ore-to-parts.md). The sources, with what each
says and where, are in the dated finding
[2026-12-22-real-ore-and-printing.md](../../findings/2026-12-22-real-ore-and-printing.md).

| Script | What it works out |
|---|---|
| `rock-to-things.js` | the grams of 32 elements in a tonne of five common kinds of meteorite and an iron one, the tonnes of rock for a kilogram of each metal, and what a 100 m asteroid holds |
| `chain-sums.js` | a home refinery's year, the rock behind a hammer, a wire, a ring and a spoon, the least energy to melt steel, each hauler's largest load, a bead pipe's flow, and what the ship's yard must lay in an hour |

Run either with `node`; both print and write nothing.

## What the forms were chosen from

The question was which shapes of material a future home and ship should standardise on. The feeds that real
printers use today, and why each was kept, left for later or dropped:

| Feed | Read in the finding | Verdict |
|---|---|---|
| Coarse metal grain | F9 | **the standard**, as beads: pours, does not burn, strong parts, and closest to the operator's "bearings" |
| Wire | F6 to F8 | kept: the operator's "filament", the fastest open-air method, and needed as wire anyway |
| Fine powder | F6, F10 | kept for the finest parts and ceramics: it burns and is bad to breathe, so never the standard |
| Rod, bar, foil, strip | F10 | kept as one form: the forge and the mill need it too |
| Plastic pellets | F11 | kept: 15 times a filament printer's rate, and no spool to wind |
| Plastic filament | F11 | dropped as its own item: pellets do its work, and a fine nozzle takes them |
| Molten metal | F10 | the yard's and the dock's only: it saves melting twice, and cannot be stored |
