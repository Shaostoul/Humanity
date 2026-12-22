//! Utility wiring -- connection ports + cables/conduit with REAL specs (v0.604).
//!
//! The operator's rule: power / water / air / data must NOT magically transmit through the air. They
//! travel through CABLES and PLUMBING that have real limits -- volts, watts, amps, gauge (AWG),
//! ampacity, shielded vs unshielded -- and a machine declares physical IN/OUT PORTS by utility (a
//! teleporter needs electricity; an aeroponic tower needs water + electricity; a sink needs hot AND
//! cold water). We start with COPPER, grounded in real NEC ampacity; a later mission upgrades copper
//! to a room-temperature superconductor.
//!
//! Stage 1 (this module): the pure DATA MODEL + the cable registry + the physics checks
//! (`check_cable`, voltage drop, `awg_to_mm2`). NO `#[cfg(native)]` gate -- this is plain serde
//! + math so it compiles under `relay` too. Wiring it into `MachineDef` ports + the buildability
//! report is the next increment; see `docs/design/utility-wiring.md` + `docs/design/sim-realism-roadmap.md`.
//!
//! The registry's rows live in the ONE material catalog since 2026-11-02 (spline routing rung 0):
//! `data/piping/pipe_materials.ron`, read by `crate::run_materials`, where each cable, pipe and data
//! medium is a size row of its material (or, for a radio link, a link row) under the same id it had
//! in the deleted `data/utilities/conduits.ron`. `conduit_types()` is a flat view of the rows the
//! checks can judge; rung 1 renames it with the run model.
//!
//! `Utility` is a deliberately CLOSED enum (not a data file): each utility has distinct physics
//! (electricity = ampacity + voltage drop; water = flow + pressure), so adding one is a real code
//! decision. Infinite-of-X lives in the material CATALOG and in machine ports.

use crate::words;
use serde::{Deserialize, Serialize};

/// A utility that flows through a cable/pipe. Closed on purpose -- distinct physics per kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Utility {
    Electricity,
    Water,
    HotWater,
    Air,
    Data,
    Fuel,
    Nutrient,
    Waste,
    /// What a printer melts, in grains that pour (docs/design/ore-to-parts.md section 4.4).
    Beads,
}

impl Utility {
    /// Every utility, for registries that must cover them all (the pipe marking scheme, 2026-10-04).
    pub const ALL: [Utility; 9] = [
        Utility::Electricity,
        Utility::Water,
        Utility::HotWater,
        Utility::Air,
        Utility::Data,
        Utility::Fuel,
        Utility::Nutrient,
        Utility::Waste,
        Utility::Beads,
    ];

    /// Lowercase id used in data + matched against the legacy `MachineConnection.kind` strings.
    pub fn id(&self) -> &'static str {
        match self {
            Utility::Electricity => "power",
            Utility::Water => "water",
            Utility::HotWater => "hot_water",
            Utility::Air => "air",
            Utility::Data => "data",
            Utility::Fuel => "fuel",
            Utility::Nutrient => "nutrient",
            Utility::Waste => "waste",
            Utility::Beads => "beads",
        }
    }
}

/// Which way a port moves its utility.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PortDir {
    /// The machine CONSUMES this utility (a load / sink).
    In,
    /// The machine SUPPLIES this utility (a source).
    Out,
    /// Either way (a bus / junction / battery terminal).
    Bidirectional,
}

/// A physical connection point on a machine: which utility, which direction, an optional electrical
/// load/supply (watts) or flow (L/min), and a local anchor offset so the port has a real SPOT on the
/// machine body you wire a cable to.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Port {
    pub utility: Utility,
    pub dir: PortDir,
    /// Short label ("mains in", "hot", "drain"...).
    #[serde(default)]
    pub label: String,
    /// Electrical load (In) or supply (Out) in WATTS. 0 for non-electrical or unspecified.
    #[serde(default)]
    pub watts: f32,
    /// Flow for a fluid/air port in litres/min (0 if N/A).
    #[serde(default)]
    pub flow_lpm: f32,
    /// Data throughput demand/supply for a DATA port in megabits/sec (0 if N/A). (v0.621)
    #[serde(default)]
    pub mbps: f32,
    /// Local anchor offset (metres, machine-local) -- where the cable/pipe attaches on the body.
    #[serde(default)]
    pub anchor: (f32, f32, f32),
}

impl Port {
    /// An electrical IN port (a load) drawing `watts`.
    pub fn elec_in(watts: f32) -> Port {
        Port { utility: Utility::Electricity, dir: PortDir::In, label: "power in".into(), watts, flow_lpm: 0.0, mbps: 0.0, anchor: (0.0, 0.0, 0.0) }
    }
    /// An electrical OUT port (a source) supplying `watts`.
    pub fn elec_out(watts: f32) -> Port {
        Port { utility: Utility::Electricity, dir: PortDir::Out, label: "power out".into(), watts, flow_lpm: 0.0, mbps: 0.0, anchor: (0.0, 0.0, 0.0) }
    }
    /// An electrical BIDIRECTIONAL port (a battery / bus terminal) rated to `watts`.
    pub fn elec_bidir(watts: f32) -> Port {
        Port { utility: Utility::Electricity, dir: PortDir::Bidirectional, label: "power".into(), watts, flow_lpm: 0.0, mbps: 0.0, anchor: (0.0, 0.0, 0.0) }
    }
    /// A fluid/air IN port for `utility` at `flow_lpm` litres/min.
    pub fn fluid_in(utility: Utility, flow_lpm: f32) -> Port {
        Port { utility, dir: PortDir::In, label: format!("{} in", utility.id()), watts: 0.0, flow_lpm, mbps: 0.0, anchor: (0.0, 0.0, 0.0) }
    }
    /// A port for the bead pipe: grains pour in (a printer) or out (a refinery's hopper).
    pub fn beads(dir: PortDir) -> Port {
        Port { utility: Utility::Beads, dir, label: "beads".into(), watts: 0.0, flow_lpm: 0.0, mbps: 0.0, anchor: (0.0, 0.0, 0.0) }
    }
    /// A DATA IN port (a device demanding `mbps` of throughput). (v0.621)
    pub fn data_in(mbps: f32) -> Port {
        Port { utility: Utility::Data, dir: PortDir::In, label: "data in".into(), watts: 0.0, flow_lpm: 0.0, mbps, anchor: (0.0, 0.0, 0.0) }
    }
    /// A DATA OUT port (an uplink supplying `mbps`). (v0.621)
    pub fn data_out(mbps: f32) -> Port {
        Port { utility: Utility::Data, dir: PortDir::Out, label: "data out".into(), watts: 0.0, flow_lpm: 0.0, mbps, anchor: (0.0, 0.0, 0.0) }
    }
}

/// What a conductor is made of. Drives resistance + ampacity + the upgrade path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConductorMaterial {
    Copper,
    Aluminum,
    /// Room-temperature/pressure superconductor -- the late-game upgrade target (near-zero loss).
    Superconductor,
    /// Glass fibre -- the data medium for fibre-optic links (immune to EMI, no RF emission). (v0.619)
    Glass,
    /// Radio / the air itself -- the "material" of a WIRELESS link (WiFi/Bluetooth/cellular). It emits
    /// RF, so it's the medium with a detectable + plant-affecting signature. (v0.619)
    Radio,
}

/// Build grade -- a home does not need industrial feeders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Grade {
    Home,
    Commercial,
    Industrial,
}

/// One cable, pipe or data medium as the checks see it: a flat view of a size row of the material
/// catalog (`crate::run_materials`, `data/piping/pipe_materials.ron`), or of a radio link row. Real-ish
/// specs so wiring teaches real engineering. For electricity: AWG gauge, ampacity (A), voltage
/// rating, shielded. A number the catalog has no source for reads 0 here, as the registry's serde
/// defaults did; only rows whose check's own number is known are in the view
/// (`RunMaterial::size_is_checked`).
#[derive(Debug, Clone)]
pub struct ConduitType {
    pub id: String,
    pub label: String,
    pub utility: Utility,
    /// What conducts: the material's conductor. None for a fluid line whose wall conducts nothing
    /// modelled (PEX). (conduits.ron called PEX "Copper"; the catalog does not.)
    pub material: Option<ConductorMaterial>,
    /// American Wire Gauge (electrical). 0 for non-electrical.
    pub awg: i32,
    /// Continuous current the cable can carry, AMPS (NEC-ish for copper). For a pipe: 0.
    pub ampacity_a: f32,
    /// Insulation/voltage rating, VOLTS.
    pub voltage_max: f32,
    /// Resistance per metre (ohm/m) of one conductor -- for voltage-drop. ~0 for a superconductor.
    pub ohm_per_m: f32,
    /// Pipe inner diameter (mm) for a fluid line; 0 for electrical. (The catalog's `bore_m`.)
    pub diameter_mm: f32,
    /// Max continuous flow (L/min) for a fluid line; 0 for electrical.
    pub flow_max_lpm: f32,
    pub shielded: bool,
    pub grade: Grade,
    /// Cost per metre (cred-equivalent) -- so the auto-picker chooses the cheapest cable that fits.
    pub cost_per_m: f32,
    // ── DATA media fields (v0.619): for `utility: Data` rows (ethernet / fibre / WiFi / ...).
    /// Throughput in megabits/sec (Cat6 ~1000, fibre ~10000, WiFi shared ~600). 0 for non-data.
    pub bandwidth_mbps: f32,
    /// A WIRELESS link (WiFi/Bluetooth/cellular): no physical cable, but emits RF. Wired = false.
    pub wireless: bool,
    /// RF emission level 0..1 (0 = none/shielded-wired/fibre; ~0.6 = a WiFi router). A real property of
    /// the medium, for the planned detection-signature layer (docs/design/detection-sensing.md). It does
    /// NOT harm plants: that v0.620 consequence was removed 2026-09-27
    /// (docs/reference/findings/2026-09-27-wifi-and-plants.md).
    pub rf_emission: f32,
    /// Max usable distance in metres (a wired run length limit ~100 m for Cat6; a wireless signal range).
    pub range_m: f32,
    /// One-way latency in milliseconds (fibre lowest; wireless higher) -- for teaching + future routing.
    pub latency_ms: f32,
    pub note: String,
}

impl ConduitType {
    /// Its name in the person's language: the catalog itself is read once, in English.
    pub fn label_words(&self) -> String {
        crate::data_words::said(&["piping/pipe_materials.ron"], &self.label)
    }

    /// The view of one size row of a material.
    pub fn from_size(material: &crate::run_materials::RunMaterial, size: &crate::run_materials::RunSize) -> ConduitType {
        ConduitType {
            id: size.id.clone(),
            label: size.label.clone(),
            utility: material.checked_as().unwrap_or(Utility::Electricity),
            material: material.conductor,
            awg: size.awg.unwrap_or(0),
            ampacity_a: size.ampacity_a.unwrap_or(0.0),
            voltage_max: size.voltage_max.unwrap_or(0.0),
            ohm_per_m: size.ohm_per_m.unwrap_or(0.0),
            diameter_mm: size.bore_m.map_or(0.0, |b| b * 1000.0),
            flow_max_lpm: size.flow_max_lpm.unwrap_or(0.0),
            shielded: size.shielded,
            grade: size.grade.unwrap_or(Grade::Home),
            cost_per_m: size.cost_per_m.unwrap_or(0.0),
            bandwidth_mbps: size.bandwidth_mbps.unwrap_or(0.0),
            wireless: false,
            rf_emission: size.rf_emission,
            range_m: size.range_m.unwrap_or(0.0),
            latency_ms: size.latency_ms.unwrap_or(0.0),
            note: size.note.clone(),
        }
    }

    /// The view of a radio link: no cable, but it emits RF.
    pub fn from_link(link: &crate::run_materials::LinkRow) -> ConduitType {
        ConduitType {
            id: link.id.clone(),
            label: link.label.clone(),
            utility: link.carries,
            material: Some(link.conductor),
            awg: 0,
            ampacity_a: 0.0,
            voltage_max: 0.0,
            ohm_per_m: 0.0,
            diameter_mm: 0.0,
            flow_max_lpm: 0.0,
            shielded: link.shielded,
            grade: link.grade,
            cost_per_m: link.cost_per_m,
            bandwidth_mbps: link.bandwidth_mbps,
            wireless: true,
            rf_emission: link.rf_emission,
            range_m: link.range_m,
            latency_ms: link.latency_ms,
            note: link.note.clone(),
        }
    }
}

/// The checkable rows of a catalog, in its order: each material's sizes whose check's number is
/// known, then the radio links.
pub fn checkable_rows(catalog: &crate::run_materials::RunMaterials) -> Vec<ConduitType> {
    let sizes = catalog
        .materials
        .iter()
        .flat_map(|m| m.sizes.iter().filter(|s| m.size_is_checked(s)).map(move |s| ConduitType::from_size(m, s)));
    sizes.chain(catalog.links.iter().map(ConduitType::from_link)).collect()
}

/// The cable/pipe/data registry the checks and pickers read, built once from the material catalog
/// (`crate::run_materials::run_materials`: the data folder's copy first, the built-in one if that is
/// missing or does not parse).
pub fn conduit_types() -> &'static [ConduitType] {
    static REG: std::sync::OnceLock<Vec<ConduitType>> = std::sync::OnceLock::new();
    REG.get_or_init(|| checkable_rows(crate::run_materials::run_materials()))
}

/// Look up a conduit type by id.
pub fn conduit_type(id: &str) -> Option<&'static ConduitType> {
    conduit_types().iter().find(|c| c.id == id)
}

/// AWG -> cross-section area (mm^2). The standard geometric relation: each 6 gauges ~ halves the area;
/// AWG 0 ('1/0' family approximated) anchors near 53.5 mm^2. Used for display + future resistance calc.
pub fn awg_to_mm2(awg: i32) -> f32 {
    // d(mm) = 0.127 * 92^((36-awg)/39); area = pi/4 * d^2.
    let d_mm = 0.127 * crate::det_math::powf(92f32, (36 - awg) as f32 / 39.0);
    std::f32::consts::PI * 0.25 * d_mm * d_mm
}

/// Verdict of checking a cable against a real electrical load.
#[derive(Debug, Clone, PartialEq)]
pub enum CableVerdict {
    /// Comfortably within ampacity + acceptable voltage drop (<3%).
    Pass,
    /// Carries it but marginal (near ampacity, or 3-5% drop) -- a real install would up-size.
    Warn,
    /// Over ampacity or >5% drop / over-voltage -- unsafe; would trip/overheat.
    Fail,
}

/// The result of an electrical cable check: verdict + the computed numbers + a human reason.
#[derive(Debug, Clone)]
pub struct CableCheck {
    pub verdict: CableVerdict,
    pub amps: f32,
    pub drop_pct: f32,
    pub reason: String,
}

/// Check an ELECTRICAL cable against a load: amps = watts / volts; voltage drop over the round-trip
/// length = I * R * 2L. Pass if amps <= 80% ampacity (NEC continuous-load derate) AND drop < 3%;
/// Warn up to ampacity / 5% drop; Fail beyond, or if the cable's voltage rating is below the circuit.
pub fn check_cable(cable: &ConduitType, load_watts: f32, volts: f32, length_m: f32) -> CableCheck {
    if cable.utility != Utility::Electricity {
        return CableCheck { verdict: CableVerdict::Fail, amps: 0.0, drop_pct: 0.0, reason: words::tf("construction.checks.not_a_cable", &[("name", &cable.label_words())]) };
    }
    let volts = volts.max(1.0);
    let (verdict, amps, drop_pct) = cable_figures(cable, load_watts, volts, length_m);
    let ampacity = cable.ampacity_a.max(0.001);
    let reason = if cable.voltage_max > 0.0 && volts > cable.voltage_max {
        words::tf("construction.checks.cable_volts", &[("volts", &format!("{volts:.0}")), ("max", &format!("{:.0}", cable.voltage_max))])
    } else {
        words::tf(
            "construction.checks.cable_load",
            &[
                ("amps", &format!("{amps:.1}")),
                ("rated", &format!("{ampacity:.0}")),
                ("cable", &cable.label_words()),
                ("drop", &format!("{drop_pct:.1}")),
                ("metres", &format!("{length_m:.1}")),
            ],
        )
    };
    CableCheck { verdict, amps, drop_pct, reason }
}

/// `check_cable`'s numbers without its words: the verdict, the amps and the voltage drop in percent.
/// The auto-picker asks it of every cable in the registry for every run, and shows no words.
fn cable_figures(cable: &ConduitType, load_watts: f32, volts: f32, length_m: f32) -> (CableVerdict, f32, f32) {
    let volts = volts.max(1.0);
    let amps = load_watts.max(0.0) / volts;
    // Round-trip voltage drop: out + return conductor.
    let v_drop = amps * cable.ohm_per_m * 2.0 * length_m.max(0.0);
    let drop_pct = (v_drop / volts) * 100.0;
    let ampacity = cable.ampacity_a.max(0.001);
    let over_voltage = cable.voltage_max > 0.0 && volts > cable.voltage_max;
    let verdict = if over_voltage || amps > ampacity || drop_pct > 5.0 {
        CableVerdict::Fail
    } else if amps > ampacity * 0.8 || drop_pct > 3.0 {
        CableVerdict::Warn
    } else {
        CableVerdict::Pass
    };
    (verdict, amps, drop_pct)
}

/// Pick the CHEAPEST electrical cable in the registry that PASSES the load (the auto-picker the
/// buildability report uses). Returns None if nothing in the catalog can carry it.
pub fn cheapest_cable_for(load_watts: f32, volts: f32, length_m: f32) -> Option<&'static ConduitType> {
    conduit_types()
        .iter()
        .filter(|c| c.utility == Utility::Electricity)
        .filter(|c| cable_figures(c, load_watts, volts, length_m).0 == CableVerdict::Pass)
        .min_by(|a, b| a.cost_per_m.partial_cmp(&b.cost_per_m).unwrap_or(std::cmp::Ordering::Equal))
}

// ── DATA / telecom links (v0.619) ───────────────────────────────────────────────────────────────
// Real media (copper ethernet, fibre, WiFi, ...) with real tradeoffs: bandwidth, range, latency, cost,
// and RF emission. Mirrors the electrical cable physics. See docs/design/telecom.md.

/// Verdict of checking a data link against a demand + run length.
#[derive(Debug, Clone, PartialEq)]
pub enum DataVerdict {
    /// Comfortably within bandwidth + range.
    Pass,
    /// Carries it but marginal (near bandwidth/range) -- a real install would up-rate.
    Warn,
    /// Over bandwidth or beyond range -- the link won't hold.
    Fail,
}

/// Result of a data-link check: verdict, the headroom numbers, and a human reason.
#[derive(Debug, Clone)]
pub struct DataCheck {
    pub verdict: DataVerdict,
    /// Demand as a fraction of the link's bandwidth (1.0 = at capacity).
    pub load_frac: f32,
    /// Run length as a fraction of the link's range (1.0 = at the edge).
    pub range_frac: f32,
    pub reason: String,
}

/// Every DATA medium in the registry (ethernet / fibre / WiFi / ...).
pub fn data_media() -> impl Iterator<Item = &'static ConduitType> {
    conduit_types().iter().filter(|c| c.utility == Utility::Data)
}

/// Look up a data medium by id (must be a `utility: Data` row).
pub fn data_medium(id: &str) -> Option<&'static ConduitType> {
    conduit_type(id).filter(|c| c.utility == Utility::Data)
}

/// Check a DATA link against a throughput demand (Mbps) over a run/link length (m). Pass if demand <=
/// 80% bandwidth AND length <= 80% range; Warn up to 100% of either; Fail beyond. A wireless link's
/// "length" is the distance to the far node (its signal range); a wired link's is the cable run.
pub fn check_data_link(link: &ConduitType, demand_mbps: f32, length_m: f32) -> DataCheck {
    if link.utility != Utility::Data {
        return DataCheck { verdict: DataVerdict::Fail, load_frac: 0.0, range_frac: 0.0, reason: words::tf("construction.checks.not_a_medium", &[("name", &link.label_words())]) };
    }
    let (verdict, load_frac, range_frac) = link_figures(link, demand_mbps, length_m);
    let medium = link.label_words();
    let (demand, bandwidth) = (format!("{demand_mbps:.0}"), format!("{:.0}", link.bandwidth_mbps));
    let (metres, reach) = (format!("{length_m:.0}"), format!("{:.0}", link.range_m));
    let reason = if load_frac > 1.0 {
        words::tf("construction.checks.link_slow", &[("demand", &demand), ("bandwidth", &bandwidth), ("medium", &medium)])
    } else if range_frac > 1.0 {
        words::tf("construction.checks.link_far", &[("metres", &metres), ("medium", &medium), ("range", &reach)])
    } else {
        words::tf(
            "construction.checks.link_ok",
            &[("demand", &demand), ("bandwidth", &bandwidth), ("metres", &metres), ("range", &reach), ("medium", &medium)],
        )
    };
    DataCheck { verdict, load_frac, range_frac, reason }
}

/// `check_data_link`'s numbers without its words: the verdict, and the demand and the length as
/// fractions of what the link carries and reaches.
fn link_figures(link: &ConduitType, demand_mbps: f32, length_m: f32) -> (DataVerdict, f32, f32) {
    let load_frac = demand_mbps.max(0.0) / link.bandwidth_mbps.max(0.001);
    let range_frac = length_m.max(0.0) / link.range_m.max(0.001);
    let verdict = if load_frac > 1.0 || range_frac > 1.0 {
        DataVerdict::Fail
    } else if load_frac > 0.8 || range_frac > 0.8 {
        DataVerdict::Warn
    } else {
        DataVerdict::Pass
    };
    (verdict, load_frac, range_frac)
}

/// The cheapest data medium that PASSES the demand over the length (the auto-picker for data runs).
/// Wireless media (no cable) are compared on `cost_per_m` too -- treat it as an amortised per-metre cost.
pub fn cheapest_data_link_for(demand_mbps: f32, length_m: f32) -> Option<&'static ConduitType> {
    data_media()
        .filter(|m| link_figures(m, demand_mbps, length_m).0 == DataVerdict::Pass)
        .min_by(|a, b| a.cost_per_m.partial_cmp(&b.cost_per_m).unwrap_or(std::cmp::Ordering::Equal))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_parses_with_copper_and_the_superconductor() {
        let types = conduit_types();
        assert!(!types.is_empty(), "the material catalog's checkable rows should load");
        for id in ["cu_awg14", "cu_awg12", "cu_awg10", "cu_awg6_ind", "sc_room_temp"] {
            assert!(conduit_type(id).is_some(), "missing conduit type {id}");
        }
        // The superconductor is near-lossless + the highest ampacity.
        let sc = conduit_type("sc_room_temp").unwrap();
        assert!(sc.ohm_per_m < 1e-4, "superconductor is ~lossless");
        assert!(sc.material == Some(ConductorMaterial::Superconductor));
    }

    #[test]
    fn awg_areas_are_realistic() {
        // AWG 12 ~ 3.31 mm^2, AWG 10 ~ 5.26 mm^2 (within a few %).
        assert!((awg_to_mm2(12) - 3.31).abs() < 0.2, "awg12 ~3.31 mm2, got {}", awg_to_mm2(12));
        assert!((awg_to_mm2(10) - 5.26).abs() < 0.3, "awg10 ~5.26 mm2, got {}", awg_to_mm2(10));
        assert!(awg_to_mm2(6) > awg_to_mm2(10), "lower gauge = thicker");
    }

    #[test]
    fn check_cable_passes_warns_and_fails() {
        let awg14 = conduit_type("cu_awg14").unwrap(); // ~15 A
        // 120 W @ 120 V = 1 A -> comfortable Pass on a short run.
        assert_eq!(check_cable(awg14, 120.0, 120.0, 5.0).verdict, CableVerdict::Pass);
        // 2000 W @ 120 V = 16.7 A -> over the 15 A ampacity -> Fail.
        assert_eq!(check_cable(awg14, 2000.0, 120.0, 5.0).verdict, CableVerdict::Fail);
        // A very long run pushes voltage drop past 5% even at a modest load -> Fail.
        let long = check_cable(awg14, 1200.0, 120.0, 120.0);
        assert!(matches!(long.verdict, CableVerdict::Warn | CableVerdict::Fail), "long run derates: {:?}", long);
    }

    #[test]
    fn auto_picker_returns_cheapest_that_fits_and_scales_with_load() {
        // A light load picks a thin (cheap) copper cable.
        let light = cheapest_cable_for(120.0, 120.0, 5.0).expect("a cable fits 1 A");
        // A heavy load needs a thicker (more expensive) cable -- and the light one must NOT suffice.
        let heavy = cheapest_cable_for(5000.0, 240.0, 5.0).expect("a cable fits ~21 A");
        assert!(heavy.ampacity_a >= light.ampacity_a, "heavier load -> >= ampacity cable");
        assert_eq!(check_cable(light, 5000.0, 240.0, 5.0).verdict != CableVerdict::Pass, true, "the light cable can't carry the heavy load");
    }

    #[test]
    fn data_media_parse_with_real_telecom_tradeoffs() {
        // The three Stage-1 media exist + carry the teaching tradeoffs (v0.619).
        let eth = data_medium("eth_cat6").expect("Cat6");
        let fiber = data_medium("fiber_om4").expect("fibre");
        let wifi = data_medium("wifi_6").expect("WiFi");
        // Fibre has the most bandwidth + range; WiFi the least range; only WiFi is wireless + emits RF.
        assert!(fiber.bandwidth_mbps > eth.bandwidth_mbps && eth.bandwidth_mbps >= wifi.bandwidth_mbps);
        assert!(fiber.range_m > eth.range_m && eth.range_m > wifi.range_m);
        assert!(wifi.wireless && !eth.wireless && !fiber.wireless, "only WiFi is wireless");
        assert!(wifi.rf_emission > 0.0 && eth.rf_emission == 0.0 && fiber.rf_emission == 0.0, "only WiFi emits RF");
        // A pipe / cable is NOT a data medium.
        assert!(data_medium("cu_awg12").is_none(), "an electrical cable is not a data link");
    }

    #[test]
    fn check_data_link_passes_warns_and_fails() {
        let eth = data_medium("eth_cat6").unwrap(); // 1000 Mbps, 100 m
        // 100 Mbps over 20 m -> comfortable Pass.
        assert_eq!(check_data_link(eth, 100.0, 20.0).verdict, DataVerdict::Pass);
        // 1500 Mbps over a 1000 Mbps link -> over bandwidth -> Fail.
        assert_eq!(check_data_link(eth, 1500.0, 20.0).verdict, DataVerdict::Fail);
        // 150 m on a 100 m cable -> out of range -> Fail.
        assert_eq!(check_data_link(eth, 100.0, 150.0).verdict, DataVerdict::Fail);
        // A WiFi link only reaches 30 m: 50 m away -> Fail (the wall-less ideal still can't reach).
        let wifi = data_medium("wifi_6").unwrap();
        assert_eq!(check_data_link(wifi, 100.0, 50.0).verdict, DataVerdict::Fail);
        // The auto-picker finds the cheapest medium that carries a modest short link (WiFi is cheapest).
        let pick = cheapest_data_link_for(100.0, 10.0).expect("something carries 100 Mbps over 10 m");
        assert!(pick.cost_per_m <= eth.cost_per_m, "auto-picks the cheapest that fits");
    }

    #[test]
    fn superconductor_carries_a_load_that_copper_cant() {
        // The upgrade payoff (v0.616): a big load over a long run -- 10 kW @ 240 V = 41.7 A over 100 m.
        let awg14 = conduit_type("cu_awg14").unwrap();
        let sc = conduit_type("sc_room_temp").unwrap();
        assert_eq!(check_cable(awg14, 10000.0, 240.0, 100.0).verdict, CableVerdict::Fail, "thin copper fails the big run");
        assert_eq!(check_cable(sc, 10000.0, 240.0, 100.0).verdict, CableVerdict::Pass, "the room-temp superconductor carries it");
    }

    #[test]
    fn a_pipe_is_not_an_electrical_cable() {
        // (Guards the utility-mismatch path even before pipes are wired.)
        for c in conduit_types().iter().filter(|c| c.utility != Utility::Electricity) {
            assert_eq!(check_cable(c, 100.0, 120.0, 1.0).verdict, CableVerdict::Fail);
        }
    }
}
