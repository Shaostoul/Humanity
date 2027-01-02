//! humanity-animation: one body and one animation system for the player, the other players and the
//! crew (docs/design/character-animation.md; its card is docs/crates/humanity-animation.md).
//!
//! Rung 1 of the plan, built 2026-11-08: the humanoid skeleton standard (`humanoid`, `role_map`,
//! `skeleton`), poses and the GPU's pose palette (`pose`), clips sampled from imported keys and baked
//! onto a body by role (`clip`, `retarget`), and the locomotion state machine with its idle, walk,
//! run and turn blend spaces (`graph`), fed by speed and turn rate read from positions (`motion`),
//! with the near and middle drawing tiers (`tiers`) and the data files that tie it together
//! (`library`).
//!
//! Rung 2a, 2026-11-09: feet on the world (`feet`): contacts labelled on every clip at load, the
//! ground under each foot asked of the engine through a trait, two-bone analytic leg IK on each
//! person's reshaped skeleton, the pelvis lowered by the larger drop, the foot turned to the slope
//! about a toe pivot, foot locking and stair footsteps; and the graph's crouch and jump inputs.
//!
//! Rung 2b, 2026-11-10: interactions anchored to things (`interact`): sitting, lying, climbing a
//! ladder, standing at a station and a hand on a door's handle, each an anchor row of
//! `data/characters/interactions.ron` that objects name, the clips' contact frames warped onto the
//! real anchor; two-bone arm IK with a grip library blended per finger; look-at; and the
//! first-person body's hidden head.
//!
//! Gestures, 2026-12-23 (`gesture`): a punch, a swing or being hit, laid over what the body is doing.
//!
//! Poses, 2026-12-24 (`poses`): a person standing still for a photograph, waving or doing a handstand.
//!
//! Your ghost, 2026-12-26 (`ghost`): your own body, see-through, while you are outside it, and where its hands are.
//!
//! Standing, 2026-12-25 (`standing`): how people stand when they do nothing, each in a way of their own.
//!
//! WHAT IT IS NOT: no GPU code, no egui, no glTF reader, no network. The engine reads the files
//! (`assets::skin`) into `humanity_core::skin_data` and draws the palettes this crate writes
//! (`renderer::skinning`); the relay never compiles this crate, because animation is cosmetic and
//! never crosses the network (plan section 8.5: "Never poses").
//!
//! THE BODY IS DATA. Nothing here names a body, a rig, a clip or a state: the body, the role map
//! that turns its bone names into humanoid roles, the clips and the graph are files under
//! `data/characters/` (CLAUDE.md, Infinite-of-X), so a MakeHuman, a SOMA or a Quaternius rig is a
//! new role map and a new body file, not code (the operator, 2026-11-08: build it body-agnostic so
//! "the body is an asset choice, not a code choice").
//!
//! NOTHING KEPT ACROSS RUNS. Clips are retargeted in memory at load from the source files and never
//! written to disk (plan section 8.7); the engine rebuilds the library when the files change and,
//! with the reuse switch off, every few seconds (`engine::animation`).

pub mod animals;
pub(crate) mod cells;
pub mod clip;
pub mod cloth_moves;
pub mod cores;
pub mod cuts;
pub mod dyes;
pub mod ease;
pub mod eyes;
pub mod face;
pub mod falls;
pub mod feet;
pub mod finer;
pub mod gesture;
pub mod ghost;
pub mod graph;
pub mod humanoid;
pub mod interact;
pub mod joint_map;
pub mod hair;
pub mod hair_light;
pub mod hair_moves;
pub mod layers;
pub mod light;
pub mod brows;
pub mod lashes;
pub mod lean;
pub mod library;
pub mod look;
pub mod motion;
pub mod muscles;
pub mod near_skin;
mod over_skirt;
pub mod pose;
pub mod seams;
pub mod poses;
pub mod own_body;
pub mod retarget;
pub mod role_map;
pub mod sizes;
pub mod skeleton;
pub mod skin_light;
pub mod standing;
pub mod steps;
pub mod strands;
pub mod tiers;
pub mod upright;

pub use clip::{Clip, ClipSet, SourceClip};
pub use feet::{FeetDef, FeetReport, FootFrame, FootMode, FootPlacer, FootRig, Ground, GroundHit, StepInfo};
pub use gesture::Gestures;
pub use graph::{Animator, Graph, GraphDef, LocomotionInput};
pub use humanoid::{HumanoidDef, Tier};
pub use interact::{AnchorDef, AnchorKind, Anchors, Engagement, Grips, HandRig, HandTarget, Limbs, LookState, Phase};
pub use library::{BodyDef, CharacterLibrary, CharactersDef, ClipDef, DressChoice, LoadedBody, Tint};
pub use look::{GarmentKind, LookLibrary, Part, PersonInputs, PersonMesh};
pub use motion::MotionTracker;
pub use poses::{PoseDef, Poses};
pub use pose::{Pose, Trs, MAX_ACTIVE_MORPHS, MORPH_SLOTS, PALETTE_ROWS_PER_JOINT};
pub use role_map::RoleMap;
pub use skeleton::Skeleton;
pub use standing::Standing;
pub use tiers::{DrawTier, Tiers};

/// Reads a RON data file with the house's options (comments allowed, `Some(...)` written out).
pub(crate) fn parse_ron<T: serde::de::DeserializeOwned>(text: &str, what: &str) -> Result<T, String> {
    ron::from_str(text).map_err(|e| format!("{what}: {e}"))
}

#[cfg(test)]
mod fixtures;
#[cfg(test)]
mod tests;
