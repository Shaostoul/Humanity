# First-Person Controller Contract

> **Superseded (2026-12-11):** by [gravity-and-movement.md](../design/gravity-and-movement.md),
> which describes gravity as a vector sum and the ways a body moves, and by the code itself: the
> walk, the floor found by height, stairs, ladders and jumping in `src/engine/footing.rs`, the
> camera in `src/renderer/camera.rs` (jump, listed below as future, is built; see also
> [character-animation.md](../design/character-animation.md) section 15). Kept as a record of the
> early controller contract.

## Goals

- deterministic movement and stamina behavior
- renderer-agnostic controller core
- offline-first support with identical logic in host/dedicated modes

## State

- position (x,y,z)
- yaw/pitch
- stamina
- movement speed profile

## Inputs

- move_forward/back/left/right
- look_delta
- sprint toggle
- jump (future)

## Outputs

- new transform
- stamina delta
- movement event flags

## Constraints

- clamp pitch to avoid invalid camera flips
- bounded speed multipliers
- deterministic movement integration

## Integration points

- CLI adapter: textual move/look commands
- wgpu adapter: keyboard/mouse mapping
- network adapter: input replication or state snapshots
