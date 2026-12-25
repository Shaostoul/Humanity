# HDR displays: brighter than white

**Built 2026-12-23.** Code: `src/renderer/hdr_display.rs`, its calls in `src/renderer/surface.rs`,
`src/renderer/scene_target.rs` and `src/engine/frame_ui_paint.rs`. Shaders: `fs_bright` in
`assets/shaders/present.wgsl`, `assets/shaders/hdr_display.wgsl`. Data: `data/lighting/hdr_display.ron`, taken up when
saved. Settings > Graphics > Image > HDR display, on for everyone and doing nothing on an ordinary display.

## What you see

On a display in HDR, the Sun, lamps, fire and their shine on water and metal are truly bright: several times the
display's white. Everything up to white paper in the Sun, and every menu, looks as it does on any display. On an
ordinary display nothing changes and nothing is spent.

## Who decides

Windows does. wgpu 30's `Surface::display_hdr_info` gives three things about the display the window is on: whether it
is in HDR now, its brightest spot in nits, and how bright it shows an ordinary program's white (Windows' own "SDR
content brightness" slider). The picture is made for it when it is in HDR and its brightest is at least `least_room`
times its white. Settings says which of these holds, in words, and what to do about it. Some displays say their
brightness wrong, so a person can switch "Take the brightness from Windows" off and set both numbers.

Nothing announces that a display changed, and asking takes a moment. So Windows is asked when a change is likely (the
window was moved, resized or clicked back into) and each second while Settings shows the answer, never each frame.

## How the picture is made

- **The window's images become light.** Their format goes from 8-bit sRGB to `Rgba16Float` in the scRGB colour space,
  where 1.0 is 80 nits (Microsoft, "Use DirectX with Advanced Color on high/standard dynamic range displays").
  `Renderer::configure_surface` is the only place that knows; `config.format` stays the ordinary picture's format, so no
  other pipeline changes.
- **One curve, with a longer top.** Up to 0.8, white paper in the noon Sun, `shown_on` is the one tone curve everybody
  sees. From there it goes on with the same value and slope, and closes in on the display's brightest instead of on
  white (after Fry 2017, "High Dynamic Range Color Grading and Display in Frostbite", GDC: the grading is shared, only
  the last step knows the display). Each colour channel goes by itself, as in the ordinary curve, so a very bright
  coloured light pales on both.
- **The menus are drawn once**, alone, into a picture of their own, and laid over the world at the display's white. If
  they were drawn straight into scRGB their white would be 80 nits, dim beside the world.
- **The ordinary picture is still made**, in a texture of ours. Screenshots, photographs, recordings and streams are
  8-bit and read it through `Renderer::picture_of`, so what you share looks the same whoever opens it. On a frame that a
  page covers, that picture is all there is, and it is laid on the display whole.

**With a Look on** (a cartoon, an old film: `effect_looks.rs`), which is drawn over the finished ordinary picture, that picture
is what the display gets, whole: its brightest is white. The line round what you can use is drawn into the menus' picture
before the menus, so it is over both.

The change over happens between frames, and only once the world's renderer holds the window; the loading screens are
ordinary pictures.

## What it costs

0.2 ms on the RTX 4070 at 2560 x 1440 (`gpu.hdr_display`), and nothing on an ordinary display or while it is off.

Worked out: 20 bytes for each of the window's pixels, 73 MB at 2560 x 1440 (two 8-bit pictures, and three window images
of 8 bytes a pixel instead of 4), and three full-window passes that each read one or two pictures. On an ordinary
display none of it exists.

## Limits, said plainly

- **Needs** a display with HDR, with HDR turned on in Windows' display settings, and a graphics card that offers a
  window in 16-bit light (`Rgba16Float` with scRGB: Radeon RX 400 series, GeForce 10 series and newer). Where one is
  missing, Settings says so and the ordinary picture stays.
- **Windows only for now.** On Linux wgpu does not yet say what the display is, so the page says it does not know.
- **HDR screenshots and videos** are not made: a shared picture is the ordinary one.
- **It has not been seen on an HDR display yet.** The computer it was built on has none. The numbers that reach the
  display are tested; how it looks needs a person in front of one.

## Checks

`hdr_display_tests.rs`: which displays get it and which do not; the curve has no corner where it leaves the ordinary
one, never falls and never passes the display's brightest; and on a real graphics card both pictures have the world and
the menus, with the menus' white at the display's white. The rig's pin `{"hdr_display":"1000:200"}` makes the picture
for a display of 1,000 nits and a white of 200 whatever the display is; `"320:80"` shows an ordinary display the right
picture up to white, cut off above it. `"auto"` is Settings and Windows' word.
