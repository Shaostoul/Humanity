# Difficulty -> Simulation Fidelity Matrix

> **Superseded (2026-12-11):** by [game-modes.md](../design/game-modes.md), section 2, which describes difficulty as built: 18 gameplay settings, each with named levels (Off where a system can be off, a softened default, Realistic), in `data/gameplay/levels.json`, and a server's presets in `data/gameplay/presets.json` ([server-rules.md](../design/server-rules.md)). Kept as a record of the March 2026 five-rung ladder (Baby/Creative to Realistic) mapped to fidelity levels L0 to L3; neither the ladder nor its `FidelityPreset` enum was ever built.

Goal: map player-facing difficulty to simulation depth in a controlled, deterministic way.

## Difficulty ladder

1. Baby/Creative
2. Easy
3. Medium
4. Hard
5. Realistic

## Fidelity levels

- L0: disabled
- L1: abstract
- L2: medium systems
- L3: high-fidelity (organ-level, complex interactions)

## Matrix (authoritative per session)

| System Domain | Baby/Creative | Easy | Medium | Hard | Realistic |
|---|---:|---:|---:|---:|---:|
| Hydration/Energy | L1 | L2 | L2 | L3 | L3 |
| Injury | L0 | L1 | L2 | L2 | L3 |
| Organ Damage | L0 | L0 | L1 | L2 | L3 |
| Disease | L0 | L1 | L2 | L2 | L3 |
| Affect/Stress | L1 | L1 | L2 | L2 | L3 |
| Skill Degradation/Fatigue | L0 | L1 | L2 | L2 | L3 |
| Animal Welfare Dynamics | L0 | L1 | L2 | L2 | L3 |
| Crop/Soil Interdependence | L1 | L1 | L2 | L2 | L3 |

## Authority rule

Fidelity difficulty is session-authoritative, not per-player, to avoid net desyncs and progression exploits.

## Accessibility overrides

UI and teaching guidance can be personalized per player, but simulation law remains session-authoritative.

Examples:
- child mode gets simplified UI explanations while simulation remains Medium for the session
- adult mode can show full diagnostics in Realistic sessions

## Implementation note

Expose difficulty as a `FidelityPreset` enum in core session orchestration to ensure deterministic toggles and policy checks.
