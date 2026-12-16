# 08-V1-MODULE-BACKBONE

This is the first executable backbone for Humanity's "teach everything" trajectory.

Principle: start with high-impact self-sustainability modules, then expand breadth and fidelity.

> **"Module" = a feature or content domain (a systems module or a `data/` domain), not
> a Cargo crate.** The code is a Cargo workspace today: the root package in `src/` and the
> crates under `crates/` (the root `Cargo.toml`'s `[workspace] members`, each with a card in
> [../crates/README.md](../crates/README.md)). A domain below may live in either. See
> `00-START-HERE.md`. **Checked against the code 2026-12-16:** the three data files named
> here exist; this page is the 12-module plan as first written, not a status list.
> Many of these already exist in some form, water/electrical/plumbing basics map to
> `data/food_system.ron`, `electrical.ron`, `hvac.ron`; check `docs/STATUS.md` and
> `docs/FEATURES.md` before assuming a listed module below is unbuilt.

---

## V1 target modules (first 12)

## Foundation (shared by all)

1. **core-units-math**
- dimensional units, conversions, tolerances, geometry

2. **core-time-weather**
- clock/calendar, seasonal cycles, weather effects

3. **core-materials**
- material properties (wood/metal/clay/glass/fiber/soil/water)

## Homesteading essentials

4. **module-water-systems**
- collection, storage, filtration, sanitation, contamination risk

5. **module-soil-ecology**
- soil composition, amendments, erosion, microbe activity

6. **module-crop-systems**
- planting/growth/harvest, pests, disease, weather interactions

7. **module-food-preservation**
- drying, canning, fermentation, spoilage/safety constraints

8. **module-energy-basics**
- fuel/thermal/electrical basics, storage and load management

## Trade and infrastructure essentials

9. **module-carpentry**
- measuring, joins, load paths, tool handling, defects

10. **module-electrical-basics**
- circuits, power budgeting, fault and fire safety

11. **module-plumbing-basics**
- pressure, gravity feed, drainage, leaks, sanitation interfaces

## Human capability + teaching

12. **module-health-first-aid**
- injury triage, stabilization, prevention, recovery concepts

---

## Required cross-cutting engine modules (parallel workstream)

- **core-lifeform-model** (all species entities and physiology interface)
- **core-cognition-affect** (thoughts/feelings/stress/load abstraction)
- **core-skill-progression** (skill trees/mastery)
- **core-teaching-graph** (competency graph and lesson generation)

These are required to support your lifeform-depth goal.

---

## Definition of "done" for each V1 module

- Has a module spec using `07-MODULE-SPEC-TEMPLATE.md`
- Has at least one simulation scenario
- Has a teach/assessment loop
- Exposes stable APIs to game + app surfaces
- Documents lifeform parity level per species class
