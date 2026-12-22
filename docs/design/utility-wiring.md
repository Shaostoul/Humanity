# Utility wiring -- connection ports + cables/conduit with real specs

> **Status:** Stage 1 SHIPPED (v0.604): the data model + cable registry + physics, isolated + tested
> (`crates/humanity-core/src/utilities.rs`; its registry rows are size rows of the material catalog,
> `data/piping/pipe_materials.ron`, since 2026-11-02). Stages 2-4 below are the wiring-in plan. Read
> this before touching any cable / port / conduit code. Companion: `docs/design/sim-realism-roadmap.md`
> (gap #2, #11, #15), `docs/design/conduits-node-graph.md` (the routing graph this sits on top of).
> **Next layer (planned 2026-11-01):** [spline-routing.md](spline-routing.md), runs laid along
> surfaces as curves, with materials and sizes as data, "to code" rules by profile, features and
> anchors along a run, and the cable checks run on the real routed length at runtime.

## The rule

Power, water, air, and data do NOT magically transmit through the air. They travel through **cables**
and **plumbing** that have real limits -- volts, watts, amps, gauge (AWG), ampacity, shielded vs
unshielded. A machine declares physical IN/OUT **ports** by utility: a teleporter needs electricity;
an aeroponic tower needs water + electricity; a sink needs hot AND cold water. Cables are rated and a
run can be **under-spec** (it fails the buildability check / trips at runtime). We start with **copper**
grounded in real NEC ampacity; a late-game mission upgrades all copper to a **room-temperature
superconductor**. Home-grade vs industrial-grade is a real distinction (a home doesn't need a 55 A
shielded industrial feeder for a lamp).

## Data model (`crates/humanity-core/src/utilities.rs`)

- **`Utility`** -- a deliberately CLOSED enum (Electricity, Water, HotWater, Air, Data, Fuel, Nutrient,
  Waste, and since 2026-12-22 Beads: metal and plastic beads poured down a pipe to the printers,
  [ore-to-parts.md](ore-to-parts.md) section 4.4). Closed on purpose: each utility has *distinct physics*
  (electricity = ampacity + voltage drop; water = flow + pressure), so adding one is a real code decision. Infinite-of-X lives in the
  conduit *catalog*, not here.
- **`Port { utility, dir: In|Out|Bidirectional, label, watts, flow_lpm, anchor }`** -- a physical
  connection point on a machine, with a local `anchor` offset so it has a real SPOT on the body.
- **`ConduitType`** (registry rows) -- material (Copper/Aluminum/Superconductor), `awg`, `ampacity_a`,
  `voltage_max`, `ohm_per_m` (for voltage drop), `diameter_mm`/`flow_max_lpm` (fluids), `shielded`,
  `grade` (Home/Commercial/Industrial), `cost_per_m`.
- **Registry:** the size rows of the one material catalog, `data/piping/pipe_materials.ron`
  (infinite-of-X; the old `data/utilities/conduits.ron` until spline routing rung 0 merged it in on
  2026-11-02, every id kept; `conduit_types()` is a flat view of it). Copper 14/12/10 AWG (home), 6 AWG
  (industrial, shielded), the `sc_room_temp` superconductor upgrade target, plus two water pipes
  (Stage 2). Real NEC ampacities + resistances.

## Physics (tested)

- `check_cable(cable, load_watts, volts, length_m) -> CableCheck { Pass | Warn | Fail }`: amps =
  watts/volts; round-trip voltage drop = I*R*2L; **Pass** if amps <= 80% ampacity (NEC continuous
  derate) AND drop < 3%, **Warn** to ampacity / 5% drop, **Fail** beyond (or over the voltage rating).
- `cheapest_cable_for(load, volts, length)` -- the auto-picker the buildability report uses (cheapest
  copper that Passes).
- `awg_to_mm2(awg)` -- standard geometric AWG -> cross-section (for display + future resistance).

## Staged plan

- **Stage 1 (v0.604, SHIPPED):** the module above -- pure data + physics + the registry, fully
  unit-tested, NOT yet wired into machines. Zero risk to existing data/behaviour.
- **Stage 2 (v0.605, SHIPPED):** `MachineDef` gained `#[serde(default)] ports: Vec<Port>` + a
  `derive_ports()` fallback (electrical ports inferred from `power`; fluid ports must be declared).
  `MachineConnection` gained `#[serde(default)] spec: Option<String>` (a pinned conduit id; None =
  auto-pick). `buildability_report()` gained a **"Conduits"** check: per power run, compute the load
  the cable serves + the run length (from the machines' world offsets), then validate the pinned cable
  or auto-pick the cheapest copper via `cheapest_cable_for()` -> Pass/Warn/Fail. The water pump +
  aeroponic tower carry explicit ports in `home.ron`; the editor's info cards show every port.
- **Stage 2b (v0.606, SHIPPED):** a **"Power circuit"** buildability check -- union-find over the
  power graph (connections + power conduit edges, traversing junction nodes); every electrical LOAD
  must share a component with real generation (a battery is storage, not a source). This is the
  design-time half of "no magic transmission". The seed `home.ron` was rewired from a symbolic diagram
  into a physically connected network (PV array + wind + generator -> battery bus -> loads).
- **Stage 3 (v0.607, SHIPPED):** runtime power-flow gating -- each spawned power entity carries a
  `PowerCircuit { island }` (from `electrical_islands`), and `ElectricalSystem` balances + sheds PER
  ISLAND instead of summing the world. A load on an unconnected circuit is shed. Entities without the
  component share one bucket (the old global behaviour).
- **Stage 3b -- water (v0.608, SHIPPED):** the `PlumbingSystem` mirrors the electrical one for water,
  and adds the first POWER -> WATER consequence chain. Water producers/consumers derive from machine
  PORTS (`flow_lpm`); a cistern's capacity comes from `MachineDef.storage`; `water_islands` groups them.
  A producer/consumer flagged `needs_power` only flows while the SAME entity's `PowerConsumer` is enabled
  -- cut the power (or shed it) and the pump stops, the cistern drains, `days_autonomy` ticks down. The
  live `WaterStatus` shows on the Home page next to Live power. (`crates/humanity-systems/src/plumbing.rs`,
  `crates/humanity-core/src/ecs/components.rs` WaterTank/WaterProducer/WaterConsumer/PlumbingCircuit.)
- **Stage 3c (next):** generalise the runtime gate so a powered TRANSPORT machine (pump) gates delivery
  across a chain, and add a water buildability check (every fixture reaches a source/tank).
- **Stage 4:** editor UX -- wire port A -> port B with a gizmo, pick the cable type, per-port render
  anchors, and the **superconductor upgrade mission** (swap every copper run for `sc_room_temp`).

## Why keep `MachinePower` AND add `ports`

`MachinePower` (the live `ElectricalSystem` role) stays; `ports` is additive with a `derive_ports()`
bridge. That's the only migration that doesn't break the live electrical sim, `buildability_report`,
or the byte-identical `home.ron` round-trip tests. Every new field is `#[serde(default)]` so every
existing data file parses unchanged -- non-negotiable.
