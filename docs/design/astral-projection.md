# Astral projection: out of your body as a ghost

Code: `src/engine/astral.rs` (the flight, what pulls you back, the body), `src/engine/astral_thread.rs` (the thread of light), `src/gui/pages/astral.rs` (the line and the question),
`src/engine/ghost.rs`, `src/engine/ghost_smoke.rs` (how the ghost looks). Data: `data/gui/astral_projection.ron`,
`data/characters/ghost.ron`, `data/effects/`. Key: `leave_body` (F9 as shipped) in `data/keybinds.toml`.

Operator, 2026-12-24: "I think we should turn the developer fly mode into astral projection mode. Body remains where you were. Ghost
you flies away. Pressing the button again comes up with a prompt to return immediately or being pulled back to your body or teleport
your physical body to where your ghost is."

## What it does (rung 1, built 2026-12-26)

- **F9 leaves your body.** It stays where it stands, sits or rides, with its eyes shut, and goes on breathing. You rise out of it,
  back and up, and fly where you look, through walls. The mouse turns you, the usual keys move you, sprint is faster, and the wheel
  changes how fast you fly. The leash is 10 km (`leash_m`).
- **F9 again asks** how you want to go back: be pulled back (a glide home in 1.7 seconds, first looking at your body, in the end the
  way it looks), go back now, or, with the cheats on, bring your body to where you are. Escape keeps flying.
- **A thread of light** hangs from your chest to your body's, and beads of light run along it, home (`src/engine/astral_thread.rs`,
  `thread` in the data file). It is dark right before your eyes, and walls hide it.
- **What happens to your body brings you back**, and a message says why: it was hurt, it is short of air, or something moved it.
- **"Reduce motion"**: no rising and no glide. You are outside at once, and for the way home the picture dims once and is light again.
- **The body is the game, the ghost is the view.** `Camera::position` is the body's eye all the while, so air, food, doors, steps and
  saving go on with it. What is drawn is seen from `Camera::photo`, the second view that photo mode made, and what is drawn finely
  near you or coarsely far off goes by `Camera::seen_from`. A ghost's hands take hold of nothing.
- **Flying the body itself** stays a developer's tool: the Cheats page's Fly mode, for the way to other planets. F9 ends it.

## Not yet

- **In the shared world** (rung 3) you cannot leave your body: nobody could see you there, so nobody would know that somebody is near.
  The plan: a server's rule (off, a radius, no limit), ours 30 m, in Peaceful places only, never into a home you were not let into,
  and everybody sees the ghost. Bringing the body is for moderators there, asked of the server and written in its log.
- **The look of leaving** (rest of rung 2): the body's skin see-through for a moment as you rise, a faint shimmer over the body left
  behind, a low fog that parts as you pass.
- **Round the ring** your up stays your body's: far round it the floor leans.
- **The homes that stand whole** are those round your body; past them you see their copies, which have no rooms to fly through.

## Cost

Nothing while nobody is out. Out: the ghost's own passes (docs/design/visual-effects.md) and the body, drawn whole as another
person's is. Nothing is sent over the network.
