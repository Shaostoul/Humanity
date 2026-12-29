# The near shade: corners, under tables, and where a cup stands

Code: `src/renderer/near_shade.rs`, `src/renderer/view_distance.rs`, `assets/shaders/near_shade.wgsl`,
`assets/shaders/view_distance.wgsl`; `g_near` in `assets/shaders/pbr/80-fragment-shared.wgsl`.
Data: `data/lighting/near_shade.ron` (reloads live).
Checked against the code: 2026-12-25.

A room's light comes from its walls and from its lamps, and the bounced light ([room-gi.md](room-gi.md)) and the
lamps' shadows ([local-light-shadows.md](local-light-shadows.md)) both know the room's shape. Neither sees what is
smaller than a few hand's breadths, so a corner behind a cupboard was as bright as the open floor and a cup
seemed to hang over its shelf. The near shade is what things up to 0.8 m away keep off each place.

## How it works

It runs once on the finished picture, after everything that is not see-through is drawn and before what is.

1. **How far off everything is** (`view_distance.rs`). A planet's ground and the home's things are drawn one after
   the other, each with a depth of its own, so the two are joined into one picture of metres. A boot shades the
   ground it stands on. Four smaller copies let the next step look far to the side at little cost; each copy
   picks one pixel of four and never mixes them (McGuire, Mara and Luebke 2012).
2. **The answers.** Two for each pixel:
   - *How open it is.* Lines through the pixel, some steps to each side. The half circle over each line is cut into
     32 parts that take the same light, and a part goes dark where something stands before it. A thing hides only
     what is behind its own thickness, 25 cm at most, so light passes under a table and between a chair's legs
     (Therrien, Levesque and Gilet 2023, "Screen Space Indirect Lighting with Visibility Bitmask", weighed as in
     Jimenez and others 2016, "Practical Realtime Strategies for Accurate Indirect Occlusion").
   - *Whether something stands on the way to its light*, within 30 cm: the gap that a shadow map leaves between a
     thing and its shadow. It is asked of the one lamp, or the Sun or Moon, that lights the pixel most. On a flat
     that is turned a little past that light the way is lifted until it leaves the flat, and past 15 to 27 degrees
     nothing is asked: the triangles of a rounded thing (a cheek, a nose) turn past the light one by one, and those
     that asked nothing stood bright among their shaded neighbours.
3. **Laid over.** The answers are smoothed over the pixels on the same flat and multiplied in.

**Each answer dims only its own share.** Something in the way of the sky does not darken sunlight. While it is lit,
every surface writes down how much of its light came from everywhere, how much from its strongest lamp and which
that is: 32 bits a pixel in a target of its own. The haze and the water between take their part out first, and
what gives light of its own is never dimmed. Skin and eyes keep a fifth of what would be taken: light goes in beside a
narrow shade and comes out inside it (by skin's own numbers 31% across 3 mm, 18% across 6, 11% across 10), and without
that the closed lips of every face stood over a black gap (2026-12-25). Pale things round a corner light it a little, so it goes less dark
(the fit of the same 2016 paper).

The ambient occlusion that was here before (v0.901) shaded only a planet's ground, never the ship, and dimmed the
sunlight along with the sky's.

**Up close the steps crowd together** (2026-12-25). What shades a face is small and beside it: hair on a forehead, a lid on
an eye, a collar on a neck. With evenly growing steps all but one passed over it, and a face 60 cm away kept 0.91 of the
light 2 mm beside a lock of hair 6 mm thick, where it should have 0.67 (now 0.79), and 0.88 of the lamp's, which should
have none (now 0.14). From 8 m on in, the nearer a place is, the closer its steps lie to it, and within 2 m there
are up to four more of them.

## Settings and modes

Settings > Graphics > Near shade: Full (two lines, six steps each way, sixteen steps to the lamp), Simplified (one
line, three steps, eight to the lamp) and Off (no time and no memory, but for the 4 bytes a pixel that every
surface writes). The dev request `{"near_shade":"off"}` is the red twin.

## Checks

`near_shade_tests.rs` draws a floor beside a wall and compares what is left of the light with the same worked out
way by way, does the same beside a band 6 mm thick seen from 60 cm, looks across an open floor at every slant for shade that should not be there, and finds the shadow at
the foot of a 6 cm block.

## What it costs

Full, on the RTX 4070 at 2560 x 1440 (`gpu.near_shade` works it out, `gpu.near_shade_over` lays it on): 2.1 ms in the
kitchen at noon, 1.7 ms in a room at night and on the street at midnight, 1.4 ms on the front promenade, 1.2 ms in a
forest, 0.8 ms over a town. It is worked out at the size the world is drawn at: with Render scale on Performance the
kitchen's falls to 0.5 ms. (Not measured again since the steps crowd together up close: a picture filled by things
1 m away takes two more steps of six, half a metre away four more.)

## Limits

- It sees only what is in the picture. A thing behind the eye or past the picture's edge shades nothing, and how
  thick a thing is, is a guess.
- One lamp a pixel has a contact shadow. Under two of the same strength the weaker one's gap stays.
- Mirrored light is not dimmed yet.
- Mirrors, camera screens and map pictures are drawn without it.
- See-through things neither have it nor cast it.
