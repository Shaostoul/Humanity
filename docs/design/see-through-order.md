# See-through things in their true order

Code: `src/renderer/see_through.rs`, the see-through pass in `src/renderer/scene_draw.rs`. Checked against the code:
2026-12-23.

Glass, plastic film, holograms and the soft edge of hair are blended over what is already in the picture, so the far
one has to go in first. They used to go in as they were listed: the home's glass walls, its windows, its glass roof,
its doors, then the garden's tents, wherever you stood. A tent's film behind a window was painted over the window,
and dulled whatever shone in it.

## How it works

1. **Panes.** A home's windows are one mesh, and so are its glass walls and a street's glazing, so ordering whole
   meshes is not enough. A see-through mesh is built with its triangles sorted into flat pieces that face one way, at
   most 3 m across (`panes`). Nothing is added to it.
2. **Order.** Each frame, every pane of what is within 60 m, and every whole mesh beyond that, is put in order of its
   nearest point to the eye, farthest first (`order`). The nearest point rather than the middle, because a long glass
   wall right in front of you can have its middle farther off than the window behind it.
3. **Draws.** Panes of one mesh that follow each other are one draw.

It costs no video memory and no graphics time, only the sorting. On and off in one running
game, in the kitchen, in a room at night and on the street, no difference stood out from the readings' own noise.

## Why not a blend that needs no order

The renderer plan named weighted blended transparency (McGuire and Bavoil 2013). It averages the colours of the layers
in a pixel. That suits smoke, and loses exactly what clear glass shows: one glint thousands of times brighter than the
rest of the pane. Keeping every layer of every pixel and sorting them on the graphics card would be exact, but the
graphics library cannot test depth before such a write on Direct3D 12, so panes behind walls would be kept too, and
the layers would hold about 80 MB at 2560 x 1440.

## Limits

- Two panes that pass through each other cannot both be in order. Glass does not do that; a hologram might.
- A pane much longer than its neighbours can still sort wrongly against something beside its near end, which is why
  panes are kept to 3 m where the mesh has the triangles for it.
- Smoke, sparks and dust are drawn after all of these, so smoke behind a window is drawn over it.
- A film's own far side, and the blur behind it, are drawn before the rest (film_blur.rs).

## Checks

`see_through_tests.rs`: a glass wall comes apart into its sheets with every triangle once; two windows of one mesh, a
film between them and a long wall in front come out farthest first from either side, and with the home turned and
moved; a mesh of many hundred loose sheets is left whole. The showcase pin `see_through` set to `listed` is the old
order, for a side by side look.
