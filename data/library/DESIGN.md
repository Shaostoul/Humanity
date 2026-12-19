# DESIGN.md

## Purpose

This document defines what **design** means within Humanity.

Design is binding technical law.  
It translates human principles into enforceable structure.

Design does not describe aspirations.  
Design defines what is allowed, what is constrained, and what is forbidden.

---

## Authority

Design inherits authority from the Humanity Accord.

All design documents are constrained by:
- human dignity
- non-domination
- harm minimization
- transparency
- repair-first responsibility

These constraints are formally defined in:
- `docs/design/accord_constraints.md`

No design decision may bypass or reinterpret those constraints.

---

## Role of Design

Design exists to ensure that:

- reality is modeled honestly
- causality is explicit
- systems are understandable
- power is bounded
- failure is visible and correctable

Design is the layer where ambiguity is removed.

---

## What Design Is

Design is:
- deterministic
- inspectable
- testable
- constrained
- explainable

Design defines:
- how systems behave
- how data is interpreted
- how time advances
- how failure manifests

---

## What Design Is Not

Design is not:
- narrative
- ideology
- aspiration
- persuasion
- entertainment framing

Design does not:
- define ethics
- define values
- define meaning

Those belong to the Accord.

---

## Relationship to Other Design Documents

- `docs/README.md` routes the docs tree, this folder included (`design/README.md` is a short note
  on early navigation drafts, not this folder's scope)
- `accord_constraints.md` defines ethical and human limits
- the authority separation is the precedence list in
  [06-SOURCE-OF-TRUTH-MAP](/library#06-source-of-truth-map), and the execution flow as
  built is [frame-loop.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/frame-loop.md) (`architecture.md`, which defined both, is superseded)
- system documents define bounded behavior
- schemas define data shape

DESIGN.md exists to assert **design as law**, not to enumerate content.

---

## Closing Statement

Good design prevents abuse by making abuse impossible to hide.

Design is restraint applied deliberately, so freedom remains real.

## Carried from architecture.md and engine_entrypoints.md

The two early documents this one replaces held rules that still stand:

- **Code is downstream of truth.** The engine implements constraints, enforces invariants and runs
  state changes; it never redefines a rule, overrides the Accord or encodes policy quietly.
- **Determinism by default.** Given the same inputs, the engine gives the same outputs; anything
  nondeterministic says so (today: seeded random streams per system, ecs-and-systems.md).
- **Data is checked.** Data is validated against its schema when it is read; data that fails is
  refused or moved aside, with the reason said plainly, never silently used.
- **Interfaces show, never invent.** The app's pages and tools may show state, explain causes and
  help authoring; they may not invent truth, hide which rule applied or skip validation.
- **Degrade safely.** When an optional part is missing, the rest keeps working and says what is
  missing.

## Earlier documents this replaces

Deleted 2026-12-19 in the docs condense pass (CLAUDE.md, Keep It Stupid Simple); each can still be
read from git at the commit named, for example `git show 1e9c3e1c5:docs/design/architecture.md`.

- `architecture.md` (at 1e9c3e1c5): the early "architecture as law" statement (the Accord, design, data, engine and interface layers; its `design/systems/` folders and five-phase update were never built that way). Its rules are folded in above under "Carried from architecture.md and engine_entrypoints.md".
- `engine_entrypoints.md` (at 1e9c3e1c5): the pre-code rule that no engine code be written before the Accord, schemas and failure modes were complete; its determinism and authority rules are folded in above.
