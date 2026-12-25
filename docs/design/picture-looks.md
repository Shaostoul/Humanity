# The colour look of the picture

Code: `src/renderer/picture_look.rs`, `looked` in `assets/shaders/present.wgsl`. Data:
`data/lighting/picture_looks.ron` (reloads live). Checked against the code: 2026-12-23.

How a photographer would finish the picture: warmer, cooler, softer, with stronger colours. Nothing in
the world changes. Settings > Graphics > Image > Colour look, and the same choice in photo mode's panel;
**Natural**, the picture as it is, is where everyone starts.

**Not the same as Look** (Settings > Graphics > Look, `data/looks.ron`, `src/renderer/effect_looks.rs`): that one redraws the
finished picture as a cartoon, a drawing, an old film or in black and white, with lines, grain and dark corners. It is laid on after
the tone curve, on what this one made, and both can be on. The two lists hold no look twice.

## What a look is

| In the file | What it does |
|---|---|
| `dark`, `bright` | a colour the dark and the bright parts lean to. It is evened out first, so it never makes the picture brighter |
| `contrast` | how far dark and bright stand apart, turned about middle grey (0.18 of the scene's light) |
| `colour` | how strong the colours are; 0 is black and white |

To add one, copy a line of the file, give it an `id` and a `name`, and save: it is in the list at once.

It works on **light**, just before the one tone curve, for two reasons. A lamp still goes to white through the curve
whatever the look, as film does it. And a brighter display, which will get a curve of its own, shows the same look.
Only the brightness takes the contrast, so it never shifts a hue. With Natural the sums are skipped and every pixel
is what it was.

Only the picture a person looks at has it: the window and its screenshots. A camera's screen inside the world is
seen through the look already, and would get it twice.

## Checks

`scene_target_tests.rs` shows 28 patches of light through every shipped look on a graphics card and compares them
with the same sums worked out in the test, at full strength and at half. `picture_look.rs` checks that each shipped
look has a name, that a broken file says what is wrong, and that a look since deleted from the file changes nothing.
**Cost:** too little to measure on the RTX 4070 at 2560 x 1440 (under 0.1 ms, on and off in one running game): it is one look
into a small picture in the last pass.

## Limits

- No lookup tables from other programs (`.cube` files): four numbers cover what the shipped looks need.
- The pages and the interface are not touched; their colours are the theme's.
