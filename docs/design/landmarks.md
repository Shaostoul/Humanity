# Landmarks on Earth: the things people know a place by

**Status:** first rung written 2026-12-26: a kit for bridges, and the Hood Canal Bridge made with it. Not looked at in the game yet.
**Code:** `crates/humanity-terrain/src/landmarks.rs` (the kit), `src/engine/landmarks.rs` (drawn). **Data:** `data/landmarks/*.ron`.
**Checked against the code:** 2026-12-26.

The operator, 2026-12-26: "Key large landmarks like that would make it very identifiable to people": the Space Needle, the floating
bridges and the two Tacoma Narrows bridges.

## 1. The rules

- **A landmark is a file** with a place on Earth, like a town hall. A new one of a kind we have is a new file and no code.
- **Built by us from published numbers.** No drawing, model or photograph is copied. A number nobody has published is marked in the
  file as our estimate.
- **Nothing stands twice.** The file names the map's own roads it replaces; those along its line are left out of the map there.
- **Real names, with care.** Bridges may be shown and named freely. The Space Needle may too, under conditions: one part of its
  city, never our emblem, never on goods or as a file to print, no picture on its surface, and the line "Space Needle is a
  registered trademark of Space Needle LLC, which has no part in HumanityOS." in the credits. The legal finding of 2026-12-26 on
  real landmarks as 3D models has the sources.

## 2. The bridge kit

A bridge is a straight line between two places, cut into parts from one end to the other. Each part says how long it is, how high
its road lies where it begins and ends, and what carries it: **piers**, a **truss** beside the road, or **pontoons**, on which the road stands
on columns or on walls. The deck, its barriers and its lines run over all of them. The line follows the bend of the water.

The Hood Canal Bridge comes first: 2,406 m on the map, 2,392 m by the state's numbers. Its road leaves a bank 17.4 m high in the
east and meets the land at 6.6 m in the west, by the map's own ground, and a test holds both ends to it. The state gives 50 feet of
room under the east span, and the bank is only 7 feet higher than that, so the truss must stand beside the road and not
under it.

Its concrete is gray and has the joints and mottle of a poured surface; near the water it is darker and stained. Within 700 m it has
its fine things: a railing on posts over the barriers, joints across the deck, curbs and bollards on the pontoons.

**Cost:** made once on a worker when you come within 30 km; a test holds it under 3.5 MB a bridge, fine things included.

## 3. Rungs

1. The kit and the Hood Canal Bridge.
2. Seen in the game, from the air and from the shore, and corrected.
3. SR 520 and the two I-90 bridges at Seattle: three files, and a kit that carries two roads side by side and a path.
4. Hanging bridges: towers, cables and hangers from numbers. The two at the Tacoma Narrows first.
5. The Space Needle, under the conditions above.
6. A road you can stand and drive on, lamps along it, and the draw's control houses.
