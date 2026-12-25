# A camera's blur, and photo mode

Code: `src/renderer/camera_blur.rs`, `assets/shaders/camera_blur.wgsl` (the blur); `src/engine/photo_mode.rs`,
`src/gui/pages/photo.rs`, `Camera::photo` in `src/renderer/camera.rs` (photo mode); `src/engine/photo_people.rs`,
`crates/humanity-animation/src/poses.rs` (people in the picture). Data: `data/lighting/camera_blur.ron` and
`data/characters/poses.ron` (reload live), `data/gui/photo_mode.ron` (read each time photo mode opens).
Checked against the code: 2026-12-24.

Your eye is sharp wherever you look and does not smear a turning view. A camera does neither: what is off the
distance it is focused at goes soft, and what moves while its shutter is open is drawn out. Both are therefore
**off until a person turns them on** (the operator, 2026-12-22: "Keep blur off by default"), and no graphics preset
turns them on. The two lowest presets turn them off.

## 1. The pictures it works from

The blur runs last, on the finished light just before the tone curve ([render-frame.md](render-frame.md), row 17c).
A lamp out of focus must become a bright disc, which only works while the picture still holds light. It reads
three things that are there already: the light, the motion each surface wrote (`taa.rs`), and how far off each
surface is (`view_distance.rs`). With Temporal anti-aliasing off nobody would write motion, so motion blur asks for
it by itself (`camera.taa.z` is 1 instead of 2).

## 2. What is out of focus

How wide a point of light spreads is ordinary lens optics: the lens' opening (its focal length over the f number),
the distance it is focused at and the distance of the thing. A picture's height is a full-frame sensor's 24 mm, so
f/2.8 and 50 mm mean what they mean on a camera. The game's own wide view is a short lens, which blurs little; that
is right, and it is why Always is gentle in play and strong in a photograph taken at 85 mm.

The focus is on what the crosshair rests on: the middle of 25 distances about the centre, so a fence wire does not
take it, eased over 0.15 s in steps of 1/distance as a focus motor turns. Then the gather, at half size
(Jimenez 2014, "Next Generation Post Processing in Call of Duty: Advanced Warfare", SIGGRAPH): each pixel looks at
up to 81 places on a disc round it and takes those whose own blur reaches it. Something sharp is never spread over
its blurred background, and something blurred in front does spread over what is sharp behind it. A very bright point
is weighed down a little (Karis 2013), or it would flicker as it crosses pixels.

| Setting: Depth of field | |
|---|---|
| Off (default) | everything sharp |
| Only in photographs | photo mode's lens; play stays sharp |
| Always | the lens in `camera_blur.ron` while you play |

## 3. What moves

Each pixel is drawn out along its own motion for as long as the shutter is open, 1/50 s at strength 1. It is a time,
so 30 and 120 frames a second blur the same. The largest motion near each 64-pixel tile says who may need it
(McGuire, Hennessy, Bukowski and Osman 2012, "A Reconstruction Filter for Plausible Motion Blur", I3D), and pixels
are looked at along that motion and along their own (Guertin, McGuire and Nowrouzezahrai 2014, HPG). The weights
are this project's own: each place covers the pixel for the share of the shutter's time it really spends over it, so
a bar that crosses a quarter of its own width in that time covers a quarter, no matter how many places are read.

| Setting: Motion blur | |
|---|---|
| Off (default) | |
| Moving things | people, doors, fans and leaves; turning your head smears nothing, because the motion of a still world is taken off |
| Everything | the turning view too. The hint says it can cause motion sickness |

The strength runs from 0 to 2 times the shutter.

## 4. Photo mode

**P in the world**, or the button in Settings > Graphics > Image. A camera of its own opens where your eyes are.

| | |
|---|---|
| The movement keys, jump and crouch | fly it, sprint faster, up to 8 m from you |
| The right mouse button, held | turns it |
| The wheel | the lens, 14 to 200 mm |
| A click on the picture | focus on that |
| The use key, or the button | takes the picture |
| P again, or Escape | closes |

The panel has the lens, the brightness in stops, the tilt, the blur with its f number and focus, "Leave me out of
the picture" and "Hold the world still". A picture is a PNG at the window's size, without any of the interface on it;
where it goes and what it is called is section 5.

**The body never moves.** `Camera::photo` is a second view, beside the body's own place and angles, that only the
drawing reads (`view_dir`, `effective_position`, `rolled_up`). Walking, saving, what other players see and what
the use key would reach all go on reading the body's. The movement keys go to `PhotoKeys` instead of the body.

**Limits on purpose.** The camera passes through things, so the leash is short: it is not a way to look into another
person's home. In a shared world nothing is held still, because the world is not yours to stop. Your own body is
drawn whole once the camera is out of your head.

### People in the picture

The operator, 2026-12-24: "we could add NPCs to pictures to show not empty rooms. We can even pose people in silly
fashions." **Add a person** puts somebody made up where the middle of the picture meets the floor, facing the camera,
or 1.2 m beside whoever stands there already (2026-12-25).
The panel then has their pose, four sliders (to the right, how far off, turned, higher), "Stand them where I look",
"Somebody else", "In crew clothes" and "Take them away". The sliders read as the camera sees them, because that is
what somebody framing a picture is looking at; what is kept is a place from where your body stands, so nobody moves
when the camera flies on. Up to twelve of them (`most_people`; a high five is two). They are drawn whole and dressed,
as the people nearest you are.

**Props, and nothing else.** They are on the screen of whoever added them only: not saved, not sent, not in anybody's
way, and gone when photo mode closes. Their names, faces, skin and clothes are made up from a number, as the townspeople's
are (`data/crowd/townspeople.ron`, `data/characters/characters.ron`); no real person, player or member of the crew is ever posed.

**A pose is a row of `data/characters/poses.ron`**, which says at its top what every number means and is read again
when saved. It starts from a movement held still, or from a straight stand, then bends the back, points the arms and
legs, turns the hands and tips the whole body. Directions are the person's own (their left, up, ahead), so one row
fits a short woman and a tall man, and any body that has the standard's joints. The body is then put down until its
lowest point, or what it sits on, is at the height the row says; that is measured on the very mesh that is drawn,
shoes on. Feet that stand, and hands that meet another hand, are brought to their place last, elbows and knees finding
their own way. A row may bring a second person, or a thing from `data/machines/catalog.ron`, which goes between the
two palms wherever they are. A pose with a mistake in it is refused by name in the log, and photo mode says that
nobody can be added.

**The picture tool** takes them too: a view of `tests/visual/vantages.json` says
`"people": "wave 4 0.5 3 0; dance 9 -1 4 20 0 crew"` in its `showcase`, one person after another as pose, number
(who), metres to the camera's left, metres ahead, degrees turned from facing it, and, if wanted, metres over the ground
and `crew`.

**What it costs**: each is one more person near you, about what one of the crew beside you costs. A pose is worked out
once, not every frame, and again when the row, the person or their clothes change.

## 5. Pictures: the screenshot key, one folder, one way to name them (2026-12-24)

Code: `src/engine/pictures.rs`, `src/gui/pages/settings/pictures.rs`. **F12**, on every screen (`screenshot` in
`data/keybinds.toml`), saves a picture of what is on the screen. It is the key people know from Steam (the operator,
2026-12-24); the debug console, which had it, is on F7. Started from Steam, Steam saves a picture of its own with the same
press: the setting says so while the key is F12. PrintScreen stays the computer's own: the game never gets it. In photo mode the key takes that mode's picture.

- **One folder for all of them**, chosen on Settings > Graphics > Image (`picture_folder` in `config.json`; empty is a
  HumanityOS folder in the person's Pictures, made with the first picture). The key, photo mode and the Testing page's
  buttons save there. The rigs' `debug/screenshot_N.png` is not a person's picture and stays where scripts look for it.
- **The name says when and where**: `2026-12-24 18-05-33 Kitchen.png`. The place is the page open, else the room, else
  the ship or the body stood on. Only letters, digits, spaces and dashes of it are kept, so no name leads out of the
  folder. The file is made, empty, before the picture is written into it, so no two pictures share a name.
- **"Leave the game's interface out"** (`picture_without_interface`, off as shipped) takes the key's picture of the world
  before the interface is painted over it. A page is what a picture of it is for, so a page is always in it.
- **The game does not stop for it.** The pixels are read in the picture's own frame; making the PNG is a thread's work.
  A notice says where the picture went, or why it was not saved; in photo mode the panel says it.

## 6. Checks

`camera_blur_tests.rs` runs the passes on a graphics card: a still picture comes out unchanged to the last bit, a
moving bar covers what it should at both ends and the ground behind it stays, a turning view is left alone under
"Moving things", what is in focus keeps its edge in front of a blurred ground, a lamp out of focus becomes a disc of
the size the lens gives, and the focus settles on what the middle shows. `photo_mode.rs` checks that the view flies
and the body stays, and that the leash and the ground hold it. `pictures.rs` checks the names: the moment and the
place, a second picture in one second beside the first, and no place that leads out of the folder.

`photo_people_tests.rs` puts every pose of the shipped file on six dressed people, three women and three men of
different heights, and measures the drawn mesh: nobody is more than 2 cm in the ground or off it, or off their seat,
the hands of every pair of them meet in the high five, and the crate stands on both palms and goes through nobody. It
also checks that somebody added stands where the camera looks and faces it. `poses_tests.rs` strikes poses on two
made-up skeletons, one with every joint turned its own way, and names each mistake a row can have. Each of these was
broken on purpose and seen to fail (2026-12-24).

**Cost** on the RTX 4070 at 2560 x 1440, in a still view of the kitchen: depth of field 0.33 ms (`gpu.depth_of_field`),
motion blur 0.3 ms (`gpu.motion_blur`), and nothing while they are off.

## 7. Limits

- See-through things (glass, water, smoke) are blurred by what stands behind them: only one distance is kept for
  each pixel.
- People in a picture cannot shut their eyes, so whoever sleeps has an arm over them; and a skirt keeps its shape upside
  down, because clothes here do not hang.
- What a blurred thing in front hides is not known, so its soft edge is filled with what stands beside it.
- The opening is round. A real one has blades, and its discs have corners when it is stopped down.
- The picture is the window's size. A larger one waits for the render scale of rung 2.
