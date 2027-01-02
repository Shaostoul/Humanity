# Character animation: one body, from the player to a ship of crew

<!-- planned files: data/characters/gaits.csv -->

**Status (2026-12-22):** rungs 0, 1 and 2 of section 10 are built, and so is "the look": one
skinned, animated body for the player, the other players and the crew, each person with their own
face, clothes and hair, feet that stand on the real floor, and sitting, lying, climbing, working at
a bench and opening a door anchored to the things themselves. Rung 3 (motion matching) and on are
design. Every question in section 12 is decided.

**Gathering speed (2026-12-28).** Aboard, a body no longer goes at full speed in the frame the key goes down: it gathers it
over `walk_gathers_s` and stops over `walk_stops_s` (data/game.csv; `gathered` in src/renderer/camera.rs), and the gaits
follow the speed. The walk on a planet does the same since 2026-12-31 (`on_foot`, src/engine/frame_planet_walk.rs). Not yet: clips for starting and stopping.
And a body leans into it (2026-12-31, not seen in the game yet): the trunk 6 degrees forward in a start to a walk and back in a stop, 9 at
most in a run, and into the curve it walks, with the eyes level (`crates/humanity-animation/src/lean.rs`; `lean` in
data/characters/locomotion.ron). Everybody does, the crew and the other players too; nobody's own view moves.

**Code:** the pure part (skeletons, poses, clips, the state machine, the feet, the interactions, a
person's own mesh) is the crate `crates/humanity-animation/`; its card,
[humanity-animation.md](../crates/humanity-animation.md), lists every rule and every test. In the
engine: `src/engine/animation.rs` (everyone, each frame), `src/engine/interact.rs`,
`src/engine/feet_ground.rs`, `src/engine/look_textures.rs`, `src/engine/walk_pace.rs`. On the GPU:
`src/renderer/skinning.rs`, `src/renderer/mesh_pool.rs`, `src/renderer/texture_pool.rs`,
`src/renderer/bc7.rs`, `assets/shaders/skinning.wgsl`, `assets/shaders/skinning_vs.wgsl`. Shared with
the relay: `crates/humanity-core/src/player_look.rs` and `crates/humanity-core/src/stance.rs`.
**Data:** `data/characters/` (section 9), and the walking speeds in `data/game.csv`.

**The record:** how each rung was built and proved, every measurement with its table, what the
first builds got wrong, and the questions as they were asked, are word for word in
[the build record](../history/2026-11-character-animation.md), under the section numbers used here.
Read it when you want to know why a number is what it is; this document is what the code must follow.

**Checked against the code 2026-12-22**, when this document was split from its record. Corrected:
the walking pace has three levels, not two, and it and the animation mode are rows of
`data/gameplay/levels.json` (14, 8.6); the bed's covers stand at 0.45 m, not 0.40 (17); there are 12
outfits, not 14 (16); middle bodies do cast into the shadow atlas, and only the far sun map holds no
body (13); a changed look reaches the others during the session, not only at join (14, 16); a face
whose sliders would fold it is smoothed (16); the dev crowd walks on the navigation mesh (8.4).

This is the whole feature planned once, with all its bells and whistles, as CLAUDE.md asks
("Plan the whole feature, build it in rungs"), so the data shapes, the frame budget and the scale
are decided before the first slice, and the first slice is a rung of the real thing. It was written
after the operator came across NVIDIA's MotionBricks (https://github.com/NVlabs/motionbricks,
SIGGRAPH 2026) on 2026-11-08 and asked where a technique of that class fits; the licensing question
has its own dated finding,
[`docs/reference/findings/2026-11-08-motionbricks.md`](../reference/findings/2026-11-08-motionbricks.md).
Three designs build on it: [`crowd-simulation.md`](crowd-simulation.md) (animation is its rung 6),
[`fire-props-and-combustion.md`](fire-props-and-combustion.md) (props in hands need "a character
body with skeletal animation and two hand attachment points"; the operator, 2026-09-24: "The
character body makes the most sense long term.") and [`camera-system.md`](camera-system.md) (third
person shows the player's own body and gear).

## The answer in one paragraph

Build **one humanoid body and one animation system** that the player (first and third person), the
other players and the crew all use, and a family of skeletons for creatures, all as data. Drive it
through **one interface borrowed from MotionBricks**: the character's recent poses, plus target
poses placed relative to the thing it is using (a chair, a ladder, a workbench), plus where its root
should go. Behind that interface, pick the solver per rung: a **state machine with blend spaces**
first (rung 1, and the simplified mode for good), then **motion matching with motion warping and
inertialized transitions** as the full-realism core (the technique shipping games use today), then
**learned compression** when the database grows, and only last, if it beats motion matching in a
blind comparison within budget, **a learned inbetweener of the MotionBricks class**, preferably our
own trained on open data. Feet and hands meet the real decks, stairs, ladders and terrain through
IK. Poses never cross the network: only states and targets, at the rate positions already go. The
NVIDIA weights are legally usable but not open source by the OSI's measure, so they are never in the
core game (decision 1, section 12).

## 0. What exists today

| Part | State | Where |
|---|---|---|
| The humanoid skeleton standard, role maps, retargeting, glTF skins, GPU skinning | built, rung 1 | 2.1, 2.2, 13 |
| The two MakeHuman bodies, Quaternius's clips, the state machine, the walking pace | built, rung 1 | 2.3, 13, 14 |
| Body shape sliders: build, proportions, ancestry | built | 14 |
| Feet on the world, crouch, jump | built, rung 2a | 4, 15 |
| The look: each near person's own mesh, 239 face and body sliders, clothes, shoes, hats, hair | built | 2.4, 16 |
| A slider for each muscle, left and right; photographed skin | built 2026-12-24 | [bodies-from-bones.md](bodies-from-bones.md) |
| Sit, lie, climb, a workbench, a door; grips; look-at; your own body in first person | built, rung 2b | 3.3, 5, 17 |
| Stance, pitch and act over the network | built | 8.5 |
| Strafing, swimming, zero-g and carrying as movement of their own; limps, shivers, slumps | not built | 3.2 |
| Motion matching | not built, rung 3 | 7, 10 |
| Instanced crowds, the far tier's baked animation, crew activities on anchors | not built, rung 4 | 8.4, 10 |
| Creatures: livestock are still "Placeholder block bodies sized from real species mass" (`docs/FEATURES.md`, Livestock) | not built, rung 5 | 6, 10 |
| Ragdoll, hair and cloth that move, faces, VR | not built, rungs 8 and 9 | 10 |
| Held things drawn in the hands (no item has a model) | not built | 17 |

What the code held before any of this (box figures, no skinned mesh anywhere) is section 0 of the
record.

## 1. The whole feature, stated once (the 2030 version)

1. One **humanoid body** with a standard skeleton, skinned on the GPU, its shape from the person's
   look (height, build), dressed by cosmetic slots that are real meshes.
2. **The same body in first and third person**: in first person you see your arms, legs and
   clothes, and your shadow is a person's.
3. **Locomotion** that reads as a real person: starts, stops, turns, strafes, crouch, stairs,
   slopes, ladders, swimming, falls and hard landings, zero-g pushes and grabs, carrying, and gaits
   coloured by the body's state (a wounded leg limps, cold shivers, tiredness slumps).
4. **Interactions as data**: sit, lie down, use a station, open a door, climb through a hatch,
   vault, harvest, milk, pick up, hand over, each an anchor on the object, aligned to the real object
   by warping.
5. **Feet and hands on the real world**: foot IK on decks, treads and terrain, foot locking with no
   sliding, hands on ladder rungs and props, head and eyes toward what the person looks at.
6. **Two hands for props**, as the fire props need: two grip sockets and grip poses.
7. **Crew and crowds** at the scale crowd-simulation.md plans, with level of detail from a full body
   near the camera to baked animation far away.
8. **Creatures** with their own skeletons and gaits from real gait data.
9. **Secondary motion and physics**: hair and clothes swing, ragdoll on death and hard falls, hit
   reactions; all client-local.
10. **Faces**: blinks, gaze (both built 2026-12-25, section 20) and lip movement from the person's own voice, client-local.
11. **VR**: the body driven from a headset and two hands through the same IK.
12. **Dev tooling**: a skeleton overlay, motion matching's candidates, contact and IK markers, an
    Animation section on the Dev page, rig vantages for every interaction, and the frame costs
    split per stage.

Built so far: 1, 2, 4 for sitting, lying, climbing, stations and doors, 5, 6 but for drawing the
held thing, and of 3 the walk, run, turn on the spot, crouch, jump, stairs, slopes and ladders.

## 2. The body

### 2.1 One skeleton standard, by role

- **A canonical humanoid skeleton in data**, `data/characters/skeletons/humanoid.ron`: each joint's
  name, parent, rest pose, its **role** and the lowest LOD tier it belongs to. Roles use the bone
  names of VRM 1.0's humanoid list (`hips`, `spine`, `chest`, `upperChest`, `neck`, `head`,
  `leftUpperLeg`, `leftLowerLeg`, `leftFoot`, `leftToes`, `leftShoulder`, `leftUpperArm`,
  `leftLowerArm`, `leftHand`, the fingers, `leftEye`, `jaw` and the right side), an open, documented
  naming for humanoids in glTF, so any humanoid rig that names its bones that way maps by role.
  We adopt the names as a vocabulary, not the VRM file format. Eleven roles are our own: six twist
  joints, and the second neck joint and four fingertips of SOMA's 30.
- **Twist joints** for the forearms, upper arms and thighs (skinning quality where linear blend
  skinning collapses), and **sockets** (`grip_l`, `grip_r`, `back`, `hip_l`, `hip_r`, `head_top`)
  as data, not code, so a prop attaches to a named socket.
- **56 joints on each real body** (section 14 says why not MakeHuman's 163), about 25 planned at
  middle detail, a handful for the far tier's bake.
- **Every motion source is retargeted by role at load**: rest poses aligned, the root's travel
  scaled by the ratio of leg lengths, in memory only (never written back to disk; section 9).
  MotionBricks' SOMA output, CMU's ASF/AMC, BVH and glTF clips all go through the same retargeter.
- **A rig is a role map**, a file in `data/characters/role_maps/`: MakeHuman's default skeleton,
  Quaternius's rig, the two test rigs and SOMA's 30 joints have one. `joint_maps/makehuman_to_soma30.ron`
  writes MakeHuman to SOMA out joint for joint, for a learned model later.
- **Creatures are more rows** (section 6, planned): a skeleton file per body plan, named in a new
  `skeleton` column of `data/creatures.csv`.

### 2.2 glTF skinning, and how the GPU does it

- The glTF loader (`src/assets/skin.rs`) reads skins: all primitives, the node tree, `skins` with
  `joints` and `inverseBindMatrices`, the `JOINTS_0`/`WEIGHTS_0` attributes (four influences a
  vertex; a second set for faces and hands is not read yet) and every animation. The spec: "Each skin contains a
  REQUIRED `joints` property that lists the indices of nodes used as joints and an OPTIONAL
  `inverseBindMatrices` property". Morph targets (body shape) come the same way.
- A **skinned vertex** type (`SkinnedVertex`, 48 bytes) stands beside the ordinary one: position,
  normal, UV, joint indices, weights.
- **The pose palette** is one storage buffer per frame: a 3x4 matrix (48 bytes) per joint, each
  character at an offset, so instancing and skinning coexist (crowd-simulation.md's note, and the
  v0.782 lesson that storage buffers are proven by booting, not by a test). Per body it holds the
  model matrix, then the morph block (which shape targets are on, and how much), then the joints.
- **Near characters are skinned once a frame by a compute pass** into a transient vertex buffer the
  depth, shadow cascades and main passes all read, so a body is not skinned again for every shadow
  cascade. **Middle and far characters skin in the vertex shader**, which costs no extra memory.
  Linear blend skinning with twist joints first; dual-quaternion skinning for shoulders and wrists
  and pose-space corrective shapes (elbows, knees, shoulders) are later rungs.

### 2.3 Where the body comes from

- **MakeHuman's assets are CC0** (base mesh, the targets that change body shape, a 163-bone default
  skeleton, clothes), and it makes "no claim whatsoever" over exported files (the MotionBricks
  finding, section 11). A CC0 body with real shape controls fits a CC0 project, and its targets
  drive the look's height and build directly. The files are listed in
  [`2026-11-08-character-assets.md`](../reference/findings/2026-11-08-character-assets.md).
- Starter clips: **Quaternius's Universal Animation Library**, CC0, "120+ Animations" on a humanoid
  rig, retargeted by role.

### 2.4 Cosmetic slots that are meshes

- `cosmetics.csv` has `model` (a garment of `data/characters/garments.ron`) and `covers` (the body
  regions it hides, so the skin under a sleeve is not drawn and never pokes through). The tint stays
  as the garment's base colour, so a cosmetic with no model still works.
- **One garment fits every build**: each is placed on the person's own shaped mesh by MakeHuman's
  binding, so every shape and every face and body detail fits it (section 16).
- Two **grip sockets** replace the single hands slot for props
  (`data/inventory/equipment_slots.json`); hand poses come from a small grip library
  (`data/characters/grips.ron`) blended per finger (section 17).

## 3. Movement and actions

### 3.1 Layers, from the bottom

1. **Locomotion**: the root and the whole body while moving or standing.
2. **Actions** over it, masked to the upper body (wave, drink, swing a tool, carry). Built for a punch, a
   swing and being hit (section 18).
3. **Interactions**: full-body sequences anchored to an object (3.3).
4. **Procedural**: IK (section 4), look-at, lean into turns, breathing, the body's state.
5. **Physics**: ragdoll, hit reactions, secondary motion (rung 8).

### 3.2 The locomotion set

Idle (with fidgets), walk, jog, run and sprint; starts, stops, turns on the spot and pivots;
strafing and backpedalling (the lower body follows travel, the upper body follows aim); **crouch**
(a new control and a lower capsule); stairs up and down and slopes; ladders (mount at the foot or
from the top through the hatch, climb, dismount); swim at the surface and under water; jump, fall
and land, with a hard landing whenever `falls.rs` says the landing hurt; carry heavy
(`carry_load.rs`); zero-g push, glide, grab and tether (the three primitives of
gravity-and-movement.md). **Styles from the body's state**: a leg wound limps (`wounds.rs`), cold
shivers (`body_heat.rs`), fatigue slumps, illness slows.

Built: standing in seven ways (section 19), walk, jog, sprint, turning on the spot, walking backwards, crouch, stairs, slopes,
ladders, jump, fall and land. The rest waits for rung 3's captured data.

### 3.3 Interactions are anchors on things (the smart-primitive idea, as our data)

MotionBricks' "Smart Primitives" place target poses around an object, so sitting or vaulting snaps
together "like bricks". The same idea, written as our own data, with no neural network required:

- An **interaction anchor** is a row of `data/characters/interactions.ron`: the anchor's pose
  relative to its object, an approach (where to stand, which way to face), contact targets (hips on
  the seat, hands on the rungs, feet on the step), the clip or target poses of each phase (enter,
  loop, exit), whether the root is driven by the clip, and how long each phase may take.
- **Objects name their anchors**: machines and furniture (`MachineDef::anchors`), structure kinds
  (`data/blueprints/structure_types.ron`: the ladder) and door styles
  (`data/blueprints/opening_styles.ron`: a swing door's handle). Planned: plants for harvest, animals
  for milking and shearing (`livestock.rs`). A new chair is a new row, not code.
- **Motion warping** aligns the clip's contact frame with the real anchor: the root's travel and turn
  are stretched over the approach so the hips land on this chair, whatever its height. **Stride
  warping** fits stride length to speed; **orientation warping** turns the lower body to travel.
- **Gameplay never waits for animation.** The capsule and the existing systems stay the truth:
  reach (`moves.rs`), move checks (`move_check.rs`), footing. The animation follows them, and root
  motion moves the capsule only inside an interaction the gameplay system granted (sitting down,
  mounting a ladder).

## 4. Feet and hands on the world (IK)

- **Ground under each foot**: aboard, `footing.rs` already answers "where is the floor under a body"
  (treads, ramps, slabs, an elevator car); asked per foot. On a planet, the terrain sampler with the
  direction kept in f64 to the sampler (CLAUDE.md: "keep planet positions AND unit directions in f64
  (`DVec3`) all the way to a terrain or data sampler"), and its normal.
- **Two-bone analytic IK** per leg, the pelvis lowered by the larger drop, the foot turned to the
  surface with a toe pivot, and **foot locking** while a foot is in contact (contacts labelled
  automatically on each clip at load, or given by a generator's contact output), so feet never
  slide.
- **Footsteps planned on stairs**: the riser and tread come from the stair piece's own data, so each
  foot lands on a tread centre instead of hovering between treads.
- **Hands**: two-bone arm IK to grip sockets and ladder rungs (rung spacing from the ladder piece);
  both hands on a two-handed prop.
- **Look-at**: head, then eyes, toward the camera's aim (players) or a point of interest (crew), at
  a person's turn rate (`turning.rs`) inside the head's limits.
- **Full-body IK** (an iterative solver over the whole chain) for reaching and props is a later
  rung; analytic two-bone solves cover rung 2.

Section 15 says how the feet do this, and section 17 how the hands and the head do.

## 5. First and third person: one body

- **True first person**: the same body is drawn in first person with the head and neck hidden from
  the eye camera; you see your arms, legs and clothes, and your shadow is the whole body.
  The camera rides the head bone with stabilization (a low-pass on its translation; yaw and pitch
  stay the player's). There is no sinusoidal head bob.
- **Third person**: the same body from `camera.rs`'s follow camera, walked by first person's own
  walk, floor, walls, ladders and lifts, with the camera behind it. The third-person camera has no
  collision yet, so in a narrow hall a door lintel can cut across the view
  ([camera-system.md](camera-system.md)).
- **In a mirror**: the player's own body, whatever first person draws ([mirrors.md](mirrors.md)).
- **The simplified and comfort options**, in Settings > Gameplay, words by key: "Show my body in first
  person" (on by default) can be turned off for the old view with no body; "Reduce motion" (off by
  default) keeps the camera off the head bone.

## 6. Crew, crowds and creatures

- **Crew** use the humanoid. The timetable of crowd-simulation.md rung 3 says what each is doing;
  each activity names an interaction anchor (a workstation, a bunk, a mess table), so a crew member
  at work is the same data as a player using the same station.
- **Creatures** get a skeleton per body plan (quadruped small and large, bird, fish, and so on) as
  rows, and **gaits from real gait data**: footfall order, duty factor and stride against speed per
  species family (`data/characters/gaits.csv`, sourced like every other number). A procedural gait
  (a phase per leg, the swing foot placed by IK on the real ground) gives walk, trot, canter and
  gallop from those rows, with a small clip set for actions (graze, bite, lie down). Today's bite
  and flee behaviours (`ai/mod.rs`, `livestock.rs`) choose the action; the animation only shows it.
- **Open quadruped capture is scarce**: the dog data in AI4Animation is CC BY-NC (the MotionBricks
  finding, section 11). The
  2030 route that needs no licensed data is **gaits learned in simulation** (a physics character
  taught to walk by reinforcement, whose motion we own), baked into the same database the humanoid
  uses. That is rung 7.

## 7. The techniques, compared honestly

| | State machine + blend spaces | Motion matching | Learned motion matching | Learned inbetweening with target poses (MotionBricks class) |
|---|---|---|---|---|
| How | Authored states, each blending a few clips by speed and direction; authored transitions | Every few frames, search the whole capture database for the frame that best matches the current pose and the planned future path; jump there with a short blend (Clavet, GDC 2016) | Three small networks replace the database and the search (Holden et al., 2020) | A transformer and a decoder generate 0.6 to 1.9 s of motion from 4 recent poses and up to 4 target poses (NVIDIA, 2026) |
| Quality | Good with good clips; foot sliding and visible blends unless IK cleans up | "almost indistinguishable from a raw mocap sequence" (Clavet) | As motion matching | State of the art on its own benchmarks; artifacts out of distribution (its model card) |
| New behaviour costs | Clips plus states plus transitions, by hand | Capture plus markup; no transition authoring | Capture plus retraining | Target poses only, "with no retraining", within what the training data covered |
| Data it needs | Tens of clips | Minutes to hours of unstructured capture | The same as motion matching | Hundreds of hours: MotionBricks used about 700 |
| Memory | Small: the clips | Grows with the data (poses plus features) | Flat: the networks | Large: about 200 million parameters, 380 MB at FP16 |
| Cost per character | Microseconds on the CPU | A search a few times a second on the CPU | Microseconds on the CPU | One GPU generation per 0.6 to 1.9 s: 1.28 ms on an RTX 4090 at FP16 (NVIDIA's figure) |
| Runs on every GPU | Yes | Yes (CPU) | Yes (CPU) | Only through our own runtime; NVIDIA's needs TensorRT |
| Determinism | Yes | Yes | Yes | Depends on runtime and precision (its model card) |
| Licence and data for us | CC0 clips exist | CMU, ACCAD and 100STYLE usable | The same data | NVIDIA's weights: legal, not open source by the OSI's measure; our own: no open dataset near its size |
| Shipping today | Every engine | Industry standard for locomotion | In shipped games | Research; its own abstract says real-time control "remains dominated by traditional techniques" |

**What a 2030 release uses**, by this reading: motion matching (or its learned form) as the
locomotion backbone, with warping and IK, and generative models arriving for the long tail of
interactions. So the architecture is the **interface** (recent poses, target poses relative to
anchors, root constraints) with swappable solvers, and the build order is the solvers in the order
they pay off. Every solver serves the same anchors, so nothing is thrown away when a later solver
arrives.

## 8. Budgets

### 8.0 Measured so far

On the operator's RTX 4070 and i7-8700K, the release build at the rig's default graphics, 2560x1387
(2026-11-09 and 10, with `HUMANITY_FRAME_COSTS=1`). Every table, its same-boot twin and how each was
taken is section 8.0 of the record.

| Case or part | Cost |
|---|---|
| 50 people 6 to 14 m away (16 near, 34 middle), everything on | `cpu.animation` 1.0 to 1.2 ms (worst frame 3.4 to 3.7), `cpu.skinning` 0.19, `gpu.skinning` 0.10, all GPU stages 13.6 to 13.8 |
| 50 people 18 to 26 m away (all middle) | `cpu.animation` 0.61 ms, `cpu.skinning` 0.05, all GPU stages 13.1 to 13.3 |
| Pose work for one MakeHuman body | about 10 microseconds, growing about 0.1 a joint |
| A near body's full foot solve | 10 to 12 microseconds |
| A middle body's pelvis offset | 1.7 microseconds |
| Compute skinning of 16 near people | 0.02 to 0.1 ms, by how many shape targets are on |
| The scene pass for 34 to 50 middle bodies with varied shapes | 0.2 to 0.6 ms more than the bodies as made |
| Building one near person's own mesh, on a worker thread | 2.6 to 15.9 ms (median 5.1) |
| Putting a finished mesh onto the GPU, one a frame | median 0.59 ms |
| Putting a garment's texture into its slot | median 0.37 ms at 1K, 0.90 at 2K |

**Rules the measurements gave:**

- **Never make a GPU allocation when content arrives.** An allocation's cost is the driver's, not its
  size's: single ones took 9 to 15 ms. Pools are allocated once, on entering the world, and one
  upload a frame goes into them.
- **Compute skinning rides in the scene pass's encoder.** A submit of its own cost 0.46 ms of CPU a
  frame for one body.
- **Building a person's mesh never happens on the frame** (sections 16 and 8.7 give the one exception,
  the reuse switch off).

**Where to look first if a cost grows:** one parameter buffer with offsets for the near bodies' small
writes; for the feet, a per-frame list of the pieces near each body, and refreshing only a leg's own
joints; for middle bodies, only each one's two or three largest shape targets (rung 4's crowd draw);
for uploads, a staging belt allocated at world entry; for door hands, a grid of open doors.

### 8.1 Per frame, the operator's RTX 4070: estimates for what is not built

Everything here is an **estimate to be measured** in the rung that builds it, with
`HUMANITY_FRAME_COSTS=1` and a rig vantage per case. The interior alone cost 18.84 ms of GPU at the
homestead when this was planned (crowd-simulation.md, measured 2026-09-15), so animation must fit
beside it.

| What | Count | CPU | GPU |
|---|---|---|---|
| Motion matching search (accelerated, 5 to 10 a second each) | 63: 1 player, 12 players, 50 crew near | 0.3 to 1 ms in all, spread over worker threads | none |
| Vertex-shader skinning, middle bodies | up to about 500 | none | 0.5 to 1.5 ms, with the raster; at rung 1's measured cost per body it would be more, so rung 4 needs the instanced draw |
| Far tier, baked animation, instanced | thousands | none | 0.2 to 0.5 ms |
| **Learned inbetweener, if ever (rung 7)** | 32 characters regenerating about once a second | input preparation | about 2 to 3 ms for a batch of 8 (NVIDIA measured 1.54 ms on a 4090; a 4070 has about half the bandwidth), one batch every few frames: about 0.5 ms a frame on average with spikes, unless it runs alongside on a separate queue |

### 8.2 Per frame, a modest non-NVIDIA GPU (estimates)

The project's stated floor is an RX 580 (256 GB/s; [`engine-architecture.md`](engine-architecture.md):
"Target: GTX 1060 / RX 580 minimum"); the RTX 4070 has 504 GB/s and an RTX 4090 1,008 (vendor
specifications).

- CPU work is the same as 8.1 (it scales with the processor, not the GPU).
- Skinning and raster cost roughly 3 to 5 times the 4070's, so the near tier drops to 4 to 8 full
  bodies and the middle tier's count follows the resource budget pie
  ([`resource-budgets.md`](resource-budgets.md)).
- **A MotionBricks-sized model is not viable per frame here.** Reading its 380 MB of FP16 weights
  once takes at least 1.5 ms at 256 GB/s and a generation reads them several times, without tensor
  cores: about 10 to 30 ms a generation in our own compute kernels. It could animate a handful of
  characters at most, off the frame. On a CPU through ONNX Runtime a generation would take a large
  fraction of a second (estimate). This is the strongest technical reason the learned rung is last
  and optional.

### 8.3 Memory

- **The shared bodies**: 8.11 MB of GPU each (0.74 MB of vertices, 7.4 MB of shape targets, the
  indices), 4.3 MB each on disk. A person's palette is 2.8 KB a frame.
- **Each near person's own mesh**: about 2 MB of GPU for a dressed person (21,184 vertices), 3.9 MB for
  the largest dressed person (40,389 vertices and 203,916 indices). They live in the own-mesh pool,
  allocated once at world entry for 17 people all at the largest: 65.6 MB of buffers, and 16.9 MB
  more for the shared bodies' near places made with it, 82.5 MB in all; 90.8 MB since everybody wears
  the space suit (2026-12-24). Typical people fill about
  half; the rest keeps meshes for people who just left the near tier.
- **The shared wardrobes** (section 16): room for every garment and, since 2026-12-28, every head of hair and four of somebody's own, on
  both bodies: at most 84 MB, 48 for the clothes and 36 for the hair (a test holds it). Each point carries fifteen shapes of the body.
- **Garment textures**, in pools allocated once and sized for the near tier's worst case, never more
  than the library: 30.7 MB at 512, 90.7 MB at 1K (the default), 282.7 MB at 2K, and four times each on
  a GPU without block compression. A garment is 2.67 MB in its slot at 1K, shared by everyone wearing
  it. Settings warns where a level's pools pass an eighth of the card's own memory.
- Motion data: an hour at 30 Hz with 60 joints is about 40 MB with quantized rotations, a few MB
  after curve compression; motion matching's features add about 12 MB an hour. Two to four hours:
  roughly 30 to 100 MB of RAM. Learned motion matching: under 10 MB of networks.
- A MotionBricks-class model: 380 MB of VRAM at FP16 (758 MB at FP32) plus activations, and the same
  again as a download (the music's core set, for scale, is 6.3 MiB in the app).

### 8.4 Infinite-of-x: hundreds near, many more far

| Tier | Where | How many | Skeleton | Solver | Skinning |
|---|---|---|---|---|---|
| Near | to about 15 m | 16 (budgeted) | full, with fingers | motion matching, warping, full IK | compute, once a frame |
| Middle | 15 to 40 m | hundreds | about 25 joints | state machine or matching at a lower rate, poses evaluated at 15 Hz and interpolated, pelvis-only ground offset | vertex shader, instanced with a palette offset |
| Far | 40 to about 150 m | thousands | none drawn | a few gait cycles baked per body type into an animation texture at load, a phase per instance | none (texture lookup), one draw per body type |
| Beyond | | billions | | crowd-simulation.md tiers 1 and 2, nothing drawn | |

Today the near and middle tiers are built (near 15 m and 16 bodies, middle 40 m, rows of
`data/characters/characters.ron`), every body keeps its 56 joints and its pose is evaluated every
frame; past 40 m a body is drawn as a middle one until rung 4's far tier. The tiers are not in
`data/lod/categories.ron`: that file's rows drive Settings sliders by stage, and these are not its
stages. The dev crowd that measures them walks on the navigation mesh
([crowd-navigation.md](crowd-navigation.md), rung 1).

The 40 m line is where `CREW_NAME_DIST` already retires the nameplate (crowd-simulation.md), so the
two culls agree. Crew in the same gait at middle range may share a pose with a phase offset (a reuse
that obeys the switch, 8.7).

**Who wears what they really wear**: the near tier draws each person's own built mesh (their shape
and face and body detail in its vertices, their garments and hair fitted to it); the middle tier
keeps the shared body with its macro shape on the GPU, dressed in the same garments, each sewn once
for that body with the body's own shape targets (2026-12-25, section 16, "The shared wardrobe"; until
then the clothes were tinted regions). MakeHuman's proxy meshes are not used.

### 8.5 What crosses the network

- **Never poses.** Each client animates every body it draws from states and targets. A streamed
  pose (30 joints at 6 bytes, 30 times a second) is about 5.4 KB/s per character per viewer, so 12
  players in view would cost each viewer more than the whole position stream did before interest
  management (about 45 KB/s a socket at 12 players, `game_interest.rs`).
- **Added to the existing 15 Hz position update**, each left out when it says nothing, so a standing
  player's message is the same bytes as before:
  - the **stance**, one number: the stance's code (stand, crouch, sit, climb, swim, fly, zero-g; the
    code is the wire value, never renumber one) plus 128 when off the ground. Swim, fly and zero-g
    are not sent yet;
  - the look's **pitch**, whole degrees, at most 89 either way (yaw already goes);
  - the **act**, what the person is using: `["chair_seat", 1]`, an anchor's id and its phase (0
    entering, 1 holding, 2 leaving).
  Still to come: what each hand holds, and an emote id.
- **One clamping reader at both ends** (`humanity_core::stance`): anything malformed reads as standing
  and doing nothing, and an anchor the shipped game does not know is dropped (the core compiles the
  shipped anchor ids in, `AnchorIds::shipped`).
- **Neither the object nor a start time is sent.** The sender's capsule stands at the anchor's root, a
  receiver finds a ladder or a workbench by the anchor's id near them, and each end times the phase
  from when it changes.
- **Speed and direction are not sent**: they come from the interpolated positions, which feed the
  same locomotion solver the local player uses.
- **Crew send nothing per frame**: their activity is derived from the timetable (crowd-simulation.md
  rung 3); only deviations sync.
- **Animation is cosmetic and needs no determinism**: two clients may place a foot a centimetre
  apart. Anything gameplay depends on (reach, hits, collisions) reads the capsule, never the pose.
- **The look** goes by itself when it changes, never per frame (section 16).

### 8.6 The dual-mode rule

- **Simplified**: the state machine with blend spaces, no finger animation, a smaller near tier,
  and for the feet the **pelvis-only ground offset**: every body is raised or lowered as a whole onto
  the ground under its planted feet, one ground query a foot, no leg IK and no locking. That rather
  than no ground handling at all, because the offset alone removes the worst of the sinking and
  floating for almost no cost. It works everywhere, and it is the automatic choice where the budget
  says so (the full foot solve's own per-frame budget, `full_budget_ms`, section 15).
- **Full realism**: motion matching with warping and inertialized transitions, full IK, styles from
  the body's state, secondary motion, and the learned rung where present. For the feet since rung
  2a: the near tier's full solve (two-bone leg IK, the foot turned to the slope about a toe pivot,
  foot locking, stair footsteps), the middle tier's pelvis offset (8.4).
- **The setting**: Settings > Gameplay > Animation, a level of `data/gameplay/levels.json` (id
  `animation`), Realistic by default (decision 5). It is the person's own: a server's rules never set
  it.
- **Gameplay is identical in both** (the capsule is the truth). A "Reduce motion" comfort option
  stands apart from both (section 5).

### 8.7 The no-caches rule

- **TensorRT's plan cache** (`.trt-cache/`, MotionBricks' README: "Plans are cached in
  `.trt-cache/`, so later launches start quickly") is a cache kept across runs and forbidden in
  development. We do not use TensorRT at all: it is also proprietary and NVIDIA-only. Any learned
  model would run in our own wgpu compute pipelines, built at startup like every other pipeline, with
  no pipeline cache on disk; the cold path is made fast instead.
- **Retargeted clips, motion matching's acceleration structure and the far tier's baked animation
  textures** are built in memory at load from the source files and never written to disk. Each is
  tagged with the version of the files it came from and rebuilt when they change (hot reload).
- **Every in-memory reuse obeys the one switch** (`humanity_core::reuse::enabled()`,
  `HUMANITY_NO_REUSE=1`, the Dev page's "Turn off all reuse"). With it off: motion matching searches
  the whole database every query (no acceleration structure), the middle tier evaluates every pose
  every frame and shares none, and the far tier draws middle-tier skeletons instead of baked
  textures. Slower, and it rules stale data in or out with one click.

## 9. Data files and where the code lives

- **Data (infinite-of-x)**, all under `data/characters/`:
  - `characters.ron`: which bodies there are, the fallback, the graph, the clip rate, the drawing
    tiers, the feet's numbers, and each wearer kind's defaults (skin, hair, colours, clothes, the
    crew's ranges of shape and height);
  - `skeletons/*.ron`, `role_maps/*.ron`, `joint_maps/*.ron`;
  - `bodies/*.ron`: a body's mesh, its skeleton, and which shape targets the look drives;
  - `clips.ron`: each clip's file, tags, loop flag, speed and its credit id in `data/credits.ron`, and
    since 2026-12-24 whose fingers its own open toward (`hands`, applied once at load, `ease.rs`): the
    library walks like a fighter, with fists;
  - `standing.ron`: how people stand when they do nothing (section 19);
  - `locomotion.ron`: the state machine;
  - `interactions.ron` and `grips.ron`: the anchors and the hands;
  - `poses.ron`: how the people you add to a photograph stand ([`camera-blur.md`](camera-blur.md) section 4);
  - `details.ron`, `garments.ron` and `garment_packs.ron`: written by
    `scripts/gen-makehuman-look.js`, never by hand;
  - `gaits.csv` (planned, rung 5).

  Beside them: `model` and `covers` in `cosmetics.csv`, `data/gui/garment_textures.json`, and planned a
  `skeleton` column in `creatures.csv`. No list of clips, states or anchors in code. Every motion
  source's licence goes in `data/credits.ron` and `LICENSES.md` in the same commit (CC BY sources
  need their credit shown).
- **Code**: the pure part (skeletons, poses, clip sampling, blending, retargeting, IK, and motion
  matching when it comes) is a crate of its own, `humanity-animation`, using only `core`, like
  `humanity-music` ([`crate-split.md`](crate-split.md)): the relay never compiles it, because animation
  never reaches the server. Ground queries reach it through a small trait (`humanity_animation::Ground`) the engine implements over
  `footing` and the terrain sampler. Skinning pipelines in the renderer; wiring in `src/engine/`.
- **GUI-first**: Settings has the animation mode, the walking pace, the first-person body, Reduce
  motion, crouch as Hold or Toggle, and the garment textures. The Dev page's Characters card has Show
  skeletons (every joint and bone on top of the bodies, and where each foot found the ground) and
  Feet on the world. Planned with rung 3: the matcher's candidates and costs, contacts, IK targets,
  LOD tier colours, clip and anchor inspectors. Words by key, each control with its hint.
- **The rigs' verbs** (`src/engine/ipc.rs`): each part has a switch that turns it off in the same boot,
  so a check can be seen to fail and a cost has a twin: `figures`, `feet`, `own_mesh`, `covers`,
  `soles`, `warp`, `hand_ik`, `fp_head`, `rung2b`, `varied_shapes`, `seat_plant`. Two environment
  switches do the same for the pools: `HUMANITY_NO_BC=1` (no block compression) and
  `HUMANITY_OWN_POOL_VERTICES=n` (the own-mesh pool planned smaller). The vantages are `anim-*` in `tests/visual/vantages.json`; the crate's card says which proves what.
- **Web parity**: the website draws no 3D world and has no character page or game Settings, so none of
  this has a web twin. The one shared surface is the model viewer ([`model-viewer.md`](model-viewer.md)):
  the desktop's loader now reads skins, so both viewers can play a file's own animations from that one
  spec, the desktop first and the web mirroring it (not built: the viewer still shows a static pose).

## 10. The rungs, in order

Each rung ships on its own, is measured, and is verified by booting the release exe and entering the
world (`just verify-runtime`), plus the rig vantage it adds.

0. **Measure first.** Built 2026-11-08 (section 13).
1. **The skinned body, for everyone.** Built 2026-11-08 and 09 (sections 13 and 14), with "the look"
   after it (section 16).
2. **Feet, hands and things.** 2a, the feet with crouch and jump, built 2026-11-09 (section 15); 2b, the
   interactions, hands and first person, built 2026-11-10 (section 17).
3. **Motion matching**, the full-realism core: the database built at load from CMU, ACCAD and
   100STYLE (credited), retargeted; trajectory prediction from the controller; inertialized
   transitions (Bollo, GDC 2018); contact labels; styles from the body's state. The state machine
   stays as the simplified mode.
4. **Crowds**: the middle and far tiers, instanced skinning, baked animation textures at load, crew
   activities from the timetable (after crowd-simulation.md rungs 3 to 5).
5. **Creatures**: skeletons per body plan, gaits from real data, procedural legs with IK, action
   clips.
6. **Learned motion matching** once the database passes an hour or two, to hold memory flat.
7. **The learned rung**: a MotionBricks-class inbetweener for interactions the database does not
   cover, and gaits learned in simulation for creatures. Only if it beats rung 3 in a blind side by
   side on the canonical vantages, within budget, on both reference GPUs. Our own model trained on the
   same open data, run in our own wgpu kernels; NVIDIA's weights only if the operator allows them
   (question 1), as an optional pack.
8. **Physics and secondary motion**: ragdoll on death and hard falls (Rapier's joints), hit
   reactions, spring bones for hair and loose clothes, cloth later; all client-local, never networked.
9. **Faces and VR**: blinks and gaze (built 2026-12-25, section 20), lip movement from voice; full body from a headset and two hands
   through the same IK ([`vr-tracking.md`](vr-tracking.md)).

## 11. Recommendation per rung

- **Rung 3: the core.** Motion matching is the technique shipping games use, works on every GPU from
  the CPU, and the open data is enough for it.
- **Rungs 4 and 5: when the crowd and creature arcs reach them.**
- **Rung 6: only when memory says so.**
- **Rung 7: last, gated by a measured comparison.** Do not port MotionBricks' Python runtime: its
  value is the model, and its runtime is TensorRT. Adopt its interface from rung 2 on, so a learned
  solver can slot in later without changing anything around it.

## 12. What the operator decided

The first seven answered the plan's own questions, on 2026-11-08 ("Let's do this so players get a good
player model and animations."; rungs 0 to 2 now; "Agreed" to the rest). The rest came as each rung
landed. The questions as asked, with the recommendation each carried, are section 12 of the record.

1. **NVIDIA's MotionBricks weights** are never in the core game; later, possibly, an optional upgrade
   pack, like the star catalogue download. His rule: "We want to keep everything on open-source."
2. **The body is MakeHuman's** (CC0), with its skeleton also mapped to SOMA's 30-joint layout so a
   learned model could drive it later ("That sounds reasonable. Save us a lot of effort instead of
   doing it ourselves."). Everything stays body-agnostic all the same: the body is an asset choice,
   not a code choice. The bottom quality tier is lower-detail versions of the SAME body, not
   Quaternius's low-poly characters, so there is no visible change of style between tiers.
3. **Community motion capture is accepted under CC0**, reviewed like music contributions. The motion
   data plan: 100STYLE as the core of motion matching, CMU for breadth and ACCAD for selected actions,
   all credited; community captures later.
4. **You see your own body in first person by default**, with a Settings switch and "Reduce motion".
5. **The default mode is full realism where the measured budget allows**, simplified automatically
   below it; gameplay is the same either way.
6. **Order**: rungs 0 to 2 first, the crowd tiers after the crowd's timetable and navigation.
7. **A crate of its own**, `humanity-animation`.
8. **Two bodies** (2026-11-09): "Yes. We need at least a male and a female."
9. **All 15 shape targets stay in git** (2026-11-09): "We don't need to be so careful with space usage.
   This stuff sounds reasonable. I'm sure we'll end up having larger ones as we get closer to v1.0".
10. **Real clothes and hair from MakeHuman's CC0 pack** (2026-11-09): "Yeah, might as well include
    these."
11. **Build and ancestry sliders** (2026-11-09): "Yeah, let's go for it."
12. **The walking speeds** (2026-11-09: "These all sound reasonable. LEt's proceed."): realistic walks
    at 1.4 m/s and runs at about 4; simplified keeps 5 and 9.5.
13. **No longer list of "races"** (2026-11-09). He asked: "What are the 'races' to consider? What about
    Native Americans and other races not on the list? Is that a tuning of MakeHuman?" Human variation
    is continuous, so any fixed list leaves people out. Instead of more categories, everyone gets the
    face and body detail sliders; he answered "Yes." The three ancestry blends stay as starting points.
14. **"European", not MakeHuman's "Caucasian"** (2026-11-09): kept as built for now; a one-word change
    if he decides otherwise. "Caucasian" is Blumenbach's 1795 race-classification term named after the
    Caucasus, not a place a person's ancestors come from the way "African" and "Asian" are.
15. **Garment textures** (2026-11-10): "These are good for now. We may want to allow higher resolution
    textures but, 1024 is fine for early dev. I'm sure things will evolve as we start getting
    volunteers making content. We may want to add a selector for the textures. 1k, 2k, 4k, 8k,
    whatever. I want to make sure when people change graphics settings they know what they're
    actually changing." The last sentence is a standing rule in CLAUDE.md.
16. **A hand opens hinged doors** (2026-11-10): sliding and corridor doors, and any door while
    sprinting, still open by themselves at 2.6 m so nobody runs into a shut door: "Sure."
17. **On a seat high for the body, the feet dangle** (2026-11-10): "Dangle otherwise the character's
    butt clips down through the seat or we stretch the character."

## 13. The skinned body and its state machine (rungs 0 and 1)

- **The body is data, and body-agnostic** (decision 2): `data/characters/characters.ron` names the
  bodies, the graph, the clip bake rate, the tiers and each wearer kind's default clothes. When a body
  does not load, the procedural test figure is drawn (`scripts/gen-test-figure.js`). Its clip library
  sits on a deliberately different rig, so the tests prove retargeting on shipped files. When the data
  cannot be read at all, the log says why and the old box figures stand in, so a broken mod shows
  people, not nothing.
- **Retargeting (2.1)** is in model space with the rest poses aligned per limb (`align`: the shortest
  turn from the body's rest bone onto the source's), the root's travel scaled by the ratio of hips
  heights; joints the source does not map keep their rest. Two exceptions: a finger rides its hand's
  alignment, and **feet are never aligned across rigs** (every rig stands its feet flat at rest,
  whichever way its foot bone points). Twist joints take a share of their driver's twist at run time
  (swing-twist split), so they work for any pose source.
- **The GPU (2.2)**: near bodies are compute-skinned once a frame into ordinary meshes, so every pass
  draws them unchanged; middle bodies are skinned in the vertex shader by a pipeline of their own,
  built on a background thread so the boot is not longer (until it is ready, middle bodies are
  compute-skinned too). Bodies use material type 25: plain PBR, no panel grid.
- **Shadows**: near and middle bodies, and the first-person body with its head, cast into the shadow
  atlas (the room lights and the near sun view; [local-light-shadows.md](local-light-shadows.md)). The
  far sun map holds no body. A middle body that reaches a shadowed view is compute-skinned once a frame
  into a shadow pool for it (`renderer/shadow_pool.rs`).
- **The state machine**: `locomotion.ron`. States idle, turn (turn right, stand, turn left over the turn
  rate), move (walk, jog and sprint over the speed, one stride phase, played at the body's speed within
  0.55 to 1.6 times, backwards for a backwards walk), crouch and jump, crossfaded by data. Its inputs
  are read from positions by one motion tracker for every body (teleports reset it).
- **Who is drawn**: the player, the other players (from their interpolated positions), the crew, the
  showroom figure (the look and outfit live) and the dev crowd.
- **Cosmetics as tinted regions**: each body material takes the person's skin, hair or a cosmetic
  slot's colour, else the wearer kind's default (players a teal top that says "a player", crew an amber
  one). A cosmetic without a garment is still worn this way, and any clothes until the shared wardrobe
  has them.
- **Rung 0's baseline**: the same scenes with the old box figures, a same-boot pair (showcase
  `figures`, the vantages' `-boxes` twins).

## 14. The real bodies, the clips and the walking pace

- **Straight backs (2027-01-01)**: the clip library's people stoop. In its walk the upper back leans 18 degrees ahead of the hips and the
  head looks 15 down at the ground; seated it is 23 and 10. Ours did as much, because a clip is carried over turn by turn. `stoop` in
  `clips.ron` says how much of that stays (`crates/humanity-animation/src/upright.rs`): each bone of the back and the head is turned back by
  the same angle in every frame, so the movement itself stays. Walking 0.2, jogging 0.25, sprinting 0.35, seated 0.3.
- **The bodies (2.3)**: `scripts/gen-makehuman-body.js`, our own converter, reads MakeHuman's CC0 data
  from `E:\HumanityOS\makehuman-src\a8bc2d54\` (every input checked against its git blob hash) and
  writes `makehuman_female` (1.59 m) and `makehuman_male` (1.73 m) into
  `assets/models/characters/makehuman/` with `SOURCE.md`. None of MakeHuman's AGPL code is used: a
  body is the base mesh plus a third of each ancestry target for its gender, a joint is the mean of
  its vertex group, and the weights are merged by our own rule. A rebuild is byte-identical;
  `--check` (in `just rig-tests`) compares the files with a rebuild, or with `SOURCE.md`'s hashes where
  the sources are not on the machine; `--preview DIR` renders views to PNG without a boot.
- **56 joints, not 163**: exactly the bones `role_maps/makehuman_default.ron` names, so the role map is
  the keep list. The other 107 would only ever sit at rest under their parents, and would double the
  pose work and nearly triple the palette for nothing that moves. Each dropped bone goes to its nearest
  kept ancestor; the four smaller toes go to the kept middle toe so all five bend together. A face rung
  or twist joints are a role-map line and a converter run away (MakeHuman's twist segments are chained,
  not siblings of the driver as `apply_twists` expects, so the converter merges them for now).
- **Dressed as regions**: the dominant bone of each face picks skin, a long-sleeved shirt, trousers,
  shoes or hands; the scalp is hair-coloured with a thin shell; the eyes and brows are generated. This is
  what a middle body shows outside its clothes, and a near one where nothing is worn.
- **Shape targets on the GPU**: 15 per body as glTF morph targets (height, proportions, the
  muscle-and-weight grid's edges and corners, the three ancestries), each with its joints' movement as
  an accessor `joint_deltas:<target>`. The look's height drives the height targets and the rest as a
  uniform scale, so a tall person is long in the leg, not scaled up head and all. The skeleton follows
  the shaped mesh (`Skeleton::reshaped`: joints moved by the targets, inverse binds made again), kept
  per person while their shape stays the same and made again every frame with the reuse switch off.
- **The look chooses the body** (`Appearance::body_type`, the character page's chooser). A person whose
  look names none, and every crew member, takes one of the wearer kind's bodies by a stable hash, so a
  crew is women and men.
- **The clips (2.3)**: `scripts/gen-quaternius-clips.js` trims the twelve clips used (idle, walk, jog,
  sprint, crouch idle and walk, jump start, air and land, sit down, idle and up), keys unchanged, with
  Quaternius's `License.txt` byte for byte, into `assets/models/characters/quaternius_ual/`. Turning on
  the spot is our own procedural clip (the free tier has none).
- **A clip's speed is measured from its feet** (the median backward speed of a planted foot): walk
  0.979, jog 5.898, sprint 8.905, crouch walk 0.717 m/s. Retargeting scales a gait's speed by the body's
  legs, and the engine divides a person's speed by their own stride scale before the graph reads it, so
  the feet keep still at every size.
- **The walking pace**: Settings > Gameplay > Walking pace, a level of `data/gameplay/levels.json` (id
  `walk_pace`), Simplified by default. Realistic walks at 1.4 m/s and runs at 4, Brisk (added
  2026-11-11) at 2 and 6, Simplified at 5 and 9.5. The speeds are `data/game.csv`'s
  `walk_speed_<level>_mps`, `run_speed_<level>_mps` and `crouch_speed_<level>_mps`, read again when the
  file is saved, so a pace is added in data alone.

### The body sliders

The character page shapes the body with sliders for build, proportions and ancestry, every other
player sees the shape you chose, and a crew is no longer one body copied.

- **Every slider is a row of the body file** (`data/characters/bodies/makehuman_*.ron`,
  `shape.sliders`): a `Grid` (two sliders spanning a square of targets: muscle and weight), a `Line`
  (one slider, a target at each end: proportions) or a `Blend` (shares of one whole: the three
  ancestries). Each row names its group and its slider ids, which are both the words' keys
  (`characters.shape_<id>`) and the look's keys. A new slider is a new row and its words; nothing in
  code names one. The loader refuses a target the mesh lacks, an id a look could not carry, an id named
  twice, and a body whose rows could turn on more targets at once than the palette holds
  (`pose::MAX_ACTIVE_MORPHS`, ten; seven is the most today).
- **Values live in the look**: `Appearance::shape`, slider id to a value from 0 to 1. A slider the look
  does not name sits in its middle, a blend's parts at an even share, which is the body as made, so an
  empty map costs nothing and Reset simply empties it (and puts the height back to 1.0).
- **The person's height stays theirs.** MakeHuman's ancestry and proportion targets move the top of the
  head by up to 9.4 cm, so `shape_for` adds up how far the slider targets raise it and the height
  targets take up the difference. A person at look height 1.0 stands at the body's own height whatever
  their build or ancestry; a test holds it to a centimetre.
- **A crew is varied**: `characters.ron`'s `crew` wearer names a range per slider and a height range;
  each member's values are picked in them by a stable hash of who they are (`library::stable_unit`), so
  each keeps theirs every frame and twenty people get twenty shapes.
- **Over the network**: `PlayerLook::shape`, each id cleaned (`clean_shape_id`, at most 24 characters),
  each value clamped to 0 to 1 and rounded to a thousandth, at most 16 of them, left out when empty.
- **The words, and why these words.** "Muscle" from "less" to "more" and "Weight" from "lighter" to
  "heavier". Proportions run from "shorter legs" to "longer legs": MakeHuman's own ends are "unusual" and
  "idealistic", a judgement of beauty the page does not repeat, so the words say what each end does.
  "Ancestry", not MakeHuman's "ethnicity": the sliders shape a face and body, which follow where a
  person's ancestors came from; ethnicity also takes in culture, language and belonging, which a body
  shape cannot show. The parts are "African", "Asian" and "European" (decision 14), and the note under
  the heading says skin colour is chosen on its own. MakeHuman has a glossary card.

## 15. Feet on the world, crouch and jump (rung 2a)

- **The ground under each foot** comes through one trait, `humanity_animation::Ground` (the crate never
  reads the world: it stays pure), which `src/engine/feet_ground.rs` answers. Aboard, `ShipGround` asks
  `engine::footing` per sole point, with the person's own feet as the height a step up is measured
  from, so a foot finds the tread a body there could step onto, never the deck over its head. On a
  planet, `PlanetGround` reads the drawn ground the planet walk stands the player on (map packs' road
  beds and building pads included), every position AND direction in f64 all the way to the sampler.
- **Contacts are labelled on every clip at load** (`feet::label_contacts`, on each body's own bake): a
  foot is planted when its lowest sole point is near the lowest it goes in that clip and near the
  floor, rising or falling slowly, and sliding backwards under the body at the clip's own speed. The
  limits are `characters.ron`'s `feet` rows and grow with the clip's speed. A clip tagged `air` in
  `clips.ron` plants nothing. The graph blends the labels as it blends the poses.
- **The solve** works on each person's OWN reshaped skeleton (`Figure.shape`, never `body.skeleton`) in
  the body's model space, after the graph's pose. Each foot has four sole points: the back of the heel,
  under the ankle, under the ball, and the toe tips, each at its joint's rest height. In order:
  1. A planted foot turns to the slope about its ankle (at most 35 degrees; aboard, a riser is read as a
     step, not a slope). It turns first and is lifted after: turned about its pivot after lifting, a
     heel strike went deeper into a slope.
  2. Its lowest sole point is the pivot and is put ON the ground.
  3. A swinging foot keeps the clip's lift over the real ground under it and never goes through it. It
     asks under all four sole points, under the toe cap's front and the heel counter's back at the
     foot's pitch that frame (`FootRig::toe_ahead`, `FootRig::heel_behind`, measured from the mesh), and
     12 cm further ahead (`swing_ahead_m`), so the lift rises before the next step instead of popping up
     at the riser.
  4. The pelvis is lowered by the larger drop, or raised, less far, when both feet stand higher than the
     root, smoothed over 0.07 s, and never so high that a planted foot is out of its leg's reach.
  5. A **two-bone analytic IK** per leg (`feet::two_bone`, the method of D. Holden's "Simple Two Joint
     IK") puts each ankle exactly on its target, the knee bending the way the clip bends it, or over the
     toes when the leg is nearly straight.
- **A step** (dust, prints, holes in snow) comes from the stride (2026-12-27, `Animator::steps`): each foot that comes down between the
  phase of the last frame and this one, in the clip that counts for more. A run has a foot on the ground for some 60 thousandths of a
  second, which two frames can straddle. A foot that comes to rest without a stride counts when it lands, as before.
- **Foot locking** keeps a planted foot's CONTACT POINT where it touched down (the heel's at a heel
  strike, then the ball's as the foot rolls onto it), never the ankle, which rises and travels forward as
  a foot rolls. It holds from the frame the foot plants, lets go over 0.15 s, and breaks at once when the
  body is 35 cm from it.
- **Footsteps on stairs**: `Footing::tread_at` gives the stair piece's axis, the tread's middle and its
  depth. While a foot swings down toward a tread, the move that puts the WHOLE flat foot on that tread's
  middle is worked out from where the foot is each frame and eased in as it comes down, so there is no
  jump at touchdown and no slide after. The end of the foot pointing up the stair stays at least 3.5 cm
  short of the next riser (`tread_margin_m`); the other end may hang over the nosing behind, as heels do
  on a narrow tread.
- **Modes and tiers (8.4 and 8.6)**: `FootMode::Full` for near bodies in Realistic; `FootMode::Pelvis`,
  the pelvis offset alone, for middle bodies and for everyone in Simplified; `FootMode::Off` is the Dev
  page's Feet on the world switch, for a same-boot comparison. The full solve has a budget: each frame
  the nearest bodies get it, as many as `full_budget_ms` (1 ms) buys at what a solve has been costing on
  this machine, and the rest of the near tier the pelvis offset. On the operator's machine it buys all 16.
- **Crouch** is a key (C by default; Settings > Controls > Crouch: Hold or Toggle, Hold by default). The
  walk slows to the crouch pace and Shift does not sprint; the first-person view lowers 0.55 m, eased
  (`Camera::view_drop`). That is a VIEW offset: the camera's position, which the walk, the footing, the
  walls and reach all read, stays the standing eye, so crouching changes what you see and not where the
  game holds you.
- **Jump** (Space) plays the take-off, the air loop and the landing. The graph reads the time off the
  ground (the walk's own grounded flag, `CameraController::airborne`; a step down a stair is no time off
  the ground) and the vertical speed. A body in the air 0.3 s without going up (a fall) goes straight to
  the air loop. The feet are off while off the ground.
- **The character page shows the height in metres** ("1.62 m"), measured from the chosen body with the
  look's height, build and ancestry (`LoadedBody::standing_height_m`).

**Rules this rung taught, for anything that touches the body:**

- **For the clothes and hair (the next rung), what this one learned** still holds: a shoe's own sole
  changes where the foot stands, so soles are measured from the mesh with the shoes on.
- **Measure what is drawn.** The first builds passed every check of the IK's own targets while the drawn
  toes stood 18 cm inside the next tread. The foot probe (`src/engine/foot_probe.rs`, judged by
  `scripts/lib/foot-probe-check.js`: a planted foot more than 1.5 cm in or 2.5 cm over the ground fails)
  skins each near body's foot vertices with the very palette the GPU draws.
- **Whatever is measured from the body must reach each person's own copy** (`person_rig`,
  `FootRig::with_measured`); a test compares the two.
- **Test the path the game takes, both ways.** Walking down the stair found what walking up did not.
- The engine's test program is slow to rebuild; keep the logic in the pure crate where its tests take
  seconds, and put a debug print behind an environment variable (the feet tests' `FT_DEBUG=1`).

**Known limits:**

- Crouching keeps the standing capsule: nothing yet lets a crouched body pass under something low (the
  walk's floor and wall rules read one fixed eye height, `EYE_HEIGHT_M`, in many places; a crouch
  capsule is its own careful step).
- On a planet only the player's own body stands on the local radial; other players and the crew there
  are still drawn +Y up (their positions' frame is the planet co-presence work's). The player's body
  there stands in render space, so it joins the scene list after the shift to the station's orbital
  place (`draw_people`'s `render_space`).
- The stair planner moves a foot only along the stair.
- Quaternius's runs plant a foot for 10 to 14% of their cycle; motion matching's captured runs (rung 3)
  bring their own contacts.
- The take-off clip plays once the body has left the ground; an anticipation from the jump key is the
  step if it shows.
- A middle body on a stair stands with one foot on its tread and the other a little in the air: 8.4's
  tier, by design.
- Starting to walk from standing, a planted foot can be held until its lock stretches to the 35 cm break
  and snaps to the clip's place. A start step (rung 3's captured starts; until then a step taken when a
  lock stretches past half the break) is the fix; a softer let-go would only trade the snap for a slide.

## 16. The look: each person's own face, body, clothes and hair

Every person's own face and body shaped feature by feature, and real clothes, shoes, hats and hair
fitted to that shape (decisions 10 and 13).

### A near person's own mesh

- **Built once when their look changes** (`humanity_animation::look::build_person`), for each near
  person, the player and the showroom's figure. Hundreds of detail targets, and garments that must fit
  whatever shape results, cannot ride the GPU's morph block (every active target is two more reads for
  every skinned vertex every frame). The build moves every base-mesh vertex by the person's shape and
  detail targets, works the normals out again, drops the body's triangles under each worn garment, places
  each garment on the shaped mesh and skins it with the bound vertices' weights, makes the skeleton again
  from the shaped mesh, and measures the feet from it. The result is drawn with no morph targets.
- **Tagged with a version** made from everything it is built from (`look_key`: the body, the shape
  weights, the detail values, the garments and the two check switches), built again exactly when that
  changes, and EVERY frame with the reuse switch off (`engine::person_build::next`).
- **Off the frame** (`src/engine/person_build.rs`): each build runs on a worker thread, at most
  `characters.ron`'s `look_threads` (2: the operator keeps a core of their own) at once. Anyone waiting for
  their first build is drawn with the shared body; while a rebuild runs, the last mesh built for that person
  on that body is drawn. With the reuse switch off every build is on the frame, so nothing drawn is older
  than the frame's look.
- **Seen at once, finished after** (2027-01-02; the operator: "I click, wait, then it updates"). You and the
  figure on a page wait for nobody, and get two builds for one click: a QUICK one (`finer::Asked::quick`: the
  body's own points without the finer skin, and the light the last mesh had wherever it has the same points,
  the rest from fewer ways), then the WHOLE one. The next click ends a whole build that is running, between two
  of its steps; a quick one is waited for, so a slider that is held moves the body all the while. The last six whole meshes are kept (`Kept`), so going back to a look is there at once. What a
  build costs is mostly the light told to the hair and the head (`light.rs`): that is shared among up to half
  the computer's cores, six at most (`cores.rs`), and every one that is built writes its steps in
  milliseconds into the log ("Characters: the steps of that build", `steps.rs`).
- **Sliders that would fold the face are smoothed** (`unfold_details`, 2026-11-11): detail targets add up,
  and several on the same part of the face at full value turned triangles over. Wherever the shaped surface
  folds, the detail movement there is smoothed toward its neighbours'.
- **The feet with shoes on**: a person's legs, soles, toe cap and heel counter come from THEIR mesh, shoes
  on (`FootRig::with_soles`), and the person is drawn as much higher as the lowest sole stands below the
  floor (`PersonMesh::lift`).

### The sliders and the character page

- **The detail targets are data**: `scripts/gen-makehuman-look.js` (our own converter, none of MakeHuman's
  AGPL code) reads MakeHuman's detail targets and slider list and writes `makehuman_details.bin` and
  `data/characters/details.ron`: 239 sliders in 21 groups (the muscles' own shapes are divided by
  `recipes/person.ron` instead, [bodies-from-bones.md](bodies-from-bones.md)). A left and a right target are ONE slider moving
  both sides together (a person shapes a face, not half of one); the asymmetry targets move one side on
  purpose. The measurement targets are sliders too ("Bust, around", "Waist, around", "Forearm length").
- **The page**: "Face and body details", one group at a time, each slider a row with a word at each end, a
  reset per group and one for all, and choosers for the hair style, brows and lashes ("Default" leaves it to
  the wearer's defaults, "None" wears none). The words are generated from the targets' names, in plain
  language ("Underbite", "Inner eye fold"). Values go in `Appearance::detail` (-1 to 1, or 0 to 1, to a
  hundredth; 0 leaves the map), `hair_style`, `brows`, `lashes`.

### Over the network

`PlayerLook` carries `detail` (only the nonzero values, muscles among them, at most 128), `wear` (the hair, brows and
lashes by garment id, the skin's age, the outfit's cosmetics by slot, at most 8) and `eyes`, each left out when empty. ONE reader,
`PlayerLook::from_json`, at the relay and in the app: an unknown slider, garment or cosmetic is dropped, a
value is clamped to its slider's range, the counts are capped (`LookIds::shipped()`). The look goes out when
Done is pressed, never per drag (`game_look`), at most once every 10 s (`LOOK_EVERY_S`; a change sooner waits
and goes as one, the latest). The relay refuses one sooner (`take_look`), keeps it for later joiners and
passes it only to the players who see the person (`game_player_look`). The cap protects nearby players from a
modified client flooding them, and from flicker harassment.

### Garments

- **46 garments**: 12 outfits, 6 shoes, 2 fedoras, 10 hair styles, 12 brows, 4 lashes, converted from
  MakeHuman's `.mhclo` bindings into `data/characters/garments.ron` and the files beside it.
  `cosmetics.csv`'s `model` names one and its `covers` the regions it hides, from the base mesh's eleven:
  head, scalp, neck, torso, hips, upper arms, forearms, hands, thighs, shins, feet.
- **What a garment hides**: the body vertices MakeHuman's own `delete_verts` list in the regions it covers,
  plus the skin with its cloth over it within 3 cm (`COVER_REACH_M`), because a stride or a seat parts cloth
  and skin by a centimetre or more. Skin beyond a hem meets no cloth and stays drawn, so a cuff shows no
  hole.
- **Who wears what by default** is data (`characters.ron`'s `dress` per body: players in casual outfits, crew
  in work overalls, others in everything), picked by a stable hash of who they are.

### Drawing them

- **One texture per garment**, packed and BC7-encoded when it is converted: the colour (times its ambient
  occlusion) in the left half, the normal map in the right, each half mipmapped on its own, card alpha kept at
  the same coverage as it shrinks. Our own encoder (`scripts/lib/bc7.js`,
  [the scan that chose it](../reference/research/2026-11-10-bc7-encoders/README.md)) writes a DDS a quarter of the
  uncompressed size; `--check` re-encodes and compares, and `LOOK-SOURCE.md` records each texture's quality. A
  GPU without block compression gets RGBA8 decoded from the same files, and Settings says so in words.
- **Cloth** is material type 25 with a pack: the colour times the texture, and the normal map through a
  cotangent frame from the screen derivatives (Schueler 2013; skinned vertices carry no tangent).
- **Hair, brows and lashes** are type 26, in Scheuermann's two passes (2004): an opaque pass keeping the
  cards' solid core (alpha 0.8 or more) and a blended pass for the fringe, shaded after Karis 2016 under every light
  ([surface finishes](surface-finishes.md)) and coloured by the look's hair colour. The engine has no MSAA, so alpha-to-coverage is impossible. With temporal
  anti-aliasing on, the core pass draws the fringe by hashed alpha instead (`renderer/hashed_alpha.rs`).

### The two pools

Both are a reuse of memory, not of data: a slot or a range holds exactly what was last written into it,
written whole, and both are planned again whenever the library is read again.

- **Garment textures** (`renderer::texture_pool`): every texture of one size has one shape, so each shape's
  textures live in one array texture allocated once, on entering the world, a slot a layer. A garment nobody
  near has worn for 30 s (`GARMENT_KEEP_S`) gives its slot back, or sooner when a newcomer needs it. When every
  slot is worn by someone near, the newcomer waits, drawn in its mean colour, never a stall and never an
  allocation on the frame.
- **Own meshes** (`renderer::mesh_pool`): people differ in size, from about 21,000 vertices to 40,389, so each
  takes a range exactly their size from three shared buffers (the terrain patch arena's first-fit
  `patch_arena::RangeAlloc`), planned for the near tier's cap and the player all in the largest dressed person
  (`CharacterLibrary::largest_own_mesh`). A newcomer that finds no room takes that of a person out of the near
  tier; when the free room is in pieces, one person a frame is packed down (`MeshPool::next_step`,
  `pack_step`). A mesh bigger than the plan is refused, logged, and drawn with the shared body. One upload a
  frame at most.

### The shared wardrobe: everybody past the near tier (2026-12-25)

An own mesh is about 6 MB of video memory a person, so only the nearest sixteen have one. Everybody else had
their clothes painted on the shared body, and a shoe past fifteen metres was a bare foot with its toes, in the
colour of the shoe. A garment need not be made for each person, though: the shared body carries its shape as
targets the GPU adds, and so can a garment on it.

- **Each garment is sewn ONCE for a body** (`look::wardrobe::shared_garment`): on the body as made, and how each
  of its 15 shape targets moves every point. The same code that dresses a near person places it (`Sewn`, with
  the skirt's hang), so somebody walking up keeps their clothes. Everybody who wears it draws the same points,
  shaped and moved by their own rows of the palette.
- **What shows is worked out once for an outfit** (`look::wardrobe::outfit`): the body's triangles left out under
  its garments by the near person's rules, the shoes' under the trousers, and how much the shoes raise the
  wearer (`FootRig::in_shoes`). Skin under cloth is not drawn at all.
- **On the GPU a garment is more vertices behind the body's own** in the same three buffers
  (`renderer/skin_wardrobe.rs`), and an outfit a few ranges of the index buffer: nothing new to bind, no
  skinning of its own. The room is allocated with the body, for every garment of the library once and the
  outfits' lists. The shape targets are therefore laid out vertex by vertex, as six half floats (12 bytes a
  target, not 32). Memory: about 15 MB a body (59,638 points for every outfit, shoe and hat, and the lists), of which the
  packing gives back 6.
- **What it draws**: the ship's outfits are up to 48,056 triangles a person on the man's body and 36,908 on the woman's,
  where the painted body was 27,860. For the shadows up to 27,005 points a person are skinned, before 19,158.
- **Sewn off the frame** the first time anybody wears an outfit (`engine/shared_clothes.rs`), at most two at once,
  one onto the GPU a frame. Until then its wearers are painted, as before. The library read again (every few
  seconds with the reuse switch off) empties the wardrobe.
- **Pictures**: the garment texture pools' own, when the pools planned for the near tier hold every garment's
  picture at once (they do at every level offered today); else each garment in its mean colour, so nobody far
  off takes a picture from somebody near.
- **Somebody near whose own mesh is still being built** is drawn this way too.

### Garment texture levels

- **Eight pieces of clothing have folds of our own** (2026-12-25), because MakeHuman made them with none: how, in
  [bodies-from-bones.md](bodies-from-bones.md), "Folds in cloth". The 2K pack is version 2 for it.
- **The levels are data** (`data/gui/garment_textures.json`: 512, 1K, 2K, 4K; 1K the default), and **a garment
  is never drawn larger than its own colour map was made** (`garments.ron`'s `art_px`). 24 garments were made at
  2048 (the 12 outfits, 2 hats and 10 hair styles), the 6 shoes at 1024, the 16 brows and lashes at 512. No
  colour map reaches 4096, so 4K is NOT offered: a level no garment's art reaches is left out, never an upscale
  labelled as more, and it appears by itself the day a garment's art reaches it.
- **512 and 1K ship; 2K is one optional pack** (`--pack DIR`: 24 garments, 268,460,032 bytes), a release asset
  under `assets-garments-1` whose size and hashes are compiled into the app (`data/characters/garment_packs.ron`).
  It is downloaded only when the person picks 2K, resumable, checked, installed into
  `<data>/characters/packs/garments-2k/`, and removable; until then 1K is drawn and the page says so.
- **One plan for the page and the engine** (`gui::garment_textures::pool_shapes`, `plan_for`): the engine
  allocates exactly the shapes and capacities the page's memory counts. A level whose pools would pass
  `warn_share` (an eighth) of the card's own memory says what it needs, what the card has and the level that
  fits. The audit of every graphics setting against the same rule: [graphics-settings.md](graphics-settings.md).

### Known limits

- Past the near tier the suit is painted on the body (hair was too until 2026-12-28: `bodies-from-bones.md`, "Hair farther off"), and the detail sliders do not show, so a
  person still changes a little at 15 m. Plates are not drawn there.
- With anti-aliasing Off, the player's own hair fringe is not blended on a planet (their body stands in render
  space there, which has no transparent list; the solid core is drawn).
- Hair has no strand-depth occlusion or deep shadow map (next rungs: Yuksel and Keyser 2008, then strands).
- The generated eyes stay (MakeHuman's eye meshes, teeth and tongue are converted nowhere yet; the skins are, since
  2026-12-24).
- A single-ended detail slider such as a head shape adds its whole shape at full, so several at once can be
  extreme (MakeHuman's own behaviour).
- Measurement sliders do not yet read back in centimetres (it needs MakeHuman's measuring loops), and the
  character page's height does not count the detail sliders (a longer neck stands a little taller than shown).
- The sport top's hem rides over the skin at the small of the back in a crouch or a seat (up to 19 vertices, 2.8
  cm); cloth simulation, or the skin there moved with the cloth, is a later rung's fix.
- Both pools are held whole from world entry, whoever is near; a pool that grows in steps ahead of need is the
  lever if memory matters there. The own-mesh plan counts one garment of a kind, so a slot that put two clothes
  on one person would draw them with the shared body.
- The encoder writes five of BC7's eight modes; the rest would add a little quality.
- A build is a whole rebuild; one that re-applies only the moved targets is the lever if a dragged slider lags.

## 17. Interactions, hands, look-at and first person (rung 2b)

A body sitting, lying, climbing, working at a bench or opening a door plays what fits the object; the
player sees their own body in first person; other players see where someone looks and what they are using.

- **Anchors as data (3.3).** Each row of `data/characters/interactions.ron` is ONE ANCHOR, a place on a kind of
  object: its `root` (where the person's root, between the feet, stands while it holds) and `facing_deg` in the
  object's own frame, the `approach` (where they stand before it and get up to), the `contacts` (Hips, LeftHand,
  RightHand, Hands either side of a point, Feet; a hand's grip), each phase's clip or target pose (`enter`,
  `hold`, `exit`) with its time limit, `root_driven`, `reach_m`, and a station's `span_m`. The file's own header
  explains every field to a modder. Today: the chair's seat, the couch's three, the bed's mattress and edge, the
  ladder, two workbenches and a swing door's handle.
- **A seat's height is measured from the drawn model**, fitted to its definition's height as the game fits it:
  the chair 0.47 m, the couch 0.40, the bed's covers 0.45 (since its box grew on 2026-11-15), the workbench 0.85.
- **Motion warping.** The hips are moved from where the hold clip puts them (`seated_hips`) to where THIS seat
  puts them, over the seat's contact by the person's own **seat drop**: how far under the hips joint their drawn
  seat flesh stands, trousers on, measured on the very mesh they are drawn with
  (`engine::anchor_probe::seat_drop`), never a constant. The offset is eased in from 0 to the enter clip's
  **contact frame** (`contact_time`), held while seated, and eased out from the exit clip's **lift-off**
  (`release_time`). The root's travel and turn are eased over the same window (`engine::interact::engaged_root`).
  A player who pressed E further off first WALKS IN at 1.2 m/s, and the act is sent only once that is done, so
  another player's screen times the sit from its start.
- **What grants an interaction (gameplay never waits for animation):**
  - **E at a seat** sits the player on its nearest seat, and **E at the bed** sleeps the night and lies them
    down. Both are ROOT DRIVEN: the capsule is eased onto the anchor's root, held there
    (`CameraController::held`), and eased back out; a movement key or E gets up. A chair tucked under a desk is
    pulled out its row's `pull_out_m`, and pushed back in after (`tuck_after`); the body gets up to a point clear
    of every footprint and wall (`engine::interact::plan_seat`).
  - **The ladder**: its own climb moves the capsule, and the body shows it.
  - **A workbench's card open** while standing 3 to 25 cm from its edge (`at_station`) puts both hands on it.
  - **A swing door that is opening** takes the nearer hand while its handle is within 95% of that arm's length
    (`HandRig::reach`). Worked out on every screen for everyone drawn, like the door itself, so never sent.
- **What plays each one.** Sitting is Quaternius's three sit clips. The free library has no lie-down, ladder
  climb, lean on a bench or door push, so those are TARGET POSES WITH ANALYTIC IK, said plainly:
  - **lying** is somebody who stands at ease turned onto their back about the hips, from the REST pelvis with the legs laid straight
    from the rest pose, and laid on the covers by the measured drop;
  - **the ladder** puts each hand on a rung and each foot on a rung below, from the piece's own size and rung
    count (`climb_limbs`), a diagonal gait on a two-rung cycle; a hand whose next rung would be past the top holds
    the top rung a while, then lets go;
  - **a station** puts both palms on the work surface a shoulder width apart, in front of the person along the
    bench;
  - **a door** puts the nearer hand flat where the handle would be (the slab draws no handle yet).
- **A clip replaces a target pose in one line of the row** (`enter: (clip: ...)`).
- **Hands.** Two-bone arm IK (`apply_limbs`) to a target with the hand turned so its palm and fingers point as
  asked, the target measured to the middle of the palm and the palm's depth from the drawn skin
  (`HandRig::with_palm_depth`). A **grip library**, `data/characters/grips.ron` (relaxed, power, rung, pinch,
  staff, two_handed, flat), curls each finger's joints, **blended per finger**: a finger a grip does not name keeps
  the clip's own pose. Held things sit in `grip_r` and `grip_l` (`data/equipment.csv`'s `grip`); one whose grip has a
  second hand puts both hands on one shaft carried in front (`two_handed_limbs`).
- **On a planet the ground moves (2026-12-26).** Whoever walks there stays where they are in the picture's own space and the ground goes by
  under them. Read as standing still, they glided with still legs and left no track in the snow. Each frame says how far the ground went
  (`feet_ground::ground_went`): the motion is read without it (`own_motion`, upright whatever way up is there) and a foot held to the
  ground goes along with it (`FootPlacer::carried`). A walk there is, foot for foot, the walk aboard (`a_walk_on_a_planet_is_a_walk`).
  A tram's floor is the same case (`Rides::took`, `feet_in_a_tram_stand_as_they_do_on_a_platform`). Where up turns with every step, only
  the way since the last frame is turned upright, never the place itself (`a_walk_round_a_drum_is_a_walk`).
- **Look-at.** The neck, upper neck and head turn toward a point (shares 0.3, 0.3, 0.4, within 70 degrees of yaw,
  40 up and 55 down), then the eyes take what is left (25 and 20 degrees), at a person's turn rate
  (`turning::LOOK`, 150 degrees a second). The player's head follows the camera's aim, another player's their yaw
  and pitch, and a crew member within 4 m looks at the player when the player is in front of them. Near bodies and
  the player only.
- **True first person.** The same body is drawn for the eye camera with the neck and everything under it folded to
  the base of the neck (`collapse_subtree`), so the eye sees its arms, legs and clothes and never the inside of its
  head. The camera rides the eyes' midpoint through a VIEW offset (`Camera::view_offset`, low-passed over 0.06 s);
  the capsule, reach and footing still read the standing eye. The shadow keeps the head: the unfolded pose is
  pushed a second time for the shadow maps only (`skin_shadow_only`).
- **A hand opens a hinged door** (decision 16). The swing row of `data/blueprints/opening_styles.ron` has
  `hand: (reach_m: 0.40, touch_m: 0.42, swing_rate: 1.0, sprint_mps: 5.5)` (`door_anim::HandOpen`); a style without
  it still opens itself. A walking person reaches for the handle from about 0.9 m; the door starts to swing when
  their feet are within 0.40 m of the handle (where the shortest body's arm meets it) or 0.42 m of its face, so
  nobody stands stuck at a shut door. It swings AWAY from whoever opens it, at a walking pace, is pushed ahead of
  anyone walking through (`door_anim::push_open`), and stops blocking the walk once it moves. The palm stays on the
  slab while it passes. A sprint, another player faster than 5.5 m/s and an animal still open it at its
  `open_dist`.
- **On a seat high for the body, the legs hang** (decision 17). Seated, only the lower leg swings, about its knee
  (`feet::solve_seated_leg`): onto the floor when the floor is within the shin's reach, and hanging toward it when
  not. The thighs stay on the seat, and nothing is stretched.
- **The check** is the interaction probe (`src/engine/anchor_probe.rs`, judged by
  `scripts/lib/anchor-probe-check.js`, rules `hips_on_seat`, `hands_on_rungs`, `hands_on_surface`,
  `hand_on_handle`, `head_hidden`, `legs_hang`): each near person's touching vertices, skinned with the palette the
  GPU draws, against the thing they touch.

**Rules this rung taught:**

- **A red twin can pass by accident**: with warping off, the female still sat almost right on the couch and the male
  on the chair. A check that must fail names the body that really misses (`crowd_act`'s `body=`).
- **Measure contacts on the drawn mesh**: the seat flesh with trousers on, not the hips joint. A database built at
  load should label each interaction clip's contact frames the same way, per body.
- **Time phases where the gameplay is, and send the phase, not the pose.** Rung 3's captured interactions keep
  that wire.
- **The interface held**: every interaction is "the anchor's row, the phase, the time, where it stands", and the
  solver behind it is a function of those. Motion matching's interaction search takes the same rows as its goal.

**Known limits:**

- Lying, climbing, a bench and a door are target poses. A captured lie-down (sitting on the edge and swinging the
  legs up) and ladder climb, from the free motion-capture sets at rung 3 (CMU, ACCAD, 100STYLE), would replace them.
- Held things are not drawn (no item has a model): the hands close in their grips. What each hand holds does not
  cross the network, so another player's hands stay open.
- A crew member's activity names no anchor yet: the crowd's timetable (crowd-simulation.md rung 3) gives each
  activity an anchor, and the same rows then seat them.
- Climbing moves the hands and feet on a fixed two-rung cycle from the capsule's height; a climb clip would carry
  the body's sway.
- Hand doors swing away from whoever opens them, so a home's door swings either way. A real door swings one way,
  and the person pulling it steps back, which the body cannot do yet (a question for the operator).
- A skirt's cloth sags between the thighs through a seat (skinned cloth; cloth simulation or a seated garment shape
  would fix it), and thighs read 2.6 to 4.7 cm into a cushion: neither the body nor the seat is soft.
- Another player's sprint is judged by their speed, not their key. A dev stand-in opens no door.

## 18. Gestures (2026-12-23)

A gesture is a short clip laid over whatever the body is doing: a punch, a swing of something held, being hit.
Made for how a hit feels ([alien-invasions.md](alien-invasions.md) section 14); the first of 3.1's second layer.

- **Data:** `data/characters/gestures.ron`. Each names its clips, used in turn, and for each clip the second at
  which its blow lands. `scripts/gen-quaternius-clips.js` measures that from the hands. A gesture is asked for
  with the time until the blow is heard, and starts partway into its clip so that the two agree.
- **Code:** `crates/humanity-animation/src/gesture.rs`; `AnimationRuntime::gesture` asks for one by a figure's key,
  and `draw_people` lays it over the graph's pose, before the feet are placed and the hands put on things.
- **What it moves:** the body from the spine up, or in first person the arms alone, because the head carries the
  view. The first joint of the part takes the way it faces in the clip, whatever the hips under it do;
  otherwise a punch that turns the hips would go off to the side. Legs, hips and bone lengths are untouched.
- **What it gives way to:** hands that are on something (a rung, a workbench) stay on it.
- **The clips** are `Punch_Cross`, `Punch_Jab`, `Sword_Attack` and `Hit_Chest` of Quaternius' Universal Animation
  Library (CC0), the file the crew's other clips come from.
- **Not built:** other people's swings on a server (nothing says they swung), and creatures' own movements, which
  need their skeletons first (rung 5).

## 19. How people stand (2026-12-25)

Whoever stood still did it like the clip library's fighter: legs wide, hunched, fists up. In a crowd that shows more
than any face. Now everybody stands at ease, each in a way of their own, and the fighter's stance is for fights.

- **Data:** `data/characters/standing.ron`, in the words of `poses.ron`: the feet under the hips, the weight on one leg
  and the other hip let down, a slow breath, a sway of 6 mm, and seven ways to stand: at ease, arms folded, a hand on the
  hip, hands behind the back, hands in front, looking around, and talking with small gestures. A new way is a new row; a
  way with `moves` does things on the way, such as a nod. A mistake is named in the log, and until it is mended everybody
  stands on guard.
- **A movement like any other:** each row is worked out once for each body at load (`Standing::bake`), in memory, as a
  looped clip at ten frames a second: the pose struck, the breath and the sway laid over it, and the legs solved in every
  frame so that the feet stay where they are. A joint that never moves keeps one frame. From then on it is sampled and
  blended like a walk, so a crowd that stands costs a frame what one that walks does. Nothing of it crosses the network.
- **Who stands how** (`stands` in `src/engine/animation.rs`, `Standing::way_at`) is worked out anew every frame from the
  person's own number (`figure_seed`) and the clock, with nothing remembered:
  - the crew and the people of a town each take another way every 25 to 70 seconds;
  - each time, and for you and other players as often, the weight goes over to the other leg, the arms and the back as in a mirror
    (`Standing::sides_at`, 2027-01-01); half of them have the other foot in front, for good;
  - they talk with their hands only when somebody is within 1.8 m and the two face each other, and look around only when
    nobody has their eye;
  - you, another player, and whoever holds something, stand at ease;
  - whoever plays an attacker (`on_guard` in `characters.ron`), and anybody for 8 seconds after a blow given or taken,
    stands on guard: the clip `guard`.
- **The change** from one way to another takes 0.9 seconds and moves no foot: the feet are in the same place in all of them, and while
  the hips go over to the other leg the ankles stay within 15 mm of it, which the planted feet hold (`Animator::stand_as`). Up to guard it is a quarter of a second, and the feet do move.
- **The hands:** the grip `relaxed` lays the fingers side by side and the thumb beside the palm (`together`,
  `thumb_in_deg` in `grips.ron`). A hand can lie on a part of the body (`on`), in a photo pose too.
- **Not built:** leaning on a wall or a rail, sitting down on what is near,
  and gestures that go with what is said. A hand on the hip is put there from the joints, so on somebody much heavier than
  the body as made it can go into them.

## 20. A face that lives (2026-12-25)

People near you blink, look about, and now and then meet your eye; they look content and now and then smile. The operator, of two people on a
street: they look "very outside graphics wise compared to the rest of the ship"; a face that never moves was part of it.

- **Eight joints more, in a near person's own mesh alone** (`crates/humanity-animation/src/face.rs`): one for each lid,
  turning about the middle of its eyeball, one for each corner of the mouth and one for each cheek. They hang on the head, and their
  palette rows follow the body's. The body's own skeleton, its clips and everybody further off know nothing of them.
- **What goes with a lid is measured on the face as shaped** (`FaceRig::new`, `hang`): the opening between the lids as
  the eye's own look has it (`eyes::Opening`), and from it how far each lid has to go at every place along it. So eyes of every
  size and slant shut over their whole width, the lashes with them. Shutting is seven eighths the upper lid's work.
- **The eyes** rest on one thing for a second or two, jump (21 ms and 2.2 ms a degree) and rest again, mostly near straight ahead.
  When you stand within 5 m and nearly in front of somebody, about two of five rests are on you: each eye is aimed by itself, so up
  close they turn in. The upper lid follows four fifths of a look up or down, the lower a third.
- **Blinks** come about every four seconds, each person in their own time, a few of them twice. Someone lying down has their eyes shut.
- **Nobody's face is blank** (2026-12-28; the operator: "Can we have them be happy/glad/pleased?"). At rest it shows a share of a whole
  smile, each person's own, by their mood: content for most, busy at a workplace, tired for some late in the evening, startled in an
  alarm. Moods are rows in `characters.ron` (`face`, `moods`).
- **A whole smile** takes the corners of the mouth up 4.2 mm and out 3.4 mm, the cheeks up 2.6 mm and the lower lids up 5 degrees: a mouth
  that smiles alone looks false. Each person's goes more up or more out, and one side a little further.
- **It is meant for somebody.** When somebody comes up to them or looks at them, when they talk with you or are your friend, or when
  somebody else stands before them, it mostly warms into a whole smile after a moment of their own, stays some seconds and fades
  over two to four (`Feeling` in `face.rs`, `warms` in the file). They look at whom they smile at. So a room never smiles all at once.
- **To look at it:** showcase `smile`: `0` everybody at rest, `1` a whole smile, `auto` as they feel.
- **Not there yet:** the fold from nose to mouth and the small lines by the eyes that a smile deepens, and lips that move in talk.
- **Nothing is sent.** What a face does is worked out from the clock, whose it is (`moves`) and who has come up to them, on each
  person's own computer, so two people beside each other may each find that somebody is looking at them. Your own eyes go where you
  look and blink; you see it in a mirror. Somebody posed for a photograph holds still, content or smiling.
- **The man's eyes stand 6.5 degrees wider open** than MakeHuman made them (`eyes_open_deg` in his body's file). His upper lids lay
  across the pupils, which read as a scowl.
- **The numbers** are `face` in `data/characters/characters.ron`.
- **The checks:** `people_blink_each_in_their_own_time`, `eyes_now_and_then_meet_whoever_stands_in_front`,
  `a_face_rests_content_and_warms_to_whoever_comes_up` and `a_mood_shows` (`face.rs`), and
  `a_face_blinks_looks_and_smiles` (`src/engine/animation_look_tests.rs`): rays from the middle of each eyeball against the skin as
  the rows move it, on both bodies.

Not yet: lips that move with a person's voice, brows, and a head that turns to whoever it meets (a crew member's does, section 17).

## 21. Many people at once (2027-01-01)

Code: `src/engine/people_pose.rs`, `src/engine/animation.rs` (`draw_people`), `src/renderer/simpler_figures.rs`,
`crates/humanity-core/src/thin.rs`, `src/renderer/in_view.rs`. Numbers: `tiers` in `data/characters/characters.ron`.

With a town out of doors, moving everybody took 10 to 17 ms of every picture on one core, nearly half of it the hair of the sixteen
people nearest, and drawing them about 8 ms of the graphics card's time (measured 2027-01-01, town square, evening, highest graphics,
the ship without its spine). Five things now keep that small, and none of them is meant to be seen:

- **Everybody's movement is a piece of work of their own, shared between all the cores.** `draw_people` goes in three steps. One after
  the other, everybody is made ready (`Ready`: their own mesh, their clothes, their shoes), since those share the wardrobe and the room
  on the graphics card. Then `pose_everybody` moves them, each with their own `Figure` and nothing else to write to. Then they are
  handed to the renderer in their order (`Posed`). Nothing goes by who was done first, so the picture is the same with one core and
  with all: `everybody_moves_the_same_between_many_cores_as_on_one`.
- **Who is far off or out of the picture moves less often.** Under 4.5 % of the picture's height (a grown-up 34 m off) somebody goes
  0.06 s from one movement to the next, under 1.8 % (85 m) 0.12 s, and whoever is out of the picture 0.06 s, since only their shadow
  may be in it. The next movement makes up for the whole time, their place goes on in every picture, and while a mirror is in sight
  nobody counts as out of it. It is a reuse: the Dev page's switch moves everybody every time.
- **Hair far off is not worked out at all.** Between 8 and 10 m the swing that is shown gets smaller, and further off hair goes with
  head and shoulders alone. As far off as they look, so a zoomed lens brings them nearer (`fades_m` in `data/characters/hair.ron`;
  `hair_further_off_swings_less_and_never_jumps`). Half as many steps from 4 m on were tried and left out: they put an end 6 cm
  elsewhere.
- **Simpler figures far off.** Each region of the shared bodies and of the shared clothes gets two shorter lists of triangles over the
  same points, made by folding away the points whose loss moves the surface least (a quadric error; Garland and Heckbert, 1997), on a
  thread of its own as the body or the garment comes. They lie behind the wardrobe in the body's index buffer, so a simpler figure is
  another range to draw: bones, sliders, materials and shadows know nothing of it. One is drawn where the distance it may be off by is
  less than 0.7 of a dot on a screen of 1,440 rows.
- **Who is out of the picture is not drawn.** Everybody past the sixteen nearest was sent whole even behind the eye; now they are asked
  as everything else is (`InView::has_ball`). Shadows and mirrors ask for themselves.

To see what each does: showcase `cores_off` 32, `people_seldom` 0, `people_simpler` 0, `draw_unseen` 1; the cost is
`cpu.people_moved` inside `cpu.animation`.

## References

- MotionBricks: README, model cards and ONNX guide, https://github.com/NVlabs/motionbricks; the
  paper, https://arxiv.org/abs/2604.24833. Licences: the finding linked at the top.
- Motion matching: Simon Clavet, "Motion Matching and The Road to Next-Gen Animation", GDC 2016.
- Learned motion matching: Holden, Kanoun, Perepichka and Popa, ACM Transactions on Graphics, 2020;
  example code (MIT), https://github.com/orangeduck/Motion-Matching.
- Inertialization: David Bollo, "Inertialization: High-Performance Animation Transitions in 'Gears of
  War'", GDC 2018.
- glTF 2.0 skins: https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html.
- VRM 1.0 humanoid bone names: https://github.com/vrm-c/vrm-specification.

## Earlier documents this replaces

Deleted 2026-12-19 in the docs condense pass (CLAUDE.md, Keep It Stupid Simple); each can still be
read from git at the commit named, for example `git show 1e9c3e1c5:docs/game/character_customization_roadmap.md`.

- `game/character_customization_roadmap.md` (at 1e9c3e1c5): the first customization roadmap (body, base suit and attachment layers; six phases).

Its layer model is not yet carried by any section above, so it is kept here word for word:

> 1. **Body layer**
>    - human morphology parameters
>    - rig + physics constraints
>
> 2. **Base suit layer (always on)**
>    - form-fitting full-body pressure/safety suit
>    - supports visual style parameters without removing protective baseline
>
> 3. **Attachment layers**
>    - skirts, blouses, belts, bandoliers, jewelry, gloves, socks, shoes, backpacks, etc.

Its goal: "Support a customizable human character with realistic body physics and a continuous base suit layer (~1mm conceptual thickness) that always remains present, plus attachable style layers." Its requirement: "Cosmetic identity must remain portable across offline, p2p, and dedicated modes."
