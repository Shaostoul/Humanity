# Buildings from map footprints: what exists, and what we do (2026-12-26)

Asked by the plan before rung 8 of [whole-Earth maps](../../../design/whole-earth-maps.md) starts: compare the open programs that
already make 3D buildings from OpenStreetMap footprints. Licences and dates are as GitHub showed them on 2026-12-26.

| Program | Licence on GitHub | Language | Last change | Fit |
|---|---|---|---|---|
| [OSM2World](https://github.com/tordanik/OSM2World) | MIT | Java | 2026-12-23 | A converter to 3D files, run ahead of time. Not something a game asks each frame. |
| [Streets GL](https://github.com/StrandedKitty/streets-gl) | MIT | TypeScript | 2025-08-21 | The nearest to what we need: a live 3D map. For a browser, tied to its own renderer. |
| [OSM Buildings](https://github.com/OSMBuildings/OSMBuildings) | not a standard one | JavaScript | 2021-04-29 | A viewer; not worked on for five years. |
| [Blosm](https://github.com/vvoovv/blosm) | none named | (Blender) | 2026-12-10 | An add-on for Blender, for scenes made by hand. |
| [City4CFD](https://github.com/tudelft3d/City4CFD) | AGPL-3.0 | C++ | 2026-11-15 | Needs laser scans; made for wind studies. |

**What we do: our own, in our own code.** None is a Rust library that takes a footprint and gives back walls and roofs, and
the part we need is small. OSM2World and Streets GL are permissively licensed and worth reading for later steps (roof shapes
from tags, facades), with their names in the credits if any code of theirs is ever used. None is used now.

**Measured in our own map packs the same day** (`f00-320230121`, the 14 km triangle that holds Silverdale, and
`f00-320212323`, north Seattle):

| | Silverdale | North Seattle |
|---|---|---|
| Footprints | 4,724 | 101,275 |
| Middle size | 182 m² | 127 m² |
| 35 to 450 m²: homes | 4,334 | 88,231 |
| of those, all corners square | 97% | 94% |
| of the square ones, covered by three rectangles or fewer | 93% | 86% |
| With a height or a number of storeys on the map | 1% | 3% |

So a pitched roof on each rectangle of a footprint serves nearly every home, and the general method (the straight skeleton)
can wait for the odd ones. Almost no footprint has a height: it comes from size and chance.
