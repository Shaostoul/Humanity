# Clear pipes and tanks: you see the liquids move

Code: `crates/humanity-ship/src/clear_vessels.rs` (the data file's reader), `src/engine/clear_vessels.rs` (each
frame: how high, how it sways), `src/engine/slosh.rs` (the sway), `crates/humanity-ship/src/pipe_flow.rs` (how much goes
through each pipe), `src/engine/clear_pipes.rs` (the pipes and what moves in them), `src/renderer/clear_vessels.rs` with
`assets/shaders/clear_vessels.wgsl` (the drawing). Data: `data/homes/clear_vessels.ron`. The tank's body: `scripts/blender/models/water_tank_clear.py`. Setting: Settings >
Graphics > Clear pipes and tanks.

The operator, 2026-12-24: "could we make the pipes and stuff mostly transparent so we can see liquids and stuff
sloshing around for fun? We'd still have opaque mounting and decorations and stuff but, it'd be cool to see liquids
moving around. Like the water tanks."

## 1. What is true and what is for fun

- **True: how much is in it.** The level is the tank's own (`WaterTank`'s liters over what it holds), so it falls as
  the household draws and rises as it is filled. Empty is empty. A pipe shows liquid only while its line carries any,
  going the way it really goes.
- **True: what light does in it.** Water bends what is behind it, turns it round, takes its red first, and is a mirror
  from below past 48.6 degrees. It is the same water as a real tank's, seen through a clear wall.
- **For fun: that you can see it at all.** Most real tanks and pipes are solid. The setting turns the walls solid for
  whoever wants that.
- **Only for the eye: the sway.** Nothing reads it back, it is not saved, and it is not sent to anybody.

What stays solid: feet, lids, hoops, clamps, joints, valves, the ISO 14726 marker bands, labels and gauges. A
toilet's pipes stay solid too, for the obvious reason. Hot, high-pressure and fuel lines may stay steel with a
window in them.

## 2. How it is drawn

- **The wall is glass like any other** (the megashader's clear pane), in the model itself: lamps glint in it, it casts
  a light shadow and the room stands in it, by the rules every window has.
- **The liquid is one pass of its own**, after everything solid and before the glass. One draw for all of them: a
  48-sided shape round each tube, whose shader follows the line of sight in, down through the surface or up under it,
  and out of the far side, at most five steps, and shows the picture of everything solid from where it comes out. So
  nothing is sorted and nothing is drawn twice. The picture is the copy the sea takes too
  (`src/renderer/scene_copy.rs`).
- **What it cannot show**: what is not in the picture. Light that leaves the tank toward something behind you, or past
  the edge of the screen, shows the nearest thing that is. A mirror or a camera's screen shows the clear wall without
  its liquid.

## 3. How it sways

The first swing of water in an upright round tank, by far the largest: the surface stays a plane and leans to and fro
(Ibrahim, "Liquid Sloshing Dynamics", 2005, chapter 1). Its pace comes from the tank's radius, the water's depth and
the weight here: the home's tank swings once in 1.4 seconds. Two leans and how fast each changes, four numbers a tank,
stepped exactly, so it is the same at any frame rate and cannot run away. The surface never leans under the foot or
over the top. A tank is never filled to its lid, so there is always a surface to see.

So far a tank is knocked by walking into it. Reduce motion keeps it flat.

## 4. What goes through the pipes

**How much, and which way.** Four times a second each machine's giving and taking is shared out over the home's pipes
the way water shares itself: what goes into every joint comes out of it, and where there are two ways round, the
shorter takes more. What is left over goes into the first tank with room, what is short comes out of the first that
holds some. So the ship's main runs while the tank fills and rests once it is full. A machine can also send water round
(`circulates_lpm`): the purifier takes the tank's water in on one side and gives it back on the other, 240 liters a day,
for as long as it has power.

**Water** stands in its pipe from end to end, always. Real water shows nothing of how it goes, so a small bubble rides
along in about every 12 centimeters, exactly as fast as the liters a minute make it in that pipe. The purifier's go
round at 8 millimeters a second: slow, and true. Nothing is shown faster than 2.5 meters a second, which the main
would pass: its pipe is drawn thinner than the 1 1/4 inch main it stands for.

**Beads, pellets and powder** go through an empty pipe, as many as there are: by the recipes the printers, the recycler
and the refinery are working on now, in grams a second, over what one bead weighs, 0.11 grams. When a machine starts,
the first beads run through the pipe to it; when it stops, the last ones run out and the pipe is empty. They take the
color of the metal that most of them are.

**A pipe's parts.** Its straight lengths are clear, with a solid sleeve at each end and at least every 3 meters; its
elbows, hangers, collars and marker bands are solid, as before. A wire, a gas line and a drain are solid as they were.

**In a home with fast time** everything goes as much faster, up to that same 2.5 meters a second. Reduce motion stands
the bubbles still and shows a pipe with beads in it full of beads that do not move.

**What is not true yet**: no tap in the home draws from this tank. The household's water comes straight from the ship,
so the tank's level only rises. That is rung 3.

## 5. The budget

Stated before it is measured in the game: under 0.3 ms a frame with the tank filling the screen at 2560 x 1440, and
nothing at all while no tank is in view; 30 MB of video memory for the picture it bends, only while one is. No
network, nothing saved.

The pipes, beside that: the liquid is one draw however many pipes there are, and only the lengths within 14 meters of
you have any drawn in them; the beads are one draw, a few hundred at most. Working out the flows is a few
microseconds, four times a second.

## 6. The rungs

1. **The home's water tank**, below in the pod: its true level, its own weight and color of light, and a sway when you
   walk into it. Its card says what fits in it, 3,700 liters; it said 8,000 of a tank with room for less than half.
2. **Its pipes** (section 4): the ship's line down the trunk's shaft to the tank, the purifier's two pipes, and the bead
   pipe between the printers, the recycler and the refinery.
3. **The taps drink from the tank**, by water lines under the floor, so its level falls as you use water.
4. **What else has a liquid in it**: the trunk's header tank, the irrigation's dosing tank, the fish tank, the pump and
   the lift as what knocks them.
5. **The hub, where nothing has weight**: a tank there holds its liquid against the wall.
