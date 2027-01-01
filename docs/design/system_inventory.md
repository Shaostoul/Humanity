# system_inventory.md

**Status (2026-12-11):** most of this catalog, and most of the "later" list, now exists as code in
`crates/humanity-systems/src/`. Systems that tick every frame are registered, in order, in
`src/engine/sim_boot.rs` (24 on this date); systems with code but no tick yet are listed with their
reason in `DEFERRED_SYSTEMS` in `tests/engine_wiring_lint.rs`. Where each entry stands:

- **Ticking:** Farming (`farming/`), Construction (`construction/`), Energy (`solar.rs`,
  `electrical.rs`), Storage (`inventory/`, spoilage in `food.rs`), Transport (`vehicles/`),
  Education (`skills/`, `quests/`), and from the later list Water (`plumbing.rs`), Manufacturing
  (`manufacturing.rs`), Materials (the mining drone, `mining.rs`) and Climate/Atmosphere
  (`atmosphere.rs`, `weather.rs`). Health is not a system of its own: wounds and illness
  (`wounds.rs`, `illness.rs`) are applied by the registered FoodSystem, which owns the body.
- **Code but deferred (not ticking):** Ecology (`ecology.rs`), Population (`aging.rs`,
  `genetics.rs`), Governance (`governance.rs`; the platform's real voting is relay-side), Waste
  (`waste.rs`), Safety (`fire.rs`, `disasters.rs`), the water cycle (`hydrology.rs`) and cargo
  routes (`transportation.rs`, taken out 2026-12-31: nothing ever used it).
- **No game system yet:** Conflict Resolution, Communications.

The `systems/` folder this catalog points to below was never made; each system's design lives in
`docs/design/<system>.md` (the rule under "How to Add a System"), and the built-versus-planned
picture is kept in [../STATUS.md](../STATUS.md).

## Purpose

This document lists candidate systems expected to exist over time.

This is a **non-binding catalog**:
- it does not define behavior
- it does not grant authority
- it does not replace system specifications in `systems/`

Its purpose is navigational:
- to prevent scope confusion
- to expose missing system coverage
- to help contributors choose bounded work

All systems listed here must comply with:
- `docs/design/accord_constraints.md`
- `docs/design/simulation_laws.md`
- `docs/design/realism_constraints.md`

---

## System Catalog

### Farming
Scope: plant growth, soil, water, nutrients, pests, harvest, preservation inputs.  
Interfaces: ecology, economy, storage, health, education.

### Construction
Scope: assembly of structures/tools/machines from materials under load and wear constraints.  
Interfaces: resources, energy, transport, storage, economy.

### Health
Scope: injury, illness, fatigue, recovery, nutrition effects, medical interventions.  
Interfaces: farming, economy, education, population.

### Energy
Scope: generation, storage, conversion, distribution, efficiency, maintenance.  
Interfaces: construction, transport, storage, ecology.

### Storage
Scope: capacity, spoilage, preservation conditions, loss, contamination.  
Interfaces: farming, health, economy, transport.

### Transport
Scope: movement costs (time/energy), capacity, routing, wear, logistics.  
Interfaces: economy, construction, energy, storage.

### Ecology
Scope: environment states, cycles, biodiversity effects, regeneration/depletion.  
Interfaces: farming, health, resources, long-term viability.

### Population
Scope: demographics, roles, skill distribution, care load, social stability indicators.  
Interfaces: governance, education, economy, health.

### Governance
Scope: decision processes, delegation, accountability mechanics as modeled constraints.  
Interfaces: conflict resolution, economy, population.

### Conflict Resolution
Scope: non-violent resolution pathways, mediation, separation, containment thresholds.  
Interfaces: governance, population, harm minimization.

### Education
Scope: competency development, assessment, apprenticeship structures, explanation rules.  
Interfaces: all systems (education is cross-cutting).

---

## Candidate Systems (Later)

These are likely needed but should remain bounded and justified:

- Water (treatment, distribution, contamination)
- Waste (sanitation, recycling loops, hazards)
- Materials (extraction/processing/refinement under constraint)
- Manufacturing (process chains, tooling, quality)
- Communications (information flow constraints, reliability)
- Safety (hazard modeling, prevention, incident response)
- Climate/Atmosphere (local environmental modeling where relevant)

---

## How to Add a System

Add a system here only when:
- the domain cannot be cleanly represented as a submodule of an existing system
- it requires distinct rules, constraints, and failure modes
- it has clear interfaces to other systems

Then create the authoritative specification in:
- `docs/design/<system>.md`

---

## Closing Note

Systems are the engines of consequence.

This inventory exists to keep consequence organized and bounded.
