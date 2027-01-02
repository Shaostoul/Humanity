//! Data-driven machine layout for the 3D home (First-Playable groundwork, v0.427).
//!
//! Pure data (serde) so it compiles under every feature set, the renderer placement
//! that turns these into primitives + connection pipes lives in `lib.rs::load_world`
//! (native only). Source file: `data/machines/home.ron`.
//!
//! Infinite-of-X: machines and the connections between them are DATA, not code. Add a type to
//! the one catalog (`data/machines/catalog.ron`, `catalog`), an `instance` or a `connection` to a
//! machine file, and it appears in the world, no Rust change.

use humanity_core::words;
use humanity_core::utilities::{
    check_cable, check_data_link, lightest_cable_for, plainest_link_for, conduit_type, data_medium,
    CableVerdict, DataVerdict, Port, PortDir, Utility,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

/// What each placed machine drew over its last game day: the record the meters read
/// (`MachineHome::day_draw`). The machines' own data, here since the crate split's rung 0 (it was
/// `systems::day_energy`); the simulation writes it.
pub mod day_energy;

/// Whose a placed machine is, the household's or the ship's, and the ship's own figures
/// (2026-11-21): a household's figures count only its own machines.
pub mod owner;
pub use owner::{Owner, ShipShare};

/// Screen walls (in-world screens rung 3, the control room, 2026-11-27): one entry expands at load
/// into one placed screen per page, the way `arrays` expands into machines.
pub mod screen_walls;
pub use screen_walls::ScreenWall;

/// The one machine catalog, `data/machines/catalog.ron` (minimum-home rung 1, 2026-12-12): every
/// machine and furniture type, defined once; machine files place them by name.
pub mod catalog;
pub use catalog::MachineCatalog;

/// Default placement-palette category for an untagged machine type. (v0.527)
fn default_category() -> String {
    "Machines".to_string()
}

/// One readout shown on a machine's info card: an icon (by `kind`), a value, and a
/// status that colors the icon. Placeholder/demo data until the machines are wired to
/// the live simulation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MachineStat {
    /// "power" | "water" | "storage" | "progress" | "heat" | "fuel" | "nutrient".
    pub kind: String,
    /// Human value, e.g. "120 W", "60%", "idle".
    pub value: String,
    /// "ok" | "warn" | "off" | "low". Colors the icon (green / amber / red-grey / amber).
    pub status: String,
}

/// A machine's role in the live electrical simulation. Spawned as ECS components by
/// `load_world` so the dormant `ElectricalSystem` (and `SolarSystem`) tick against the
/// home's real machines. Optional, so a machine with no electrical role omits it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MachinePower {
    /// Solar panel: output scales with the sun (peak watts at noon, zero at night).
    /// `average_watts` (2026-09-27): what the panel delivers to the home's loads
    /// averaged over a year at the home's site, after its system losses and the
    /// batteries' round trip (a PVWatts-class figure, quoted beside it in the
    /// data). The static power meters credit it for the day; absent, they fall
    /// back to `peak_watts` x the sun-hours they are given, which counts no
    /// losses at all. The live sim still follows the sun with `peak_watts`.
    Solar {
        peak_watts: f32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        average_watts: Option<f32>,
    },
    /// Steady generator: constant output while active. `fuel_lph` litres/hour
    /// of drum fuel burned while RUNNING (v0.733) — 0 (the serde default) = a
    /// free source that's always on, whose `watts` is therefore what it makes
    /// averaged over a day (a wind turbine's site average since 2026-09-27; its
    /// nameplate sits on its port, which sizes the cable); > 0 = a backstop
    /// genset that only runs when its island is short AND the batteries are
    /// low, drawing from the machine's own Container (empty drum = no watts).
    /// The static meters never count a backstop as what the home makes: they
    /// show what it can add while it runs, apart (2026-09-27).
    /// `fuels` (BUG-154, 2026-10-05): the item ids (`data/items.csv`) a
    /// backstop's engine is built to burn. Only these run it, only these go
    /// into its drum, and only these are offered by the drum's Store button
    /// (spawned as `ecs::components::BurnsFuels`); before, any "flammable"
    /// class item ran it, Paint, Glue and Crude Oil included. A backstop that
    /// names none burns nothing (see `BurnsFuels`); a free source names none.
    Generator {
        watts: f32,
        #[serde(default)]
        fuel_lph: f32,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        fuels: Vec<String>,
    },
    /// Power draw. `priority` 1 = critical (shed last), 5 = optional (shed first).
    /// `idle_watts` (2026-09-26): a work station (stove, oven, electronics
    /// bench) draws `watts` only while a craft runs at it and `idle_watts`
    /// otherwise. Absent = a steady load that always draws `watts`.
    /// `average_watts` (2026-09-27): a machine whose controller runs it below
    /// its full `watts` (an air handler on its speed curve, a fan or a
    /// humidifier holding a setpoint, a scrubber cycling) averages this over a
    /// day in its home at full planting, as the model measures it
    /// (farming::life_support_tests pins each figure to the measured balance).
    /// Since 2026-10-22 it is only the ESTIMATE: the power meters charge a
    /// placed machine what it really drew over its last game day
    /// (`machines::day_energy`), and this until it has run one. Absent = the
    /// estimate is its full draw (or its idle draw).
    Consumer {
        watts: f32,
        priority: u8,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        idle_watts: Option<f32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        average_watts: Option<f32>,
    },
    /// Battery bank: buffers surplus / supplies deficit (v0.473). Charges when generation exceeds
    /// consumption, discharges when it falls short, clamped by capacity + the charge/discharge rates.
    Battery { capacity_wh: f32, max_charge_w: f32, max_discharge_w: f32 },
}

/// A machine type: which primitive shape to draw it as, its size, color, display name,
/// and the stat readouts shown on its info card.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MachineDef {
    /// "box" | "cylinder" | "sphere" | "pyramid".
    pub shape: String,
    /// Meters. For box/pyramid: (width, height, depth). For cylinder: (radius, height, _).
    /// For sphere: (radius, _, _).
    pub size: (f32, f32, f32),
    /// Base color, linear 0..1 RGB.
    pub color: (f32, f32, f32),
    /// Display name shown on the floating label (e.g. "Solar panel").
    #[serde(default)]
    pub label: String,
    /// Placement-palette category (e.g. "Power", "Water", "Food", "Production"). Groups the type
    /// in the construction editor's footer palette. Data-driven (infinite-of-X): add a category by
    /// tagging types with it. Defaults to "Machines" so an untagged type still shows. (v0.527)
    #[serde(default = "default_category")]
    pub category: String,
    /// Stat readouts shown on the info card when you are close.
    #[serde(default)]
    pub stats: Vec<MachineStat>,
    /// Electrical role in the live sim (generator / consumer). None = not on the grid.
    #[serde(default)]
    pub power: Option<MachinePower>,
    /// Physical IN/OUT connection PORTS by utility (v0.605, the wiring system -- docs/design/
    /// utility-wiring.md). A teleporter declares an electricity IN; an aeroponic tower water + power
    /// IN. Optional + `#[serde(default)]` so every existing `home.ron` parses unchanged: a def with no
    /// declared ports falls back to `derive_ports()`, which infers electrical ports from `power`.
    #[serde(default)]
    pub ports: Vec<Port>,
    /// Bulk STORAGE this machine provides for a utility (v0.608): a cistern stores water, a silo food, a
    /// tank fuel. Optional + `#[serde(default)]`. Fluid capacity is litres. Drives the live PlumbingSystem
    /// (a cistern's level is a draining number, not a static "33 days" string).
    #[serde(default)]
    pub storage: Vec<MachineStorage>,
    /// What a line LEAVING this machine carries, by connection kind, where that is more specific
    /// than the kind's own group (2026-10-04, pipe marking review): water leaving the purifier is
    /// `potable_water`, water leaving an air handler's coil `condensate`. Each value is a content
    /// id the marking schemes mark (data/piping/marking_schemes.ron). A kind with no entry carries
    /// its group alone (a `water` line is marked fresh water), so a line is never marked more
    /// specifically than the machine it leaves says it is (`MachineHome::line_content`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub outlet_media: BTreeMap<String, String>,
    /// Water it takes in and gives back while it runs, liters a minute (2026-12-24): a purifier that cleans the tank
    /// beside it, round and round. None of it is used and none made, so the plumbing leaves it out; it is what is
    /// seen going through its pipes (`crate::pipe_flow`).
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub circulates_lpm: f32,
    /// Economy automation (v0.663): a recipe id from `data/recipes.csv` this machine runs
    /// CONTINUOUSLY against the home inventory whenever the inputs are in stock (the smelter
    /// auto-runs `smelt_iron`, the workbench `craft_hammer`). Spawns an `AutoRefine` ECS
    /// component; `CraftingSystem` does the rest. None = a machine with no auto production.
    #[serde(default)]
    pub auto_recipe: Option<String>,
    /// This machine is the home's garden irrigation (2026-09-25): while it is
    /// powered it waters every grow area and draws the plants' real daily
    /// litres from its plumbing island. With none powered, crops dry out
    /// unless watered by hand. Spawns an `Irrigator` marker.
    #[serde(default)]
    pub irrigates: bool,
    /// This machine's water is the HOUSEHOLD's use of a kind of fixture (2026-10-20, ship homes
    /// increment 7, decision 7 of docs/design/ship-homes-increment-7-plan.md): its ports carry what
    /// the household's people draw at fixtures of this kind in a day (data/home_outline.json's
    /// one-person fixture list, once for each resident), and every placed machine of the same kind
    /// in the same zone SHARES that one draw. Two showers split the household's showering between
    /// them: a second shower room adds taps, not a second day of showers, because real use follows
    /// the people, not the number of taps. The meter (`MachineHome::water_demand_lpm_of`) and the
    /// live plumbing (`ecs::components::HouseholdUse`, split every tick by systems::plumbing) share
    /// it the same way. False for a machine whose draw is its own: a pump, a tower, the irrigation.
    #[serde(default, skip_serializing_if = "is_false")]
    pub household_use: bool,
    /// The ship's own, that every home may put work on and none has a place for (the dock's printer,
    /// 2026-12-22): it takes orders like a machine at home, is never placed, and the build palette leaves it out.
    #[serde(default, skip_serializing_if = "is_false")]
    pub shared: bool,
    /// With `auto_recipe`: stop while this many of its first output are on
    /// hand (2026-09-26; `AutoRefine::keep`). None = run whenever it can.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_keep: Option<u32>,
    /// A bulk vessel (silo, fuel drum) shows its fill as a level gauge above
    /// it, like the water tanks (2026-09-26, engine::stock_piles). Furniture
    /// that holds goods (shelves, drawers) does not.
    #[serde(default)]
    pub level_gauge: bool,
    /// This machine is an electric grow light (2026-09-26): while it is
    /// powered, it lights the grow machines nearest it, as much canopy as its
    /// watts serve (farming::lighting), so green crops there keep growing
    /// after the sun sets (outdoor fields have only the sun).
    /// It needs a `Consumer` power role: an unpowered light gives no light.
    /// Spawns a `GrowLight` marker. See `farming::light_growth_rate`.
    #[serde(default)]
    pub lights_crops: bool,
    /// This machine is a bumblebee hive (2026-09-26): its bees pollinate the
    /// flowers of the indoor grow areas around it, as far as one colony's
    /// cited floor area reaches (farming::pollination,
    /// data/garden/pollination.ron). Spawns a `PollinatorHive` marker.
    #[serde(default)]
    pub pollinates_crops: bool,
    /// This machine is an exhaust fan (2026-09-26): while it is powered it
    /// exchanges the air of the grow room it stands in with the home's air,
    /// up to this many m3 an hour at full speed, which is what carries off
    /// the water the crops breathe out (farming::humidity,
    /// data/garden/humidity.ron). 0 = not a fan. Spawns a `Ventilator`.
    #[serde(default)]
    pub ventilation_m3_h: f32,
    /// With `ventilation_m3_h`: the fan is switched by a CO2 controller
    /// (2026-09-27), on while the air it stands in (a grow room's, or a
    /// fruiting tent's) holds more than this many ppm of carbon dioxide, on
    /// for the share of the time that holds it there, off below, drawing its
    /// watts for that share (farming::humidity, data/garden/humidity.ron THE
    /// CO2 FANS). 0 = a humidity-controlled fan.
    #[serde(default)]
    pub co2_setpoint_ppm: f32,
    /// This machine is a humidifier (2026-09-26): while it is powered and the
    /// home has water for the garden, it puts up to this many litres of water
    /// an hour into the air of the grow room it stands in, as much as holds
    /// the room at its setpoint (farming::humidity, data/garden/humidity.ron),
    /// and the litres come out of the home's tanks with the irrigation.
    /// 0 = not a humidifier. Spawns a `Humidifier`; needs a `Consumer` role.
    #[serde(default)]
    pub humidifies_l_h: f32,
    /// This machine is an air handler (2026-09-26, ship life support): while
    /// it is powered its fan pushes up to this many m3 an hour of the air it
    /// stands in (a grow room's, or the home's own) over a cold coil, which
    /// condenses the water out of it and sends it back to the tanks through
    /// its plumbing island (systems::life_support, data/life_support.ron).
    /// 0 = not an air handler. Spawns an `AirHandler`; needs a `Consumer` role
    /// and a water connection to the tanks.
    #[serde(default)]
    pub dehumidifies_m3_h: f32,
    /// This machine is a CO2 scrubber (2026-09-26, ship life support): while it
    /// is powered it takes carbon dioxide out of the air it stands in, up to
    /// this many kg a day at its rated inlet concentration (data/life_support.ron)
    /// and less in thinner air, and vents it overboard. 0 = not a scrubber.
    /// Spawns a `Co2Scrubber`; needs a `Consumer` role.
    #[serde(default)]
    pub scrubs_co2_kg_day: f32,
    /// This machine is a space heater (2026-10-05, BUG-155): while it runs it
    /// puts up to this many watts of heat into the air it stands in (a grow
    /// room's or a fruiting tent's, else the home's own air), as much as its
    /// thermostat needs to hold that air at `heat_setpoint_c` (farming::heat,
    /// data/garden/humidity.ron THE HEAT). 0 = not a heater. Spawns a
    /// `SpaceHeater`. Three kinds, each held by a data test
    /// (farming::heat_tests):
    /// - an electric resistance heater (a `Consumer` power role, no
    ///   `heat_cop`, no `burns_fuel`) turns all it draws into heat, so this
    ///   equals its Consumer watts;
    /// - a heat pump (2026-10-20, `heat_cop`) moves heat in from the air
    ///   outside the home, so its heat is its Consumer watts times its
    ///   coefficient of performance; this is that heat at its spec sheet's
    ///   rating point, and the air step works it out again from the
    ///   temperature it draws from (`heat_cop`);
    /// - a stove (2026-10-20, `burns_fuel`) draws no power and runs while its
    ///   box holds fuel; this is its heat output while it burns at full. Its
    ///   `burns_fuel` also says where its fire's air comes from
    ///   (`FuelBurn::combustion_air`).
    #[serde(default)]
    pub heats_w: f32,
    /// With `heats_w`: the temperature, C, its thermostat holds the air at;
    /// it does not run while the air is at or above it.
    #[serde(default)]
    pub heat_setpoint_c: f32,
    /// With `heats_w`: the lowest and highest settings of its thermostat, C,
    /// when its owner may change `heat_setpoint_c` (companion play rung 2,
    /// 2026-11-29: the walk-up card and Your home set it, through
    /// `humanity_systems::home_actions`). None = its setpoint stays its data's
    /// (a stove's air control is turned by hand, a job for a body). Spawns a
    /// `Thermostat`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heat_setpoint_range_c: Option<(f32, f32)>,
    /// With `heats_w`, a HEAT PUMP (2026-10-20): its coefficient of
    /// performance (heat delivered per watt drawn) by the temperature of the
    /// air it draws its heat from, as `(that air's C, COP)` points ascending,
    /// from the unit's spec sheet. The air step reads it at the temperature of
    /// the station's air around the home (`farming::heat`), straight lines
    /// between the points and the end points' values beyond them. Empty = not
    /// a heat pump. Spawns a `HeatPump`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub heat_cop: Vec<(f32, f32)>,
    /// With `heats_w`, a STOVE (2026-10-20): what it burns from its own box
    /// (`container_type`), how fast, and what the burning takes from the air
    /// (`FuelBurn`). None = burns nothing. Spawns a `FuelStove` and the
    /// `BurnsFuels` its box takes only those fuels by
    /// (`containers::vessel_takes`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub burns_fuel: Option<FuelBurn>,
    /// Typed-container archetype id from `data/containers/types.csv` (v0.728,
    /// "containers show contents"): a grain silo IS a `grain_silo_bin`, the
    /// fuel refinery a `steel_fuel_drum`. Spawns a `Container` ECS component
    /// (volume-capped, content-class typed — see containers.rs) so the walk-up
    /// card can show live contents + fill. None = not a material container.
    #[serde(default)]
    pub container_type: Option<String>,
    /// What this machine serves when the player presses E at it, by the names a built
    /// piece's blueprint uses (`construction::uses::StructureUse::from_provides`; first-hour
    /// audit F5, 2026-10-04): `Some("rest")` is somewhere to sleep, so the bedroom's bed
    /// sleeps you exactly as a bed you built does, where E only opened its card. Only `rest`
    /// acts at a machine (a machine's storage is used through its card). None: E opens the
    /// card. See `engine::built_uses::machine_use`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provides: Option<String>,
    /// Other machine types it works as (2026-12-22): a recipe made at one of them can be made at this
    /// one too, on its own power. The refinery's `["smelter"]`: it melts whatever a smelter does.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub works_as: Vec<String>,
    /// The interaction anchors this machine offers (character animation rung 2b, 2026-11-10): ids of
    /// `data/characters/interactions.ron`'s rows, each a place on it a person sits, lies or works
    /// (a chair's seat, a couch's three seats, a bed's edge and its mattress, a workbench's front).
    /// The rows say where on the machine each is, in its own frame; empty for a machine nobody uses
    /// with their body. See `engine::interact`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub anchors: Vec<String>,
    /// GLB model path (v0.734, docs/game/model-pipeline.md): rendered instead
    /// of the primitive shape when set. Resolved against the DATA dir first
    /// ("models/x.glb"), then the dev repo root ("assets/models/x.glb").
    /// Meters, Y-up, first mesh's first primitive, indexed triangles. The
    /// primitive stays the fallback when the file is missing or malformed —
    /// a bad model never blanks the machine.
    #[serde(default)]
    pub model: Option<String>,
    /// A finer model of the same size out of a download (data/models/packs.ron), drawn instead of `model` for who has
    /// installed it: the app's own is there for everybody, so a room is never grey boxes for want of a download (2027-01-01).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finer_model: Option<String>,
    /// The turn the finer one gets inside the box, as `model_yaw` is the app's own model's: their makers' fronts differ.
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub finer_yaw: f32,
    /// The turn the MODEL gets inside its box, degrees about up, glam's sense like the instance's
    /// `rotation` (model inspector rung 2, 2026-11-15; docs/design/model-inspector.md section 4): a
    /// model authored lying across the way its box runs (the double bed's long axis is the file's
    /// +Z, its box and its room run along x) is turned by data, never re-exported. A quarter turn at
    /// a time unless a model needs otherwise. Applied before the fit (`GltfCpuMesh::fit_for_machine`),
    /// so the fitted footprint, the box, the collision and the flush placement all agree; the
    /// interaction anchors (data/characters/interactions.ron) are in the model's frame and turn with
    /// it (`PlacedMachine::anchor_yaw_deg`). 0, the default: the model as authored.
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub model_yaw: f32,
    /// The piece's model leaves room behind it for a room's skirting (a recessed plinth or a back
    /// on feet), so it stands with its back against the wall above the skirting rather than against
    /// the skirting's face (room finishes rung 1 met furniture, 2026-11-15). False, the default: a
    /// solid back stands against the skirting's face, as real furniture does
    /// (`furniture_fit_tests`). Which a row is, and why, is said in its data comment.
    #[serde(default, skip_serializing_if = "is_false")]
    pub clears_skirting: bool,
    /// An in-world SCREEN on one face of this machine (in-world screens,
    /// rung 2; docs/design/in-world-screens.md): a flat display that shows a
    /// native app page the player can look at, click, scroll and type into.
    /// `None` for every machine that is not a display. A wall screen, a desk
    /// monitor and a console are all "a box with a screen on its front".
    #[serde(default)]
    pub screen: Option<ScreenDef>,
    /// An in-game CAMERA on this machine (in-world screens, rung 3): the
    /// machine is a camera post whose head looks along `(yaw_deg, pitch_deg)`
    /// with a `fov_deg` lens, and a screen whose source is
    /// `camera:<this instance's id>` shows what it sees. Yaw is about the
    /// vertical axis, 0 = the body's front (-Z at rotation 0), and the placed
    /// instance's `rotation` ADDS to it, so turning the post in the editor
    /// turns the camera. Pitch: positive looks up, negative down (a security
    /// camera on a post usually looks a little down). `None` for every
    /// machine that is not a camera. See `PlacedMachine::camera_pose`.
    #[serde(default)]
    pub camera: Option<(f32, f32, f32)>,
    /// The pixel size `(width, height)` a camera on this machine RENDERS at:
    /// the surface a `camera:<id>` screen is resized to on its first picture,
    /// whatever the wall's own `screen.px` says. The cost of a camera view
    /// is per pixel (the 2026-09-18 measurement: 17 ms for a 1280 x 720
    /// re-render in a 10 fps room, a full extra scene pass), so this is the
    /// one knob that makes a camera cheap: the default 640 x 360 is a
    /// quarter of the wall's pixels for roughly a quarter of the cost, and
    /// the wall quad's physical size is unchanged, the sampler scales the
    /// picture up. Only read for a machine that has a `camera`.
    #[serde(default = "default_camera_px")]
    pub camera_px: (u32, u32),
    /// A MIRROR on one face of this machine (2026-11-21, docs/design/mirrors.md): the face's glass
    /// reflects the room and the people in it, the player's own body included, drawn by the
    /// renderer's planar reflection (engine/mirrors.rs, renderer/mirror.rs). `None` for every
    /// machine that is not a mirror. Any piece in any catalog may carry one (a standing mirror, a
    /// wardrobe door, a bathroom cabinet): the infinite-of-X rule, a mirror is data, not code.
    #[serde(default)]
    pub mirror: Option<MirrorDef>,
}

/// Where a machine's mirror sits and what its glass does to the light (`MachineDef::mirror`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MirrorDef {
    /// Which face of the box carries the glass, as a screen's `face` ("front", the -Z face at
    /// rotation 0, "back", "left", "right", "top"). Unknown = front, with a warning.
    #[serde(default = "default_screen_face")]
    pub face: String,
    /// How far the glass is inset from the face's edges on every side, metres: the body's colour
    /// shows round it as the frame.
    #[serde(default)]
    pub frame_m: f32,
    /// What share of each colour of light the glass gives back (red, green, blue, 0..1). A
    /// silvered glass mirror returns about 85 to 90% of the light, a little more of the green,
    /// which the glass in front of the silver lets through best.
    #[serde(default = "default_mirror_tint")]
    pub tint: (f32, f32, f32),
}

pub fn default_mirror_tint() -> (f32, f32, f32) {
    (0.86, 0.88, 0.86)
}

/// What a stove burns (2026-10-20, `MachineDef::burns_fuel`): the fuel in
/// its own box, at `kg_per_h` while it gives its full heat (`heats_w`) and in
/// proportion to the share of the time its thermostat runs it
/// (`farming::heat`). Each kilogram burned takes `o2_kg_per_kg` of oxygen out
/// of the air its fire draws on, which `combustion_air` names; everything it
/// burns into goes up its flue, out of the home. The data carries each
/// figure's source.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FuelBurn {
    pub kg_per_h: f32,
    pub o2_kg_per_kg: f32,
    /// The item ids (`data/items.csv`) it burns; only these go into its box.
    pub fuels: Vec<String>,
    /// Where its fire gets the air it burns (2026-10-20): `Room`, the room it
    /// stands in, so its oxygen comes out of the home's air; or `Outside`,
    /// through an outside air kit, so it takes none of the home's (aboard, the
    /// ship's air beyond the home supplies it). Every stove must say which:
    /// there is no default, because the answer decides whether a sealed home
    /// loses its oxygen to the fire. See `ecs::components::CombustionAir` and
    /// docs/reference/findings/2026-10-20-stove-combustion-air.md.
    pub combustion_air: humanity_core::ecs::components::CombustionAir,
}

/// A heat pump's coefficient of performance at `source_c`, the temperature of
/// the air it draws its heat from (2026-10-20, `MachineDef::heat_cop`): a
/// straight line between the two points around it, the end point's value
/// beyond either end (a spec sheet gives no figure past its last test
/// temperature, so none is made up). None for an empty table.
pub fn cop_at(table: &[(f32, f32)], source_c: f64) -> Option<f64> {
    let first = table.first()?;
    let last = table.last()?;
    if !(source_c > f64::from(first.0)) {
        return Some(f64::from(first.1));
    }
    if source_c >= f64::from(last.0) {
        return Some(f64::from(last.1));
    }
    table.windows(2).find_map(|w| {
        let ((ta, ca), (tb, cb)) = ((f64::from(w[0].0), f64::from(w[0].1)), (f64::from(w[1].0), f64::from(w[1].1)));
        (source_c <= tb).then(|| ca + (cb - ca) * (source_c - ta) / (tb - ta).max(1e-9))
    })
}

/// The default camera render size (see `MachineDef::camera_px`).
pub const CAMERA_PX_DEFAULT: (u32, u32) = (640, 360);

fn default_camera_px() -> (u32, u32) {
    CAMERA_PX_DEFAULT
}

/// The resolved world pose of a placed camera machine (rung 3): where the
/// lens is and which way it looks, in the HOME frame the machine bodies are
/// drawn in. Built by `PlacedMachine::camera_pose`; the engine's camera
/// screen provider turns it into a renderer `Camera`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraPose {
    /// The lens position: the machine's top minus a small margin (the head
    /// sits at the top of the post), pushed to the FRONT face so the post's
    /// own body is behind the near plane and never blocks the view.
    pub position: (f32, f32, f32),
    /// Look yaw in degrees about the vertical axis, same convention as the
    /// machine `rotation` (0 = the body's front, -Z; 90 turns the front to
    /// -X): the def's yaw plus the instance's rotation.
    pub yaw_deg: f32,
    /// Look pitch in degrees, clamped to `CAMERA_PITCH_LIMIT_DEG` either way
    /// so a data typo can never point the lens past straight up or down
    /// (which would flip the view basis).
    pub pitch_deg: f32,
    /// Vertical field of view in degrees, clamped to a lens that can exist.
    pub fov_deg: f32,
    /// The pixel size the view is rendered at (`MachineDef::camera_px`,
    /// each side clamped to at least 1 so a zero in data cannot make a
    /// zero-sized texture).
    pub px: (u32, u32),
}

/// The most a camera may look up or down, in degrees. 89 leaves the look
/// basis well-defined (straight up would make "which way is up" ambiguous).
pub const CAMERA_PITCH_LIMIT_DEG: f32 = 89.0;
/// The narrowest and widest lens a camera def may ask for, in degrees.
pub const CAMERA_FOV_RANGE_DEG: (f32, f32) = (10.0, 150.0);
/// How far below the machine's top the lens sits, in metres: the head of a
/// camera post is the top of its body, and the lens is a little below the
/// very top edge.
pub const CAMERA_LENS_BELOW_TOP_M: f32 = 0.05;

impl PlacedMachine {
    /// The turn of the model's own frame in the world, degrees: the instance's `rotation` plus the
    /// def's `model_yaw`. The interaction anchors (data/characters/interactions.ron) are written in
    /// the model's frame (the bed's head is its file's +Z), so they are placed by this, not by
    /// `rotation` alone.
    pub fn anchor_yaw_deg(&self) -> f32 {
        self.rotation + self.model_yaw
    }

    /// Where its floating label hangs, which is also what E looks for: a little over its top, or in reach of
    /// somebody who stands at the foot of one that goes on up over them (the 14 m mast of the town square's
    /// camera, 2026-12-24).
    pub fn label_at(&self) -> glam::Vec3 {
        glam::Vec3::new(self.pos.0, (self.top_y + 0.4).min(self.pos.1 + LABEL_AT_MOST_M), self.pos.2)
    }

    /// Where this machine's camera looks from, when it has one. `None` for
    /// a machine whose def has no `camera`.
    pub fn camera_pose(&self) -> Option<CameraPose> {
        let (yaw_def, pitch_def, fov_def) = self.camera?;
        let yaw_deg = yaw_def + self.rotation;
        // The lens sits on the front face so the body is behind it. The
        // front face at rotation 0 is -Z; the yaw turns it about Y the same
        // way the renderer turns the body mesh (`Quat::from_rotation_y`).
        let yaw = yaw_deg.to_radians();
        let front = (-crate::det_math::sin(yaw), -crate::det_math::cos(yaw));
        let half_depth = self.size.2 * 0.5;
        let position = (
            self.pos.0 + front.0 * half_depth,
            (self.top_y - CAMERA_LENS_BELOW_TOP_M).max(self.pos.1),
            self.pos.2 + front.1 * half_depth,
        );
        Some(CameraPose {
            position,
            yaw_deg,
            pitch_deg: pitch_def.clamp(-CAMERA_PITCH_LIMIT_DEG, CAMERA_PITCH_LIMIT_DEG),
            fov_deg: fov_def.clamp(CAMERA_FOV_RANGE_DEG.0, CAMERA_FOV_RANGE_DEG.1),
            px: (self.camera_px.0.max(1), self.camera_px.1.max(1)),
        })
    }
}

/// What a machine's screen shows and how it sits on the body (rung 2).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ScreenDef {
    /// What the screen shows, as a source string parsed by
    /// `gui::screen_surface::ScreenSource::parse`: a page id from
    /// `gui::dispatch::page_id` ("avatar", "tasks", "chat", "watch", ...,
    /// optionally written "page:avatar"), or "watch:<stream id>" for a live
    /// stream, "camera:<machine instance id>" for an in-game camera,
    /// "video:<path>" for a clip, "web:<url>" for the readable web. An unknown
    /// string logs a warning and shows a notice screen; it never fails the load.
    pub source: String,
    /// Pixel size of the offscreen page render (width, height). Fixed per
    /// def so a screen's cost is known: 1280 x 720 is a wall screen, 1024 x
    /// 600 a desk monitor. The page is drawn at one egui point per pixel.
    pub px: (u32, u32),
    /// Which face of the box carries the screen. "front" is the box's -Z
    /// face at rotation 0 (glTF forward, docs/game/model-pipeline.md),
    /// rotated by the instance yaw about Y like the body. Also "back" (+Z),
    /// "left" (+X, the viewer's left when facing the front), "right" (-X)
    /// and "top" (+Y, read from the front). Unknown = front, with a warning.
    #[serde(default = "default_screen_face")]
    pub face: String,
    /// Bezel width in metres: the display is inset this far from the face's
    /// edges on every side, so the body's colour frames the picture.
    #[serde(default)]
    pub bezel_m: f32,
    /// Display brightness, the material's emissive strength. 1.0 = the page
    /// as drawn; above 1 glows against a dim room, below 1 dims it.
    #[serde(default = "default_screen_brightness")]
    pub brightness: f32,
}

pub fn default_screen_face() -> String {
    "front".to_string()
}

pub fn default_screen_brightness() -> f32 {
    1.0
}

/// The most pixels a screen's surface may have whatever its shape (in-world-screens.md, "Size and
/// shape"): one 1920 x 1080 frame. A page screen's cost is its egui pass and its texture (8 MB at
/// this cap), and since 2026-10-31 page screens take turns, one a frame; the cap keeps any one turn
/// inside the measured 2 to 3 ms of a 1280 x 720 page with room to spare.
pub const SCREEN_MAX_PIXELS: f64 = 1920.0 * 1080.0;
/// The widest a screen's surface may be, in pixels: well inside every GPU's texture limit.
pub const SCREEN_MAX_WIDTH_PX: f64 = 4096.0;
/// The narrowest either side of a screen's surface may be, in pixels.
pub const SCREEN_MIN_SIDE_PX: f64 = 64.0;

/// The pixel size of a screen's surface for a picture `display` metres wide and high (in-world
/// screens, any size, 2026-11-06): the def's pixel HEIGHT is kept, so a page reads the same size on
/// any screen of a kind, only bigger on a bigger one, and the width follows the picture's aspect
/// (16:9 is 1280 x 720, 32:9 is 2560 x 720 for a 720-pixel def). Past [`SCREEN_MAX_WIDTH_PX`] or
/// [`SCREEN_MAX_PIXELS`] both sides scale down together, so the aspect holds.
pub fn screen_px_for_shape(def_px: (u32, u32), display: (f32, f32)) -> (u32, u32) {
    let h = def_px.1.max(1) as f64;
    let aspect = (display.0.max(1e-3) as f64 / display.1.max(1e-3) as f64).clamp(0.05, 20.0);
    let (mut w, mut hh) = (h * aspect, h);
    if w > SCREEN_MAX_WIDTH_PX {
        let s = SCREEN_MAX_WIDTH_PX / w;
        w *= s;
        hh *= s;
    }
    if w * hh > SCREEN_MAX_PIXELS {
        let s = (SCREEN_MAX_PIXELS / (w * hh)).sqrt();
        w *= s;
        hh *= s;
    }
    (w.round().max(SCREEN_MIN_SIDE_PX) as u32, hh.round().max(SCREEN_MIN_SIDE_PX) as u32)
}

/// The body size of a screen machine whose PICTURE is `display` metres (width, height) on `face`:
/// on that face the body is the picture plus the bezel on every side, and the body's third size
/// (its depth behind the face) is the def's. "front"/"back" span x and y, "left"/"right" z and y,
/// "top" x and z; an unknown face is read as "front", the way the screen quad reads it.
pub fn body_size_for_display(def_size: (f32, f32, f32), face: &str, bezel: f32, display: (f32, f32)) -> (f32, f32, f32) {
    let b2 = 2.0 * bezel.max(0.0);
    let (dw, dh) = (display.0.max(0.01) + b2, display.1.max(0.01) + b2);
    let (w, h, d) = def_size;
    match face {
        "left" | "right" => (w, dh, dw),
        "top" => (dw, h, dh),
        _ => (dw, dh, d),
    }
}

/// The picture size (width, height) in metres of a screen body `size` on `face` with `bezel`: the
/// inverse of [`body_size_for_display`], what the build editor starts a resize from.
pub fn display_size_of(size: (f32, f32, f32), face: &str, bezel: f32) -> (f32, f32) {
    let b2 = 2.0 * bezel.max(0.0);
    let (w, h, d) = size;
    let (a, b) = match face {
        "left" | "right" => (d, h),
        "top" => (w, d),
        _ => (w, h),
    };
    ((a - b2).max(0.01), (b - b2).max(0.01))
}

/// Bulk storage a machine provides for one utility (v0.608). `capacity` is litres for a fluid
/// (Water/HotWater/Fuel), or units/kg for a solid (Food/Nutrient).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MachineStorage {
    pub utility: Utility,
    pub capacity: f32,
}

impl MachineDef {
    /// Every model this may be drawn as, each with its turn: the app's own, and the finer one out of a download.
    pub fn models(&self) -> impl Iterator<Item = (&str, f32)> {
        let own = self.model.as_deref().map(|m| (m, self.model_yaw));
        own.into_iter().chain(self.finer_model.as_deref().map(|m| (m, self.finer_yaw)))
    }

    /// The machine's physical ports: the declared `ports`, and the electrical one its `power` role
    /// implies unless they declare one, so the watts of a printer with a bead port are written once.
    /// Electrical inference is reliable (direction + watts come straight from `MachinePower`); fluid
    /// ports must be declared explicitly because a "water" stat can't tell supply from draw. (v0.605)
    pub fn derive_ports(&self) -> Vec<Port> {
        let mut ports = self.ports.clone();
        if !ports.iter().any(|p| p.utility == Utility::Electricity) {
            ports.extend(self.power.as_ref().map(|power| match power {
                MachinePower::Solar { peak_watts, .. } => Port::elec_out(*peak_watts),
                MachinePower::Generator { watts, .. } => Port::elec_out(*watts),
                MachinePower::Consumer { watts, .. } => Port::elec_in(*watts),
                MachinePower::Battery { max_discharge_w, .. } => Port::elec_bidir(*max_discharge_w),
            }));
        }
        ports
    }

    /// Whether beads, pellets or powder pour in (`PortDir::In`) or out (`Out`) of it by pipe.
    pub fn beads(&self, dir: PortDir) -> bool {
        self.ports.iter().any(|p| p.utility == Utility::Beads && p.dir == dir)
    }

    /// One of ship life support's air machines (2026-09-27): an air handler or
    /// a CO2 scrubber, the machines the Settings' Ship life support mode puts on
    /// the station's own plant (Station-supplied) or on the home's grid
    /// (Realistic). systems::life_support draws them the same way.
    pub fn is_ship_life_support(&self) -> bool {
        self.dehumidifies_m3_h > 0.0 || self.scrubs_co2_kg_day > 0.0
    }

    /// One of the machines that hold an air's water or carbon dioxide (2026-10-22, the Air
    /// loop's live line): an air handler, a CO2 scrubber, a fan or a humidifier.
    pub fn holds_air(&self) -> bool {
        self.is_ship_life_support() || self.ventilation_m3_h > 0.0 || self.humidifies_l_h > 0.0
    }

    /// The watts this machine takes from the home's grid AVERAGED over a day,
    /// BY ITS DATA (2026-09-27; the meters charged every consumer its full draw
    /// for 24 hours, so an air handler read 7.8 kWh a day whatever it did):
    /// none for storage, none for a ship life support machine the station's
    /// plant powers (`basis`), a controller-driven machine's `average_watts`, a
    /// work station's idle draw (its working draw is `working_extra_watts`,
    /// charged by the hour it works), a grow light (`grow_light`) for its
    /// timer's `GROW_LIGHT_DUTY_HOURS`, and anything else its full electrical
    /// load. Since 2026-10-22 this is the ESTIMATE: a placed machine the
    /// simulation records is charged what it really drew over its last game
    /// day once it has run one (`MachineHome::day_draw`).
    pub fn average_load_watts(&self, basis: MeterBasis, grow_light: bool) -> f32 {
        if matches!(self.power, Some(MachinePower::Battery { .. })) {
            return 0.0;
        }
        if self.is_ship_life_support() && !basis.life_support_on_grid {
            return 0.0;
        }
        let full = self.electrical_load_watts();
        match &self.power {
            Some(MachinePower::Consumer { average_watts: Some(a), .. }) => a.max(0.0),
            Some(MachinePower::Consumer { idle_watts: Some(i), .. }) => i.max(0.0),
            _ if grow_light => full * GROW_LIGHT_DUTY_HOURS / 24.0,
            _ => full,
        }
    }

    /// Whether the simulation's day record decides this machine's daily figure
    /// (2026-10-22, `machines::day_energy`): a machine on the grid with a power
    /// role of its own, whose draw the system that runs it sets as it goes (an
    /// air machine's controller, a heater's thermostat, a grow light's timer, a
    /// steady load's own watts). Not a work station: its working draw is
    /// charged by the hour it works (`working_extra_watts`), on top of the day,
    /// so its day stays its idle draw.
    pub fn day_is_recorded(&self) -> bool {
        matches!(self.power, Some(MachinePower::Consumer { idle_watts: None, .. }))
    }

    /// What a work station draws over its idle draw while a craft runs at it
    /// (2026-09-27): its `watts` less its `idle_watts`; 0 for anything that is
    /// not a work station.
    pub fn working_extra_watts(&self) -> f32 {
        match &self.power {
            Some(MachinePower::Consumer { watts, idle_watts: Some(i), .. }) => (watts - i).max(0.0),
            _ => 0.0,
        }
    }

    /// The watts this machine MAKES for the home on its own, averaged over a
    /// day, for the static power meters (2026-09-27; they counted every
    /// generator at its `watts` for 24 hours, a backstop genset included, and
    /// every panel at its peak x the sun-hours with no losses): a panel's
    /// `average_watts` at the home's site (or, lacking one, `peak_watts` x
    /// `sun_hours` / 24), a fuel-free generator's `watts` (its day's average),
    /// and nothing for a backstop genset, which only makes power while fuel is
    /// burned for it (`backstop_watts`).
    pub fn average_supply_watts(&self, sun_hours: f32) -> f32 {
        match &self.power {
            Some(MachinePower::Solar { average_watts: Some(a), .. }) => a.max(0.0),
            Some(MachinePower::Solar { peak_watts, .. }) => peak_watts.max(0.0) * sun_hours.clamp(0.0, 24.0) / 24.0,
            Some(MachinePower::Generator { watts, fuel_lph, .. }) if *fuel_lph <= 0.0 => watts.max(0.0),
            _ => 0.0,
        }
    }

    /// A backstop genset's output while it runs, and the litres of fuel an hour
    /// it burns doing so (2026-09-27): what it CAN add to the home, which the
    /// meters show apart from what the home makes. (0, 0) for anything else.
    pub fn backstop_watts(&self) -> (f32, f32) {
        match &self.power {
            Some(MachinePower::Generator { watts, fuel_lph, .. }) if *fuel_lph > 0.0 => (watts.max(0.0), *fuel_lph),
            _ => (0.0, 0.0),
        }
    }

    /// The fuels this machine is built to burn (BUG-154): a generator's named
    /// `fuels`, or a stove's (`burns_fuel`, 2026-10-20), item ids from
    /// `data/items.csv`. Empty for anything that names none, which then burns
    /// nothing.
    pub fn fuels(&self) -> &[String] {
        match (&self.power, &self.burns_fuel) {
            (Some(MachinePower::Generator { fuels, .. }), _) => fuels.as_slice(),
            (_, Some(b)) => b.fuels.as_slice(),
            _ => &[],
        }
    }

    /// Total electrical load (watts) this machine DRAWS -- IN ports plus bidirectional terminals (a
    /// battery being charged/discharged). This is the load a feeder cable must carry, the way NEC sizes
    /// a conductor for the load it serves. (v0.605)
    pub fn electrical_load_watts(&self) -> f32 {
        self.derive_ports()
            .iter()
            .filter(|p| p.utility == Utility::Electricity && matches!(p.dir, PortDir::In | PortDir::Bidirectional))
            .map(|p| p.watts)
            .sum()
    }

    /// Total electrical supply (watts) this machine SOURCES -- the sum of its OUT electrical ports. Used
    /// when a power run feeds something with no declared load (size the cable for the source). (v0.605)
    pub fn electrical_supply_watts(&self) -> f32 {
        self.derive_ports()
            .iter()
            .filter(|p| p.utility == Utility::Electricity && p.dir == PortDir::Out)
            .map(|p| p.watts)
            .sum()
    }

    /// Whether this machine draws electricity (has an electrical IN / bidirectional port). The water sim
    /// uses this to GATE a powered producer/mover (a pump only moves water while it has power). (v0.608)
    pub fn draws_power(&self) -> bool {
        self.derive_ports()
            .iter()
            .any(|p| p.utility == Utility::Electricity && matches!(p.dir, PortDir::In | PortDir::Bidirectional))
    }

    /// True if this machine participates in the water network: it has a water/hot-water port, or it
    /// stores water. (v0.608)
    pub fn is_water_machine(&self) -> bool {
        let is_w = |u: Utility| matches!(u, Utility::Water | Utility::HotWater);
        self.derive_ports().iter().any(|p| is_w(p.utility))
            || self.storage.iter().any(|s| is_w(s.utility))
    }

    /// Litres/min of water this machine PRODUCES (its water/hot-water OUT ports). (v0.608)
    pub fn water_production_lpm(&self) -> f32 {
        self.derive_ports()
            .iter()
            .filter(|p| matches!(p.utility, Utility::Water | Utility::HotWater) && p.dir == PortDir::Out)
            .map(|p| p.flow_lpm)
            .sum()
    }

    /// Litres/min of water this machine DRAWS (its water/hot-water IN ports). (v0.608)
    pub fn water_demand_lpm(&self) -> f32 {
        self.derive_ports()
            .iter()
            .filter(|p| matches!(p.utility, Utility::Water | Utility::HotWater) && p.dir == PortDir::In)
            .map(|p| p.flow_lpm)
            .sum()
    }

    /// Litres of water this machine STORES (a cistern). (v0.608)
    pub fn water_capacity_l(&self) -> f32 {
        self.storage
            .iter()
            .filter(|s| matches!(s.utility, Utility::Water | Utility::HotWater))
            .map(|s| s.capacity)
            .sum()
    }

    /// Megabits/sec of data this machine DEMANDS -- the sum of its Data IN ports. Drives the data-link
    /// sizing check (the chosen medium must carry this over the run). (v0.621)
    pub fn data_demand_mbps(&self) -> f32 {
        self.derive_ports()
            .iter()
            .filter(|p| p.utility == Utility::Data && p.dir == PortDir::In)
            .map(|p| p.mbps)
            .sum()
    }

    /// Megabits/sec of data this machine SUPPLIES -- the sum of its Data OUT ports (an uplink). (v0.630)
    pub fn data_supply_mbps(&self) -> f32 {
        self.derive_ports()
            .iter()
            .filter(|p| p.utility == Utility::Data && p.dir == PortDir::Out)
            .map(|p| p.mbps)
            .sum()
    }
}

/// The default ship zone a machine belongs to when its data predates multi-zone ships (v0.754,
/// ship-superstructure increment A): the player's home. Every existing home.ron parses unchanged.
pub fn default_machine_zone() -> String {
    "home".to_string()
}

/// Serde's "leave it out" test for a flag that defaults to false (`MachineDef::household_use`), so
/// an editor save writes it only on the machines that set it.
fn is_false(v: &bool) -> bool {
    !*v
}

/// Serde's "leave it out" test for a number that defaults to 0 (`MachineDef::model_yaw`).
fn is_zero_f32(v: &f32) -> bool {
    *v == 0.0
}

/// One placed machine.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MachineInstance {
    pub id: String,
    pub machine: String,
    /// A room id. For a HomeStructure (fixed-box) home this is ADVISORY/derived (position no longer
    /// depends on it); for a legacy AABB-room ship layout it binds the instance to a room.
    pub room: String,
    /// Position (v0.538, meaning depends on the home model -- see `MachineHome::placements`):
    /// - ShipStructure zone home: x/z are ZONE-LOCAL metres from the named `zone`'s min corner
    ///   (since increment 1a; they were absolute world metres from v0.754), kept inside that
    ///   zone's footprint on resolve (`zone_world_pos`); y is up from the ZONE's floor (its
    ///   origin y), so a machine on a raised deck sits on that deck.
    /// - legacy AABB-room ship layout: (x, y, z) RELATIVE to the room center, y up from the floor.
    pub offset: (f32, f32, f32),
    /// Yaw rotation in DEGREES about the vertical (Y) axis (v0.633). 0 = unrotated. Lets a box-shaped
    /// machine (a teleporter, a server) face a chosen direction. serde-default so every existing
    /// home.ron + array-expanded cell is unchanged.
    #[serde(default)]
    pub rotation: f32,
    /// The SHIP ZONE this machine lives in (v0.754, ship-superstructure increment A): a
    /// `ShipStructure` zone id. Placement clamps the machine into THIS zone's footprint at that
    /// zone's origin. serde-defaults to "home" so every pre-zone home.ron is unchanged.
    #[serde(default = "default_machine_zone")]
    pub zone: String,
    /// What THIS screen shows, when the def is a display (in-world screens,
    /// rung 2): a source string (see `ScreenDef::source`) that overrides the
    /// def's `screen.source`. The catalog says "a 1280 x 720 wall screen"; the
    /// instance says "this one shows the tasks board". `None` = the def's
    /// default page; ignored on a machine with no screen.
    #[serde(default)]
    pub screen_source: Option<String>,
    /// How big THIS screen's picture is, (width, height) in metres, when it was resized in the
    /// build editor or chosen from a size preset in its cog panel (in-world screens, any size,
    /// 2026-11-06). The body follows the picture (`body_size_for_display`) and the surface's
    /// pixels follow its shape (`screen_px_for_shape`). `None` = the def's size; ignored on a
    /// machine with no screen. Written only when set, so a home file of unresized screens is
    /// unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screen_size_m: Option<(f32, f32)>,
}

/// A grid of identical machines, expanded into instances at load time. Lets a dense
/// array (e.g. an indoor garden packed with aeroponic towers) be ONE data line instead
/// of hundreds of hand-typed instances. Infinite-of-X: the array IS the data.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MachineArray {
    /// Catalog type to repeat.
    pub machine: String,
    /// Room id to place the grid in (advisory in a HomeStructure box home; see MachineInstance.room).
    pub room: String,
    /// First (row 0, col 0) cell position -- same dual meaning as `MachineInstance.offset`:
    /// ZONE-LOCAL x/z in a ship zone (since increment 1a), room-center-relative in a legacy ship
    /// layout. `spacing` is a local step in both. (v0.538)
    pub origin: (f32, f32, f32),
    /// Number of rows (stepped along +z) and columns (stepped along +x).
    pub rows: u32,
    pub cols: u32,
    /// (x_step, z_step) meters between adjacent cells.
    pub spacing: (f32, f32),
    /// Every cell's turn about up, degrees, as an instance's `rotation` (2026-12-19): a grid of
    /// beds 2 m long along x is the same grid along z at 90 (the homestead's greenhouses, turned a
    /// quarter onto the 34 x 55 m plot). 0, the default, is left out of a written file.
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub rotation: f32,
    /// Id prefix for the generated instances (e.g. "tower" -> "tower_0", "tower_1", ...).
    pub id_prefix: String,
    /// The SHIP ZONE the whole grid lives in (v0.754); every expanded cell inherits it. Defaults
    /// to "home" so every pre-zone home.ron is unchanged.
    #[serde(default = "default_machine_zone")]
    pub zone: String,
}

/// A pipe / cable / tube between two machines.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MachineConnection {
    pub from: String,
    pub to: String,
    /// "power" | "water" | "nutrient" | "fuel": what the line carries, which picks its conduit
    /// (ship::conduits) and its marker bands (ship::pipe_marking).
    pub kind: String,
    /// The chosen conduit/cable type id (v0.605, e.g. "cu_awg12"), or None to auto-pick the lightest
    /// copper that carries the load. `#[serde(default)]` so every existing connection parses unchanged.
    #[serde(default)]
    pub spec: Option<String>,
    /// It runs under the floor from one's foot to the other's, not over the room under the ceiling: what
    /// joins two things standing in the open, where there is no ceiling (2026-12-24, the ship's cameras).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub under_floor: bool,
}

/// One self-sufficiency loop (energy / water / food / nutrients): whether it closes and
/// the honest story. Rendered as the Home-page closure summary.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HomeLoop {
    pub name: String,
    pub demand: String,
    pub supply: String,
    /// Does supply + storage meet demand averaged over the worst stretch?
    pub closes: bool,
    /// Is this the binding (weakest) loop, the one that limits overall self-sufficiency?
    #[serde(default)]
    pub weakest: bool,
    pub note: String,
    /// Marks the FOOD loop and states its demand in kcal a day (2026-09-26). Its
    /// supply is then the home's computed food (`MachineHome::grown_kcal_per_day`), and
    /// whether it closes is computed against this, not read from `closes`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub food_demand_kcal: Option<f32>,
    /// Which of the home's daily energy figures the Home page shows live under this loop
    /// (2026-10-22, `MachineHome::loop_meter_line`), read the way the Construction page's
    /// meter reads them: each machine at what it drew over its last game day once it has run
    /// one, else its data's estimate. The loop's own words describe the shipped home as
    /// measured; this line is the home as it runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meter: Option<LoopMeter>,
}

/// The live daily-energy figure a Home page loop shows (`HomeLoop::meter`, 2026-10-22).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoopMeter {
    /// The power meter: what the home uses a day and what it makes.
    Power,
    /// What the machines that hold the home's air draw a day: the air handlers, the CO2
    /// scrubbers, the fans and the humidifiers (`MachineDef::holds_air`).
    Air,
    /// What the machines that move, clean and heat its water draw a day: every water machine
    /// that is not one of the air machines (whose condensate line makes them water machines too).
    Water,
}

impl HomeLoop {
    /// Does this loop close? The food loop (`food_demand_kcal`) closes when the home's
    /// computed food meets its demand; every other loop by its authored `closes`.
    pub fn closes_given(&self, grown_kcal_per_day: f32) -> bool {
        self.food_demand_kcal.map_or(self.closes, |d| grown_kcal_per_day >= d)
    }
}

/// A conduit junction NODE (v0.581): a draggable point where conduit edges meet / branch. Position is
/// absolute world metres (box home: box min corner at world origin), matching MachineInstance.offset.
/// The node graph is the operator's "edit nodes, software auto-routes the pipe" model.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConduitNode {
    pub id: String,
    pub pos: (f32, f32, f32),
    /// Tier in the eventual hierarchy: 0 = main, 1 = sub, 2 = subsub. Stage 1 routes all as 0.
    #[serde(default)]
    pub tier: u8,
    /// Utility-kind hint for colour when an edge doesn't override ("water"|"power"|"gas"|...).
    #[serde(default)]
    pub kind: String,
    /// SERVICE ENTRANCE / GRID TIE (v0.632, grid-hierarchy.md): this node is where the home/zone meets
    /// the EXTERNAL grid (the mothership/fleet main line). Rendered distinctly; the foundation for tying
    /// a home's island into the higher grid tiers. Default false (a plain interior junction).
    #[serde(default)]
    pub grid_tie: bool,
}

/// One endpoint of a conduit edge: a placed MACHINE id or a conduit NODE id. (v0.581)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ConduitEnd {
    Machine(String),
    Node(String),
}

/// A routed conduit EDGE between two endpoints (v0.581) -- a graph edge that can pass through junction
/// nodes, routed by the SAME `conduits::route_conduit` a machine-to-machine connection uses today.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConduitEdge {
    pub from: ConduitEnd,
    pub to: ConduitEnd,
    pub kind: String,
}

/// The whole home machine layout.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MachineHome {
    /// The SHIP's machine file this household shares (increment 1a of
    /// docs/design/ship-homes-and-logistics.md), named relative to this file's folder
    /// (`Some("ship.ron")`). `load` merges that file's rows in, and `save` writes them back
    /// there instead of into this file: a row belongs to the ship file when its `zone` is neither
    /// "home" nor "home-pod" (`is_ship_zone`), and a connection when either end is such a row. Every shipped household file names
    /// it (home_solo.ron too since 2026-11-21), so every household's world draws the ship's
    /// machines; the merged rows are the SHIP'S (`owner`), and a household's figures count only
    /// its own. None (the default) = a self-contained file, every row its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ship_machines: Option<String>,
    /// Every machine and furniture type this layout can place, keyed by id: the one catalog
    /// (`data/machines/catalog.ron`, `catalog::MachineCatalog`), then the linked ship file's
    /// `overrides`, then this file's own (this file wins). Built at load and never written: a
    /// machine file holds no catalog since minimum-home rung 1 (2026-12-12), only the types it
    /// gives its own figures (`overrides`).
    #[serde(skip)]
    pub catalog: BTreeMap<String, MachineDef>,
    /// The few catalog types this file gives its OWN figures, keyed by the catalog's id: the
    /// one-person household's water and power, sized for one person where the catalog's are a
    /// family's. Each must name a type the catalog defines (a test holds it), so a home can tune
    /// a type but never invent one. BTreeMap so a save writes them in a stable order (v0.522's
    /// reason for the catalog). Written only when there is one.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub overrides: BTreeMap<String, MachineDef>,
    pub instances: Vec<MachineInstance>,
    /// Dense grids expanded into instances at load time. Optional so an older RON parses.
    #[serde(default)]
    pub arrays: Vec<MachineArray>,
    /// Walls of page screens expanded into one placed screen per page at load (in-world screens
    /// rung 3, the control room, `screen_walls`). Written only when there is one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub screen_walls: Vec<ScreenWall>,
    pub connections: Vec<MachineConnection>,
    /// The coupled self-sufficiency loops (energy/water/food/nutrients). Optional so an
    /// older RON without it still parses.
    #[serde(default)]
    pub loops: Vec<HomeLoop>,
    /// Conduit junction NODES (v0.581) -- the node graph the user edits; pipes auto-route through them.
    #[serde(default)]
    pub conduit_nodes: Vec<ConduitNode>,
    /// Conduit EDGES (v0.581) -- node/machine-to-node/machine links, each routed as a real pipe.
    #[serde(default)]
    pub conduit_edges: Vec<ConduitEdge>,
    /// COMPUTED, never saved (2026-09-26): each grow machine type's food a day, from
    /// the crops it grows (`systems::grow_machines`). Filled by `systems::grow_machines::load_home`
    /// (empty after a bare `load`); read through `stats_for`, which makes it the food line of
    /// every card that shows the machine.
    #[serde(skip)]
    pub grown: BTreeMap<String, GrownFood>,
    /// COMPUTED, never saved: what `load` merged in from the `ship_machines` file, and whether
    /// those rows may be edited right now (see `ShipPart`).
    #[serde(skip)]
    pub ship_part: ShipPart,
    /// What the character gave for each machine they placed outside Creative and Dev, by
    /// instance id: the item the build editor took (one `<type>_0`, engine::editor
    /// `pay_for_machine`, first-hour audit 2026-10-04). Removing such a machine, by any path,
    /// gives that item back (`take_unplaced_payments`, engine/own_home.rs), and an undo or redo
    /// that brings one back takes it again. Travels with the layout: into every undo snapshot,
    /// and into the character's save (`HouseholdMachines`). NEVER written to a shared data file
    /// (`save` and `save_ship_part` leave it out): a data file is the default home, which nobody
    /// paid for. Empty for a home nobody built on outside the free modes.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub paid: BTreeMap<String, String>,
}

/// The household's machines, as a character's save keeps them (2026-10-04, engine/own_home.rs):
/// every row of the layout's household part (the part `MachineHome::save` writes to the home's
/// own file, without the ship's rows), and what was paid for each. Not the catalog and not the
/// loops: a machine's definition and the home's loop notes stay the data files', so a later
/// change to a machine's figures reaches a character's own home too.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HouseholdMachines {
    #[serde(default)]
    pub instances: Vec<MachineInstance>,
    #[serde(default)]
    pub arrays: Vec<MachineArray>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub screen_walls: Vec<ScreenWall>,
    #[serde(default)]
    pub connections: Vec<MachineConnection>,
    #[serde(default)]
    pub conduit_nodes: Vec<ConduitNode>,
    #[serde(default)]
    pub conduit_edges: Vec<ConduitEdge>,
    /// See `MachineHome::paid`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub paid: BTreeMap<String, String>,
}

/// The ship's share of a merged machine layout (increment 1a of
/// docs/design/ship-homes-and-logistics.md). Rows and connections are told apart by zone (a
/// row whose `zone` is neither "home" nor "home-pod" is the ship's: `is_ship_zone`), but loops and conduit nodes carry no zone, so
/// `load` records which ones came from the ship file and the save sends exactly those back.
#[derive(Debug, Clone, Default)]
pub struct ShipPart {
    /// True outside the Dev play mode. Only a Dev save writes the ship's machine file, so an edit
    /// to a ship row made in any other mode would be dropped on the next load without a word.
    /// While this is set, the ship's rows and every connection or conduit edge touching them are
    /// read-only (`is_locked`): the edit methods refuse them and the editor will not select them.
    /// The construction editor sets it from the play mode every frame it draws
    /// (`gui::pages::construction::sync_ship_machine_lock`), and every path that edits machines
    /// runs with the editor open. False (editable) until then.
    pub locked: bool,
    /// Names of the loops that came from the ship file.
    pub loops: std::collections::BTreeSet<String>,
    /// Ids of the conduit nodes that came from the ship file.
    pub conduit_nodes: std::collections::BTreeSet<String>,
    /// The town centres past Main Street's that stand (`ring_plots::centre_copies`): each zone the ship file names, and the one in
    /// another centre its machines stand in again. The rows stay the file's own, so an edit to one is an edit to all of them.
    pub centres: Vec<(String, String)>,
}

/// Pass / warn / fail verdict for one buildability check. Ord follows declaration order
/// (Pass < Warn < Fail), so `worst = worst.max(other)` escalates to the most severe. (v0.605)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CheckStatus {
    Pass,
    Warn,
    Fail,
}

/// One line of the buildability report: a named check, its status, and a human-readable detail.
#[derive(Debug, Clone)]
pub struct BuildabilityCheck {
    pub name: String,
    pub status: CheckStatus,
    pub detail: String,
}

/// The buildability report over a home design: "could you actually build + run this on Earth?"
/// Pure + world-free (computed from the placed machines), so it runs in the editor AND an AI can
/// call it before committing a design. (v0.524, home-design Stage 3 -- docs/design/home-grid.md 17.7)
#[derive(Debug, Clone)]
pub struct BuildabilityReport {
    pub checks: Vec<BuildabilityCheck>,
}

/// What the power meters charge a day (2026-09-27): who powers ship life
/// support, and (2026-10-22) what each machine really drew. The default is the
/// game's default mode, Station-supplied, with nothing recorded.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MeterBasis<'a> {
    /// Settings > Gameplay > Ship life support is Realistic: the home's grid
    /// powers the air handlers and the CO2 scrubber, which the meters then
    /// charge for their day, and the home runs on what it makes and stores.
    /// False (Station-supplied): the ship's reactor powers them and feeds the
    /// home's grid past what the home makes (`UtilityMeter::reactor`,
    /// 2026-09-27); they are not charged to the home's grid line.
    pub life_support_on_grid: bool,
    /// The simulation's record of each placed machine's last game day
    /// (`machines::day_energy`, 2026-10-22). A machine with a whole day on it
    /// is charged that day; one without, its data's figure, the estimate
    /// (`MachineHome::day_draw`). None: every figure from the data.
    pub recorded: Option<&'a crate::machines::day_energy::DayEnergy>,
}

/// The sun-hours the pages and the time away read the power meter at. Only a panel with no site
/// `average_watts` uses it (the self-sufficiency model's representative 4.5).
pub const METER_SUN_HOURS: f32 = 4.5;

/// Where a placed machine's daily figure comes from (2026-10-22).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DaySource {
    /// The simulation's record of what it drew over its last game day
    /// (`machines::day_energy`).
    Measured,
    /// Its data's figure (`MachineDef::average_load_watts`), until it has run
    /// a whole game day: `hours` of that day are recorded so far.
    Estimated { hours: f32 },
    /// Its data's figure, which the record does not decide: a work station's
    /// idle draw (its working draw is charged by the hour it works), a machine
    /// whose electrical port carries its continuous draw with no power role of
    /// its own (a tower's pump), a battery's none.
    Data,
}

/// A placed machine's draw averaged over a day, W, and where the figure comes
/// from (`MachineHome::day_draw`, 2026-10-22).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DayDraw {
    /// What it needs over a day: what it drew, and what it asked for while shed.
    pub watts: f32,
    /// Of that, what it asked for while its island had shed it (only ever
    /// measured).
    pub shed_watts: f32,
    pub source: DaySource,
}

/// One placed machine's line in a power meter's account (2026-10-22): the
/// figure it is charged and where that comes from, so a page can say which
/// figures are measured and which are estimated.
#[derive(Debug, Clone, PartialEq)]
pub struct MeterSource {
    pub id: String,
    pub machine: String,
    pub draw: DayDraw,
}

/// A placed machine whose catalog id names it a grow light (`grow_light`, or a
/// `grow_light_` wattage variant): the lights `grow_light_report` meters.
fn is_grow_light(machine: &str) -> bool {
    machine == "grow_light" || machine.starts_with("grow_light_")
}

/// A non-punitive USAGE METER for one utility (v0.630, grid S2 -- docs/design/grid-hierarchy.md): the
/// home's daily generation vs demand and how self-sufficient it is. The teaching framing: understand
/// what you actually use + how much of it you make yourself, never a penalty for consuming.
/// `generation`/`demand` are in `unit` (kWh/day for power, L/day for water, Mbps for data).
#[derive(Debug, Clone)]
pub struct UtilityMeter {
    pub utility: String,
    pub generation: f32,
    pub demand: f32,
    /// 0.0..1.0; 1.0 = the home makes at least as much as it uses (self-sufficient).
    pub self_sufficiency: f32,
    pub unit: String,
    pub summary: String,
    /// Power only (2026-09-27): what the home's backstop gensets can add while
    /// they run, in watts, and the litres of fuel an hour they burn doing it.
    /// Never part of `generation`, which is what the home makes on its own.
    pub backstop_watts: f32,
    pub backstop_fuel_lph: f32,
    /// Power only (2026-09-27, `systems::ship_power`): in the Station-supplied
    /// mode, what the ship's reactor supplies a day on the day's average, kWh:
    /// the home grid's use past what the home makes, plus ship life support,
    /// and what the home makes past its use, which goes back to the ship. Both
    /// 0 in the Realistic mode, where the home runs on its own.
    pub reactor: f32,
    pub returned: f32,
    /// Power only (2026-10-22): every placed machine that draws power, with the
    /// figure the meter charges it and where that comes from (measured over its
    /// last game day, or its data's estimate). The ship life support machines
    /// the station powers are listed too, at what the reactor gives them.
    pub sources: Vec<MeterSource>,
}

impl UtilityMeter {
    /// How many of the figures the record decides are measured, and how many
    /// are still the data's estimate (2026-10-22). Figures only ever from the
    /// data (`DaySource::Data`) are in neither.
    pub fn measured_and_estimated(&self) -> (usize, usize) {
        self.sources.iter().fold((0, 0), |(m, e), s| match s.draw.source {
            DaySource::Measured => (m + 1, e),
            DaySource::Estimated { .. } => (m, e + 1),
            DaySource::Data => (m, e),
        })
    }

    /// The machines whose figure is measured, and those whose figure is still the data's
    /// estimate, each grouped by type for a page (2026-10-22): (label, how many, kWh a day
    /// together), sorted by label. `catalog` gives each type its label.
    pub fn source_groups(&self, catalog: &BTreeMap<String, MachineDef>) -> [Vec<(String, usize, f32)>; 2] {
        let measured = self.sources.iter().filter(|s| s.draw.source == DaySource::Measured);
        let estimated = self.sources.iter().filter(|s| matches!(s.draw.source, DaySource::Estimated { .. }));
        [group_sources(measured, catalog), group_sources(estimated, catalog)]
    }
}

/// `sources` grouped by their machines' labels (`catalog`): (label, how many, kWh a day
/// together), sorted by label (2026-10-22).
fn group_sources<'a>(sources: impl Iterator<Item = &'a MeterSource>, catalog: &BTreeMap<String, MachineDef>) -> Vec<(String, usize, f32)> {
    let mut by_label: BTreeMap<String, (usize, f32)> = BTreeMap::new();
    for s in sources {
        let label = catalog.get(&s.machine).map(|d| d.label.clone()).filter(|l| !l.is_empty()).unwrap_or_else(|| s.machine.clone());
        let g = by_label.entry(label).or_default();
        g.0 += 1;
        g.1 += s.draw.watts * 24.0 / 1000.0;
    }
    by_label.into_iter().map(|(label, (n, kwh))| (label, n, kwh)).collect()
}

/// A machine card's line for its daily energy (2026-10-22), from its `MachineHome::day_draw`.
pub fn day_draw_line(d: &DayDraw) -> String {
    let kwh = format!("{:.2}", d.watts * 24.0 / 1000.0);
    match d.source {
        DaySource::Measured if d.shed_watts > 0.0 => {
            words::tf("construction.meters.day_measured_shed", &[("kwh", &kwh), ("shed", &format!("{:.2}", d.shed_watts * 24.0 / 1000.0))])
        }
        DaySource::Measured => words::tf("construction.meters.day_measured", &[("kwh", &kwh)]),
        DaySource::Estimated { hours } => {
            words::tf("construction.meters.day_estimated", &[("kwh", &kwh), ("hours", &format!("{:.0}", hours.floor()))])
        }
        DaySource::Data => words::tf("construction.meters.day_data", &[("kwh", &kwh)]),
    }
}

/// One line of a page's account of a group of machines (2026-10-22): "Air handler x7, 36.9
/// kWh/day", the count only when there are several.
pub fn source_group_line(groups: &[(String, usize, f32)]) -> String {
    groups
        .iter()
        .map(|(label, n, kwh)| {
            let kwh = format!("{kwh:.1}");
            if *n > 1 {
                words::tf("construction.meters.group_many", &[("label", label), ("n", n), ("kwh", &kwh)])
            } else {
                words::tf("construction.meters.group_one", &[("label", label), ("kwh", &kwh)])
            }
        })
        .collect::<Vec<_>>()
        .join(words::t("common.long_list_separator"))
}

/// The sentence a power figure adds about where its machines' figures come
/// from (2026-10-22), for `n_measured` measured and `n_estimated` estimated.
pub fn day_sources_sentence(n_measured: usize, n_estimated: usize) -> String {
    let machines = |n: usize| words::tn("construction.meters.machines_draw", n as i64, &[]);
    match (n_measured, n_estimated) {
        (0, 0) => String::new(),
        (m, 0) => words::tf("construction.meters.sources_measured", &[("machines", &machines(m))]),
        (0, e) => words::tf("construction.meters.sources_estimated", &[("machines", &machines(e))]),
        (m, e) => words::tf("construction.meters.sources_both", &[("measured", &machines(m)), ("estimated", &machines(e))]),
    }
}

/// Build one meter from a utility's daily generation + demand, with a plain-language, NON-PUNITIVE
/// summary (self-sufficient / surplus to share / amount imported -- never "over budget"). (v0.630)
fn make_utility_meter(utility: &str, generation: f32, demand: f32, unit: &str) -> UtilityMeter {
    let ss = if demand <= 0.0 { 1.0 } else { (generation / demand).min(1.0) };
    let (made, used) = (format!("{generation:.1}"), format!("{demand:.1}"));
    let unit_words = match unit {
        "kWh/day" => words::t("construction.meters.unit_kwh_day"),
        "L/day" => words::t("construction.meters.unit_l_day"),
        other => other, // Mbps, the same in every language
    };
    let summary = if demand <= 0.0 {
        words::tf("construction.meters.not_used", &[("made", &made), ("unit", &unit_words)])
    } else if generation >= demand {
        let spare = format!("{:.1}", generation - demand);
        words::tf("construction.meters.self_sufficient", &[("made", &made), ("used", &used), ("unit", &unit_words), ("spare", &spare)])
    } else {
        let (percent, short) = (format!("{:.0}", ss * 100.0), format!("{:.1}", demand - generation));
        words::tf(
            "construction.meters.part_sufficient",
            &[("made", &made), ("used", &used), ("unit", &unit_words), ("percent", &percent), ("short", &short)],
        )
    };
    UtilityMeter {
        utility: utility.to_string(),
        generation,
        demand,
        self_sufficiency: ss,
        unit: unit.to_string(),
        summary,
        backstop_watts: 0.0,
        backstop_fuel_lph: 0.0,
        reactor: 0.0,
        returned: 0.0,
        sources: Vec::new(),
    }
}

/// One run of the Conduits and Data links checks with what is wrong with it: "solar_1->battery_1: ...".
fn run_line(c: &MachineConnection, why: String) -> String {
    words::tf("construction.checks.run", &[("from", &c.from), ("to", &c.to), ("why", &why)])
}

/// The sentence the power meter adds for a home's backstop gensets (2026-09-27):
/// what they can add while they run, apart from what the home makes, and what
/// running them to cover the day's shortfall would take, in hours and fuel.
/// `short_kwh` is the day's demand less what the home makes (0 or less = none).
fn backstop_summary(backstop_w: f32, fuel_lph: f32, short_kwh: f32) -> String {
    let kw = backstop_w / 1000.0;
    let mut s = words::tf("construction.meters.backstop", &[("kw", &format!("{kw:.1}")), ("fuel", &format!("{fuel_lph:.1}"))]);
    if short_kwh > 0.0 && kw > 0.0 {
        let hours = short_kwh / kw;
        let short = format!("{short_kwh:.1}");
        if hours <= 24.0 {
            s.push_str(&words::tf(
                "construction.meters.backstop_covers",
                &[("hours", &format!("{hours:.1}")), ("fuel", &format!("{:.1}", hours * fuel_lph)), ("short", &short)],
            ));
        } else {
            s.push_str(&words::tf(
                "construction.meters.backstop_not_enough",
                &[("fuel", &format!("{:.1}", 24.0 * fuel_lph)), ("made", &format!("{:.1}", kw * 24.0)), ("short", &short)],
            ));
        }
    }
    s
}

/// Hours/day a grow light runs -- the duty-cycle assumption behind the grow-light power meter.
/// The garden's timer (data/garden/lighting.ron `lamp_photoperiod_h`, 18 h of light a day with
/// the sun's 12) runs a light from sunset to midnight, 6 h, and FarmingSystem draws its power only
/// then; the meter charges the same: kWh/day = fixture watts x 6 h / 1000. (It was 14 h, v0.664,
/// until the timer existed; a test in farming::lighting keeps the two equal.)
pub const GROW_LIGHT_DUTY_HOURS: f32 = 6.0;

/// Verdict of the grow-light power meter (v0.664): where the placed LED grow lights sit against
/// the home's real energy budget. docs/design/self-sufficiency.md calls this meter "the single
/// most honest teaching artifact" -- the sun-lit garden is nearly free to run, but every LED
/// added draws real watt-hours, and lighting staple crops blows the whole home budget by 2.5x-12x.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrowLightVerdict {
    /// Green: the lights fit inside the home's FREE headroom (generation minus everything else),
    /// so the home still balances every day.
    WithinHeadroom,
    /// Amber: the lights exceed the free headroom -- the home now runs a daily energy deficit and
    /// eats its battery reserves to keep them on.
    EatingReserves,
    /// Red: the lights ALONE draw more than the whole home generates in a day. No battery rides
    /// this out; it is why real self-sufficient homes grow under the sun.
    ExceedsGeneration,
}

/// The grow-light power meter (v0.664, the one-person design's gap #5): total LED grow-light
/// draw vs the home's free energy headroom, with a green/amber/red verdict. Only produced when
/// at least one grow light is placed (see `MachineHome::grow_light_report`).
#[derive(Debug, Clone)]
pub struct GrowLightReport {
    /// How many grow-light fixtures are placed.
    pub count: usize,
    /// Their combined fixture wattage (W).
    pub watts: f32,
    /// Their combined daily draw: watts x `GROW_LIGHT_DUTY_HOURS` (kWh/day).
    pub draw_kwh_day: f32,
    /// The home's FREE headroom before the lights: daily generation minus every NON-grow-light
    /// demand (kWh/day). Negative when the home already runs a deficit without any lights.
    pub headroom_kwh_day: f32,
    /// What the home makes on its own a day (kWh/day), as `utility_meters` counts it
    /// (`MachineDef::average_supply_watts` x 24 h; a backstop genset is not counted).
    pub generation_kwh_day: f32,
    pub verdict: GrowLightVerdict,
    /// Plain-language one-liner for the meter row (no jargon, non-blaming, states the numbers).
    pub summary: String,
}

/// The geometry of a room the machine placer needs: the floor-plane center (x, z), and the floor
/// and ceiling heights (metres). Plain f32 (no glam) so this module stays renderer-free + testable.
#[derive(Debug, Clone, Copy)]
pub struct RoomGeom {
    pub center_x: f32,
    pub center_z: f32,
    pub floor_y: f32,
    pub ceiling_y: f32,
}

/// One ship zone's footprint, as the machine placer sees it (v0.754, ship-superstructure
/// increment A): the zone id, its world origin (box min corner; y = deck height), its box size
/// (width, depth, height), and the point its machines are measured from. Built from
/// `ShipStructure::zone_rects`; plain tuples so this module stays renderer-free + testable.
#[derive(Debug, Clone, PartialEq)]
pub struct ZoneRect {
    pub id: String,
    pub origin: (f32, f32, f32),
    pub size: (f32, f32, f32),
    /// Where this zone's machine offsets are measured from, in metres from its min corner: a
    /// home's TRUNK (minimum-home rung 1, 2026-12-12, `HomeDesign::trunk`), the riser where the
    /// ship's lines enter, so a home's machines are laid out around the one point every line
    /// comes from; (0, 0, 0), the corner, for every other zone and for a home with no trunk.
    pub frame: (f32, f32, f32),
    /// The home stands turned half round (half_turn.rs), and its rows with it: an offset is measured the other
    /// way along both x and z, and a machine's own turn is half round from its row's.
    pub half_turn: bool,
}

impl ZoneRect {
    /// A row's turn, degrees, as its machine stands in this zone.
    pub fn yaw(&self, row: f32) -> f32 {
        if self.half_turn { crate::half_turn::yaw(row) } else { row }
    }

    /// An offset or a step written in this zone's rows as it is in ship metres, and back again: a half turn undoes
    /// itself.
    pub fn laid(&self, (x, y, z): (f32, f32, f32)) -> (f32, f32, f32) {
        if self.half_turn { (0.0 - x, y, 0.0 - z) } else { (x, y, z) }
    }

    /// Where a row's offset is, ship metres, wherever that comes out (`zone_world_pos` keeps a machine inside).
    pub fn to_ship(&self, offset: (f32, f32, f32)) -> (f32, f32, f32) {
        let (o, f, l) = (self.origin, self.frame, self.laid(offset));
        (o.0 + f.0 + l.0, o.1 + f.1 + l.1, o.2 + f.2 + l.2)
    }

    /// The offset a row has for a machine at `at`, ship metres: `to_ship`'s way back.
    pub fn offset_of(&self, at: (f32, f32, f32)) -> (f32, f32, f32) {
        let (o, f) = (self.origin, self.frame);
        self.laid((at.0 - o.0 - f.0, at.1 - o.1 - f.1, at.2 - o.2 - f.2))
    }
}

/// The zone a machine clamps into: its named zone, else "home", else the first zone -- a
/// DETERMINISTIC fallback chain so a machine whose zone was deleted/renamed still lands somewhere
/// stable (the ship always keeps at least one zone; `ShipStructure::remove_zone` protects "home").
pub fn resolve_zone_rect<'a>(zones: &'a [ZoneRect], id: &str) -> Option<&'a ZoneRect> {
    zones
        .iter()
        .find(|z| z.id == id)
        .or_else(|| zones.iter().find(|z| z.id == "home"))
        .or_else(|| zones.first())
}

/// The zones of a ship to place many rows in: [`ZoneRects::resolve`] answers as [`resolve_zone_rect`] does without going past every
/// zone for each row (a ship with every column of homes open has 9,000).
pub struct ZoneRects<'a> {
    by_id: std::collections::HashMap<&'a str, &'a ZoneRect>,
    or_else: Option<&'a ZoneRect>,
}

impl<'a> ZoneRects<'a> {
    pub fn of(zones: &'a [ZoneRect]) -> Self {
        let mut by_id = std::collections::HashMap::with_capacity(zones.len());
        for z in zones {
            by_id.entry(z.id.as_str()).or_insert(z);
        }
        let or_else = by_id.get("home").copied().or(zones.first());
        Self { by_id, or_else }
    }

    pub fn resolve(&self, id: &str) -> Option<&'a ZoneRect> {
        self.by_id.get(id).copied().or(self.or_else)
    }
}

/// Where a machine stands in SHIP metres: its offset from the zone's `frame` (a home's trunk,
/// else the box's min corner; y up from the zone's deck) kept so its footprint stays inside the
/// zone's box, plus the zone's origin. `half` is how far the footprint reaches from its centre along the
/// zone's x and z (`plan_half_extents`); (0, 0) keeps only the centre inside. Zone-local since
/// increment 1a of docs/design/ship-homes-and-logistics.md, so a home's machines ride its plot
/// wherever the plot is (they used to be absolute positions clamped into the zone, which piled
/// every machine against the box edge once a home moved). The one formula `placements` and the
/// world load both use.
///
/// Until 2026-11-14 the centre was kept a flat 0.3 m inside the box whatever the piece's size, so
/// nothing thinner than 0.6 m could stand flush against the shell: the homestead's bathroom mirror
/// on the east shell (written at x 54.8, flush at 54.955) was drawn at 54.7, 0.255 m out in the air,
/// and the Commons' recreation screen, written flush on its west wall at 0.06, hung at 0.3.
pub fn zone_world_pos(zr: &ZoneRect, offset: (f32, f32, f32), half: (f32, f32)) -> (f32, f32, f32) {
    let (ox, oy, oz) = zr.origin;
    let (fx, fy, fz) = zr.frame;
    let (w, d, _h) = zr.size;
    let offset = zr.laid(offset);
    let x = (fx + offset.0).clamp(half.0, (w - half.0).max(half.0));
    let z = (fz + offset.2).clamp(half.1, (d - half.1).max(half.1));
    (ox + x, oy + fy + offset.1, oz + z)
}

/// How far a machine's footprint reaches from its centre along the zone's x and z: the box
/// `crowd_nav::Footprint::of_placed` makes of it (a box its size, a cylinder or a sphere its
/// radius, `size.0`, each way, a pyramid its base) turned by its yaw. What `zone_world_pos` keeps
/// inside the zone.
pub fn plan_half_extents(shape: &str, size: (f32, f32, f32), rotation_deg: f32) -> (f32, f32) {
    let (hx, hz) = match shape {
        "sphere" | "cylinder" => return (size.0, size.0),
        "pyramid" => (size.0 * 0.5, size.0 * 0.5),
        _ => (size.0 * 0.5, size.2 * 0.5),
    };
    let (s, c) = crate::det_math::sin_cos(rotation_deg.to_radians());
    (c.abs() * hx + s.abs() * hz, s.abs() * hx + c.abs() * hz)
}

/// A machine's drawn size: its def's, or, for a screen resized in the build editor
/// (`screen_size_m`), the body that fits its picture (`body_size_for_display`).
pub fn drawn_size(def: &MachineDef, inst: &MachineInstance) -> (f32, f32, f32) {
    match (&def.screen, inst.screen_size_m) {
        (Some(sd), Some(display)) => body_size_for_display(def.size, &sd.face, sd.bezel_m, display),
        _ => def.size,
    }
}

/// The colours the build editor's 3D port gizmos draw a connection kind in, LINEAR light
/// (`MachineHome::gizmo_colours`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GizmoColours {
    /// The port's node sphere: the pipes' band colour.
    pub fill: [f32; 4],
    /// The port's direction arrows and the drag-to-connect line: the band colour, or a light
    /// outline when the band colour is too dark to see against a dark room.
    pub outline: [f32; 4],
}

/// The highest a machine's label hangs over its foot, metres (`PlacedMachine::label_at`): 3 m over a standing
/// eye, of the 5 m that E reaches (`moves::INTERACT_REACH_M`).
pub const LABEL_AT_MOST_M: f32 = 4.7;

/// A placed machine resolved to its world draw position + appearance, ready for the renderer. The
/// construction editor rebuilds these live on an edit so a move/add/remove shows instantly. (v0.525)
#[derive(Debug, Clone)]
pub struct PlacedMachine {
    pub id: String,
    pub room: String,
    /// World draw position. A sphere is already lifted so it rests on the floor.
    pub pos: (f32, f32, f32),
    /// Y of the machine's top (its floating label: `label_at`).
    pub top_y: f32,
    /// Room floor + ceiling heights, for the connection-pipe anchor + run sizing.
    pub floor_y: f32,
    pub ceiling_y: f32,
    pub shape: String,
    pub size: (f32, f32, f32),
    pub color: (f32, f32, f32),
    pub label: String,
    pub stats: Vec<MachineStat>,
    /// Yaw degrees about Y (v0.633), carried from `MachineInstance.rotation` so the renderer can orient
    /// the mesh. Array-expanded cells inherit their array's nominal 0 (rotated as a group is a later step).
    pub rotation: f32,
    /// GLB model path from the def (v0.734) — the renderer draws this instead
    /// of the primitive when set (primitive stays the fallback on load error).
    pub model: Option<String>,
    /// The def's `model_yaw`: the turn the model gets inside its box before it is fitted
    /// (`GltfCpuMesh::fit_for_machine`).
    pub model_yaw: f32,
    /// The def's screen, carried through so the renderer can build the
    /// display quad and the input ray-test next to the body (rung 2).
    pub screen: Option<ScreenDef>,
    /// The def's camera `(yaw_deg, pitch_deg, fov_deg)`, carried through so
    /// a camera screen can resolve where this post looks from (rung 3; see
    /// `camera_pose`, which folds in `rotation`).
    pub camera: Option<(f32, f32, f32)>,
    /// The def's `camera_px`: the size the camera renders at (see
    /// `MachineDef::camera_px`). Meaningless without a `camera`.
    pub camera_px: (u32, u32),
    /// The def's mirror, carried through so the engine can build the glass quad next to the
    /// body and the renderer can reflect the room in it (`MachineDef::mirror`).
    pub mirror: Option<MirrorDef>,
}

impl BuildabilityReport {
    /// The worst status across all checks (Fail beats Warn beats Pass) -- a one-glance verdict.
    pub fn worst(&self) -> CheckStatus {
        if self.checks.iter().any(|c| c.status == CheckStatus::Fail) {
            CheckStatus::Fail
        } else if self.checks.iter().any(|c| c.status == CheckStatus::Warn) {
            CheckStatus::Warn
        } else {
            CheckStatus::Pass
        }
    }
}

/// The items.csv id a machine type is placed from: `<type>_0` ("smelter" -> "smelter_0"), the
/// convention the recipes' stations ("smelter_0") and the Structures blueprints (the "solar_panel"
/// piece costs one "solar_panel_0") already use. Whether such an item exists is items.csv's to
/// say; the build editor's Normal-mode placement takes one (engine::editor::pay_for_machine).
pub fn placement_item_id(machine_type: &str) -> String {
    format!("{machine_type}_0")
}

/// Resolve which household machine file to load and save: the live save's start and household
/// (`persistence::live_save::active_home`, ship homes increment 6), looked up in
/// data/homes/starts.ron
/// (`Starts::household`): the homestead on a cell of the ring holds one person, home_cell.ron
/// (2026-12-18; until then a homestead's family was home.ron, its solo home_solo.ron and a cabin
/// cabin.ron). A household the start lacks is its first, a start the file lacks the default's.
/// Before the starts it was one setting per install (Settings, "Home Design"); now each save
/// carries its own. Reads the starts file at each call (startup, world-load and save frequency
/// only, never per frame).
///
/// The caller says which start and household (`persistence::live_save::active_home_machines_path`
/// passes the live save's): the live save is the simulation crate's, above the ship, and the ship
/// may not reach up into it (the crate split's rung 0; this read the active home itself before).
#[cfg(feature = "native")]
pub fn home_ron_path(data_dir: &Path, start: &str, household: &str) -> std::path::PathBuf {
    let starts = crate::starts::Starts::load(data_dir);
    data_dir.join("machines").join(&starts.household(start, household).machines)
}

/// A grow machine type's computed food: kcal a day from its crops, and what it
/// grows. Held on `MachineHome::grown` (never saved) and shown as the food
/// line of every card that shows the machine (`MachineHome::stats_for`). Here beside
/// the home that holds it since the crate split's rung 0 (it was `systems::grow_machines`',
/// which still computes it: `grown_food`, `load_home`).
#[derive(Debug, Clone, PartialEq)]
pub struct GrownFood {
    pub kcal_per_day: f32,
    pub grows: String,
}

impl GrownFood {
    /// The food line as a machine stat.
    pub fn stat(&self) -> MachineStat {
        MachineStat {
            kind: "food".to_string(),
            value: food_value(self.kcal_per_day, &self.grows),
            status: if self.kcal_per_day > 0.0 { "ok" } else { "off" }.to_string(),
        }
    }
}

/// The card text for a computed food figure: "+62 kcal/day (Potato)", `grows` being words. Whole
/// kcal from 10 up, one decimal below, so a herb tower's 3.4 does not read 3.
pub fn food_value(kcal_per_day: f32, grows: &str) -> String {
    let n = if kcal_per_day >= 10.0 { format!("{kcal_per_day:.0}") } else { format!("{kcal_per_day:.1}") };
    words::tf("construction.meters.food_a_day", &[("n", &n), ("grows", &grows)])
}

impl MachineHome {
    /// Load from a RON file, else the copy of it built into the exe, by file name: when the file is
    /// absent (v0.744, so a zero-file fresh install still gets the full home machine layout), and when
    /// this version cannot read it (BUG-673: until then one typo left the home with no machine at
    /// all), which the log and the screen then say. `None` for a file with neither.
    ///
    /// A file that names `ship_machines` comes back with that file's rows merged in (see the
    /// field), so every caller sees the same set it saw before the ship's machines moved out.
    ///
    /// WITHOUT the grow machines' food figures (`grown` is empty): those come from the
    /// simulation's crop model, above the ship, so every caller above the ship loads through
    /// `systems::grow_machines::load_home`, which fills them (the crate split's rung 0; this
    /// filled them itself before). Only the ship's own code and tests call this directly.
    pub fn load(path: &Path) -> Option<Self> {
        // One read of the catalog for both files (the household's and the ship's it merges).
        let catalog = MachineCatalog::load(path.parent());
        let mut h = Self::load_file_with(path, &catalog)?;
        if let Some(file) = h.ship_machines.clone() {
            let ship_path = path.parent().map(|d| d.join(&file)).unwrap_or_else(|| file.clone().into());
            match Self::load_file_with(&ship_path, &catalog) {
                Some(ship) => {
                    h.merge_ship_machines(ship);
                    h.stand_in_every_centre(path.parent().and_then(Path::parent));
                }
                None => log::warn!(
                    "machines: {} names ship machines {}, which did not load; the ship's machines are missing",
                    path.display(),
                    ship_path.display()
                ),
            }
        }
        // A page a screen wall names twice is refused (its cell is left empty), said once here.
        for problem in h.screen_wall_problems() {
            log::warn!("machines: {}: {problem}", path.display());
        }
        Some(h)
    }

    /// Every page the screen walls refuse, one sentence each (`screen_walls::expand`): a page named
    /// twice, or one an ordinary screen in the same room already shows. Logged at load and checked
    /// by `just validate-data`.
    pub fn screen_wall_problems(&self) -> Vec<String> {
        screen_walls::expand(&self.screen_walls, &self.instances, &self.catalog).1
    }

    /// One machine file as written, its catalog resolved: disk first, else the embedded copy by
    /// file name, no merge and no computed food. The catalog is the one beside it
    /// (`MachineCatalog::load`) with this file's `overrides` over it.
    pub fn load_file(path: &Path) -> Option<Self> {
        Self::load_file_with(path, &MachineCatalog::load(path.parent()))
    }

    /// The ship's own machines (`ship.ron` under `data_dir`) and no household's, in every town centre that stands.
    pub fn load_ship(data_dir: &Path) -> Option<Self> {
        let mut h = Self::load_file(&data_dir.join("machines").join("ship.ron"))?;
        h.stand_in_every_centre(Some(data_dir));
        Some(h)
    }

    /// Read which town centres stand (`ShipPart::centres`) from `data_dir`.
    fn stand_in_every_centre(&mut self, data_dir: Option<&Path>) {
        let Some(dir) = data_dir else { return };
        self.ship_part.centres = crate::ring_plots::centre_copies(dir).unwrap_or_else(|e| {
            log::warn!("machines: the town centres past Main Street's have none, since the ship did not load: {e}");
            Vec::new()
        });
    }

    /// Whether `id` is one of the ship's machines standing again in a further town centre: no row of a file, so nothing edits it.
    fn is_centre_copy(id: &str) -> bool {
        !crate::ring_plots::centre_of(id).1.is_empty()
    }

    /// `load_file` with the catalog already read (`load` reads it once for both files).
    fn load_file_with(path: &Path, catalog: &MachineCatalog) -> Option<Self> {
        let rel = path.file_name().map(|f| format!("machines/{}", f.to_string_lossy()))?;
        if !path.is_file() && !humanity_core::embedded_data::EMBEDDED_KEYS.contains(&rel.as_str()) {
            return None; // absent is fine, distributed builds may omit it
        }
        // In the English it is written in: the build editor writes this file back.
        humanity_core::embedded_data::load_kept_file_or_embedded(path, &rel, |bytes| {
            Self::parse(std::str::from_utf8(bytes).map_err(|e| format!("it is not UTF-8 text ({e})"))?, catalog)
        })
        .ok()
    }

    /// A machine file's text read over `catalog` (`resolve_catalog`): what every loader does after
    /// reading the file, and how a test builds a home from RON (`&MachineCatalog::default()` gives
    /// it only the types its own `overrides` define).
    pub fn parse(text: &str, catalog: &MachineCatalog) -> Result<Self, String> {
        let mut h = ron::from_str::<MachineHome>(text).map_err(|e| e.to_string())?;
        h.resolve_catalog(catalog);
        Ok(h)
    }

    /// Build `catalog` from the one catalog with this file's `overrides` over it. An override
    /// naming a type the catalog lacks is still applied (the game keeps working) and said in the
    /// log; `override_problems` is the check that refuses it.
    pub fn resolve_catalog(&mut self, catalog: &MachineCatalog) {
        let mut defs = catalog.defs();
        for (id, def) in &self.overrides {
            if !defs.contains_key(id) {
                log::warn!("machines: an override names '{id}', which {} does not define", catalog::CATALOG_FILE);
            }
            defs.insert(id.clone(), def.clone());
        }
        self.catalog = defs;
    }

    /// Every override that names a type the one catalog does not define, one sentence each: a
    /// home may give a catalog type its own figures, never invent a type (minimum-home rung 1).
    pub fn override_problems(&self, catalog: &MachineCatalog) -> Vec<String> {
        let defs = catalog.defs();
        self.overrides
            .keys()
            .filter(|id| !defs.contains_key(*id))
            .map(|id| format!("override '{id}' names a type {} does not define: add it there first", catalog::CATALOG_FILE))
            .collect()
    }

    /// Append a ship machine file's rows, arrays, connections, loops and conduit graph, and the
    /// figures it gives any type itself (its `overrides`) where this file gives that type none
    /// (this file's wins on a clash; `overrides` stays this file's own, so a save never copies the
    /// ship's into a home). The loops' names and the conduit nodes' ids are recorded in
    /// `ship_part`, because they carry no zone and `split_for_save` must send exactly these back.
    fn merge_ship_machines(&mut self, ship: MachineHome) {
        for (k, def) in ship.overrides {
            if !self.overrides.contains_key(&k) {
                self.catalog.insert(k, def);
            }
        }
        self.instances.extend(ship.instances);
        self.arrays.extend(ship.arrays);
        self.screen_walls.extend(ship.screen_walls);
        self.connections.extend(ship.connections);
        self.ship_part.loops.extend(ship.loops.iter().map(|l| l.name.clone()));
        self.loops.extend(ship.loops);
        self.ship_part.conduit_nodes.extend(ship.conduit_nodes.iter().map(|n| n.id.clone()));
        self.conduit_nodes.extend(ship.conduit_nodes);
        self.conduit_edges.extend(ship.conduit_edges);
    }

    /// True when the machine row `id` belongs to the ship and the ship's rows are read-only right
    /// now (`ShipPart::locked`, outside the Dev mode). The editor skips such a machine when
    /// picking and listing, and the edit methods below refuse it. One that stands again in a further town centre always is.
    pub fn is_locked(&self, id: &str) -> bool {
        Self::is_centre_copy(id) || (self.ship_part.locked && self.ship_machines.is_some() && self.ship_row_ids().contains(id))
    }

    /// Every machine id that is read-only right now (`is_locked`), computed once: none but the further town centres' when the
    /// ship's rows may be edited. For callers that test many ids a frame.
    pub fn locked_ids(&self) -> std::collections::HashSet<String> {
        if self.ship_part.locked && self.ship_machines.is_some() {
            self.ship_row_ids()
        } else if self.ship_part.centres.is_empty() {
            Default::default()
        } else {
            self.ship_row_ids().into_iter().filter(|id| Self::is_centre_copy(id)).collect()
        }
    }

    /// True when a connection touches a read-only ship row (`is_locked`).
    pub fn connection_locked(&self, from: &str, to: &str) -> bool {
        let locked = self.locked_ids();
        locked.contains(from) || locked.contains(to)
    }

    /// True when a row in `zone` belongs to the ship's machine file rather than a home's: any zone
    /// but the home (`default_machine_zone`) and the home's pod under its plot
    /// (`ship_structure::HOME_POD_ZONE_ID`, 2026-12-18), which is the household's, saved in its own
    /// file and counted in its own figures.
    pub fn is_ship_zone(zone: &str) -> bool {
        zone != default_machine_zone() && zone != crate::ship_structure::HOME_POD_ZONE_ID
    }

    /// Every machine id (instances and array cells) that belongs to the ship file.
    fn ship_row_ids(&self) -> std::collections::HashSet<String> {
        self.all_instances()
            .into_iter()
            .filter(|i| Self::is_ship_zone(&i.zone))
            .map(|i| i.id)
            .collect()
    }

    /// Split a merged layout: (the household file's part, the ship file's part). Without a
    /// `ship_machines` link nothing is split off (the whole layout is the household's).
    /// `ship_overrides` is the ship file's own `overrides` as it stands on disk, written back to it
    /// unchanged (nothing edits a type in the game); the household keeps its own.
    ///
    /// A CONNECTION goes with the ship only when it touches a ship row and neither end is one of
    /// the household's (ship homes increment 6, lane 1A): a wire from the household's battery to
    /// a Commons machine is the household's, kept in its own file, because every household file
    /// that merges the ship file gets the ship's connections too, and the cell home has no battery_7
    /// for the family home's wires to name. Until lane 1A any wire touching a ship row went to the
    /// ship file, so a Dev save moved the family home's three Commons power wires back there.
    fn split_for_save(&self, ship_overrides: &BTreeMap<String, MachineDef>) -> (MachineHome, Option<MachineHome>) {
        if self.ship_machines.is_none() {
            return (self.clone(), None);
        }
        let ship_ids = self.ship_row_ids();
        let household_ids: std::collections::HashSet<String> =
            self.all_instances().into_iter().filter(|i| !Self::is_ship_zone(&i.zone)).map(|i| i.id).collect();
        let touches_ship = |c: &MachineConnection| {
            (ship_ids.contains(&c.from) || ship_ids.contains(&c.to)) && !household_ids.contains(&c.from) && !household_ids.contains(&c.to)
        };
        // Loops and conduit nodes carry no zone: the ones `load` merged in from the ship file go
        // back there (`ship_part`); a conduit edge goes with the ship when either end is a ship
        // row or a ship node, the same rule a connection follows. Everything else is the home's.
        let ship_loop = |l: &HomeLoop| self.ship_part.loops.contains(&l.name);
        let ship_node = |n: &ConduitNode| self.ship_part.conduit_nodes.contains(&n.id);
        let ship_end = |e: &ConduitEnd| match e {
            ConduitEnd::Machine(id) => ship_ids.contains(id),
            ConduitEnd::Node(id) => self.ship_part.conduit_nodes.contains(id),
        };
        let ship_edge = |e: &ConduitEdge| ship_end(&e.from) || ship_end(&e.to);
        let mut home = self.clone();
        home.instances.retain(|i| !Self::is_ship_zone(&i.zone));
        home.arrays.retain(|a| !Self::is_ship_zone(&a.zone));
        home.screen_walls.retain(|w| !Self::is_ship_zone(&w.zone));
        home.connections.retain(|c| !touches_ship(c));
        home.loops.retain(|l| !ship_loop(l));
        home.conduit_nodes.retain(|n| !ship_node(n));
        home.conduit_edges.retain(|e| !ship_edge(e));
        let ship = MachineHome {
            ship_machines: None,
            ship_part: Default::default(),
            catalog: BTreeMap::new(),
            overrides: ship_overrides.clone(),
            instances: self.instances.iter().filter(|i| Self::is_ship_zone(&i.zone)).cloned().collect(),
            arrays: self.arrays.iter().filter(|a| Self::is_ship_zone(&a.zone)).cloned().collect(),
            screen_walls: self.screen_walls.iter().filter(|w| Self::is_ship_zone(&w.zone)).cloned().collect(),
            connections: self.connections.iter().filter(|c| touches_ship(c)).cloned().collect(),
            loops: self.loops.iter().filter(|l| ship_loop(l)).cloned().collect(),
            conduit_nodes: self.conduit_nodes.iter().filter(|n| ship_node(n)).cloned().collect(),
            conduit_edges: self.conduit_edges.iter().filter(|e| ship_edge(e)).cloned().collect(),
            grown: Default::default(),
            paid: Default::default(),
        };
        (home, Some(ship))
    }

    /// The figures the linked ship file gives types itself (its `overrides`, as on disk; empty
    /// when there is no ship file or it gives none).
    fn ship_overrides(&self, home_path: &Path) -> BTreeMap<String, MachineDef> {
        let Some(file) = &self.ship_machines else { return Default::default() };
        home_path
            .parent()
            .map(|d| d.join(file))
            .and_then(|p| Self::load_file(&p))
            .map(|s| s.overrides)
            .unwrap_or_default()
    }

    /// Write the ship's part of a merged layout back to the linked ship file next to
    /// `home_path` (the editor calls this only with ShipStructureEditing). Ok(None) when this
    /// layout links no ship file.
    pub fn save_ship_part(&self, home_path: &Path) -> Result<Option<std::path::PathBuf>, String> {
        let Some(file) = &self.ship_machines else { return Ok(None) };
        let (_, ship) = self.split_for_save(&self.ship_overrides(home_path));
        let Some(ship) = ship else { return Ok(None) };
        let path = home_path.parent().map(|d| d.join(file)).unwrap_or_else(|| file.clone().into());
        ship.write_ron(&path)?;
        Ok(Some(path))
    }

    /// Write the layout back to a RON file -- the construction editor's machine save +
    /// the AI's edit target are the SAME file, so an AI-placed machine is player-editable
    /// and vice versa (the home-design parity principle). A header points at the docs;
    /// the body is anonymous-struct RON, matching the seed's style + always re-loadable.
    ///
    /// A layout that links a ship machine file (`ship_machines`) writes only the HOUSEHOLD'S
    /// part here; the ship's rows stay in the ship file (`save_ship_part` writes them, from the
    /// Dev mode only), so a save from any mode can never copy the Commons into a home.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let (mut home, _) = self.split_for_save(&self.ship_overrides(path));
        // A data file is the default home: what a character paid for the machines they placed is
        // theirs, kept in their save (`HouseholdMachines`), never in the shared file.
        home.paid.clear();
        home.write_ron(path)
    }

    /// True when the row in `zone` is the SHIP's, which only the linked ship file holds (no ship
    /// file linked: every row is the household's, as `split_for_save` has it).
    fn is_ship_row_zone(&self, zone: &str) -> bool {
        self.ship_machines.is_some() && Self::is_ship_zone(zone)
    }

    /// The household's part of this layout, for a character's save (engine/own_home.rs,
    /// 2026-10-04): the rows `save` writes to the home's own file, never the ship's, and what was
    /// paid for the ones still placed.
    pub fn household_rows(&self) -> HouseholdMachines {
        let (home, _) = self.split_for_save(&Default::default());
        let paid: BTreeMap<String, String> = {
            let placed: std::collections::HashSet<&str> = home.instances.iter().map(|i| i.id.as_str()).collect();
            home.paid.iter().filter(|(id, _)| placed.contains(id.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect()
        };
        HouseholdMachines {
            instances: home.instances,
            arrays: home.arrays,
            screen_walls: home.screen_walls,
            connections: home.connections,
            conduit_nodes: home.conduit_nodes,
            conduit_edges: home.conduit_edges,
            paid,
        }
    }

    /// Put a character's own household rows in place of this layout's (engine/own_home.rs): the
    /// household's part becomes `rows`, and the ship's part (its rows, connections, loops and
    /// conduit graph, merged in from the linked ship file) stays as loaded. A saved row in a ship
    /// zone, a connection between two of the ship's rows, or a conduit edge reaching the ship's,
    /// is not the household's and is left out, as is a payment for a machine that is not among
    /// the rows. A wire from one of the household's machines to a ship row IS the household's
    /// (`split_for_save`, increment 6 lane 1A) and is kept. The catalog, the overrides and the
    /// loops stay the data file's.
    pub fn set_household_rows(&mut self, rows: HouseholdMachines) {
        let ship_ids: std::collections::HashSet<String> =
            if self.ship_machines.is_some() { self.ship_row_ids() } else { Default::default() };
        let ship_nodes = self.ship_part.conduit_nodes.clone();
        let (_, ship) = self.split_for_save(&Default::default());
        let ship = ship.unwrap_or_else(|| MachineHome {
            ship_machines: None,
            ship_part: Default::default(),
            catalog: BTreeMap::new(),
            overrides: BTreeMap::new(),
            instances: Vec::new(),
            arrays: Vec::new(),
            connections: Vec::new(),
            loops: Vec::new(),
            conduit_nodes: Vec::new(),
            conduit_edges: Vec::new(),
            screen_walls: Vec::new(),
            grown: Default::default(),
            paid: Default::default(),
        });
        let ship_end = |e: &ConduitEnd| match e {
            ConduitEnd::Machine(id) => ship_ids.contains(id),
            ConduitEnd::Node(id) => ship_nodes.contains(id),
        };
        let mut instances: Vec<MachineInstance> = rows.instances.into_iter().filter(|i| !self.is_ship_row_zone(&i.zone)).collect();
        let mut arrays: Vec<MachineArray> = rows.arrays.into_iter().filter(|a| !self.is_ship_row_zone(&a.zone)).collect();
        let mut screen_walls: Vec<ScreenWall> = rows.screen_walls.into_iter().filter(|w| !self.is_ship_row_zone(&w.zone)).collect();
        let mut connections: Vec<MachineConnection> =
            rows.connections.into_iter().filter(|c| !(ship_ids.contains(&c.from) && ship_ids.contains(&c.to))).collect();
        let mut conduit_nodes: Vec<ConduitNode> = rows.conduit_nodes.into_iter().filter(|n| !ship_nodes.contains(&n.id)).collect();
        let mut conduit_edges: Vec<ConduitEdge> = rows.conduit_edges.into_iter().filter(|e| !ship_end(&e.from) && !ship_end(&e.to)).collect();
        let placed: std::collections::HashSet<String> = instances.iter().map(|i| i.id.clone()).collect();
        self.paid = rows.paid.into_iter().filter(|(id, _)| placed.contains(id)).collect();
        // The household's rows first, the ship's after them, the order `load` merges them in.
        instances.extend(ship.instances);
        arrays.extend(ship.arrays);
        screen_walls.extend(ship.screen_walls);
        connections.extend(ship.connections);
        conduit_nodes.extend(ship.conduit_nodes);
        conduit_edges.extend(ship.conduit_edges);
        self.instances = instances;
        self.arrays = arrays;
        self.screen_walls = screen_walls;
        self.connections = connections;
        self.conduit_nodes = conduit_nodes;
        self.conduit_edges = conduit_edges;
    }

    /// The payments whose machine is no longer placed, taken out of `paid` (engine/own_home.rs
    /// gives each item back): a machine removed by any path, the Remove button, the Delete key, a
    /// group delete or a removed room. A paid machine is always an explicit instance (a placement
    /// makes one), so an array cell never counts. Sorted by instance id.
    pub fn take_unplaced_payments(&mut self) -> Vec<(String, String)> {
        let gone: Vec<String> = {
            let placed: std::collections::HashSet<&str> = self.instances.iter().map(|i| i.id.as_str()).collect();
            self.paid.keys().filter(|id| !placed.contains(id.as_str())).cloned().collect()
        };
        gone.into_iter().filter_map(|id| self.paid.remove(&id).map(|item| (id, item))).collect()
    }

    /// Serialize this layout as it stands, keeping the target file's leading comment header.
    fn write_ron(&self, path: &Path) -> Result<(), String> {
        // A file that does not read is someone's edit half done, and the machines in the game are then
        // the built-in copy's (`load_file_with`): never written over it, as `save_assembled` keeps a
        // home design (BUG-615). The next Save after the file reads writes it.
        if let Some(e) = std::fs::read_to_string(path).ok().and_then(|text| ron::from_str::<MachineHome>(&text).err()) {
            return Err(format!("{}: {e}", path.display()));
        }
        let config = ron::ser::PrettyConfig::default().struct_names(false);
        let body = ron::ser::to_string_pretty(self, config).map_err(|e| e.to_string())?;
        // Preserve the existing file's LEADING comment block (the authored design header) so a
        // save no longer strips the documentation -- the failure that silently degraded the
        // shipped home.ron when an in-game "Save machines" rewrote it. serde cannot keep comments
        // interspersed with the data, but the top-of-file design rationale is the most valuable and
        // survives this way. Falls back to a pointer-to-docs header if absent or uncommented.
        let preserved = std::fs::read_to_string(path).ok().and_then(|existing| {
            let header: String = existing
                .lines()
                .take_while(|l| l.trim_start().starts_with("//") || l.trim().is_empty())
                .collect::<Vec<_>>()
                .join("\n");
            if header.contains("//") {
                Some(format!("{}\n\n", header.trim_end()))
            } else {
                None
            }
        });
        let header = preserved.unwrap_or_else(|| {
            "// HumanityOS home machine layout. Editable in the construction editor or by\n\
             // hand. Real-world energy/water/food model: docs/design/self-sufficiency.md.\n\
             // Design architecture: docs/design/home-machines.md.\n\n"
                .to_string()
        });
        std::fs::write(path, format!("{header}{body}")).map_err(|e| e.to_string())
    }

    /// The stat readouts to SHOW for a machine type: its catalog stats, with a grow
    /// machine's food line replaced by the computed one (`grown`). Every card, the
    /// construction editor and the garden overview read stats through this, so no two
    /// of them show a different food figure for the same machine.
    pub fn stats_for(&self, machine: &str) -> Vec<MachineStat> {
        let mut stats = self.catalog.get(machine).map(|d| d.stats.clone()).unwrap_or_default();
        if let Some(g) = self.grown.get(machine) {
            stats.retain(|s| s.kind != "food");
            stats.insert(0, g.stat());
        }
        stats
    }

    /// The household's computed food, kcal a day: every one of ITS OWN placed machines
    /// (instances and array cells) at its type's computed figure. The Home page and the garden
    /// overview both show this one number. The ship's machines merged in (the Commons garden)
    /// are the ship's, not counted here (`owner`, 2026-11-21; `ship_share` counts them): until
    /// then this added up every row, so the family home's food loop counted the Commons garden
    /// as its own.
    pub fn grown_kcal_per_day(&self) -> f32 {
        self.grown_kcal_per_day_of(Owner::Household)
    }

    /// A machine-instance id not already used by ANY placed machine, so the editor can add a
    /// machine without colliding (e.g. "solar_panel_7"). Checks the full id space -- explicit
    /// instances AND every array-expanded cell -- so a generated id can never duplicate an
    /// array cell like "tower_0" (which would silently mis-route connections + stack labels at
    /// load time). (v0.522: was instances-only.)
    pub fn unique_instance_id(&self, base: &str) -> String {
        let all = self.all_instances();
        let used: std::collections::HashSet<&str> = all.iter().map(|i| i.id.as_str()).collect();
        let mut n = 0u32;
        loop {
            let candidate = format!("{base}_{n}");
            if !used.contains(candidate.as_str()) {
                return candidate;
            }
            n += 1;
        }
    }

    /// Remove the explicit instance with this id AND prune every connection that touched it,
    /// so the editor's "Remove" (and an AI edit) never leaves dangling connections pointing at
    /// a machine that no longer exists. Keeps home.ron internally consistent (the
    /// "every connection endpoint is a real instance" invariant the tests assert). (v0.522)
    ///
    /// A read-only ship row (`is_locked`) is left alone: removing it would only last until the
    /// next load, because the save outside the Dev mode does not write the ship's file.
    pub fn remove_instance(&mut self, id: &str) {
        if self.is_locked(id) {
            return;
        }
        self.instances.retain(|i| i.id != id);
        self.connections.retain(|c| c.from != id && c.to != id);
        // Also prune conduit edges referencing this machine (v0.581), so deleting a machine never
        // leaves a dangling graph edge.
        self.conduit_edges.retain(|e| {
            e.from != ConduitEnd::Machine(id.to_string()) && e.to != ConduitEnd::Machine(id.to_string())
        });
    }

    /// If `id` is an ARRAY-expanded cell (not a direct instance), EXPLODE its whole array into direct
    /// `instances` so each cell becomes individually movable, then return true. The cells keep the EXACT
    /// ids + positions `all_instances()` generated (`{prefix}_{idx}` at origin + step), so any connection
    /// or selection referencing a cell stays valid and nothing visually jumps. A direct instance (or an
    /// unknown id) returns false. This is what makes "drag a grain tray that's part of an array" work --
    /// the editor calls it the moment such a cell is actually dragged. (v0.625)
    ///
    /// A SCREEN WALL's cell does the same (in-world screens rung 3, 2026-11-27): the whole wall
    /// becomes one instance per cell with the ids, places, sizes and pages it expanded to, so the
    /// build editor's handles and a screen's cog have an instance to change and the change saves.
    pub fn detach_array_member(&mut self, id: &str) -> bool {
        if self.instances.iter().any(|i| i.id == id) {
            return false; // already a direct, movable instance
        }
        if let Some(wall_idx) = self.screen_walls.iter().position(|w| w.pages.iter().any(|p| w.cell_id(p) == id)) {
            // Expanded with the walls before it, so a page an earlier wall already named stays
            // refused exactly as it was on screen.
            let (before, after) = (
                screen_walls::expand(&self.screen_walls[..wall_idx], &self.instances, &self.catalog).0.len(),
                screen_walls::expand(&self.screen_walls[..=wall_idx], &self.instances, &self.catalog).0,
            );
            self.instances.extend(after.into_iter().skip(before));
            self.screen_walls.remove(wall_idx);
            return true;
        }
        let Some(arr_idx) = self.arrays.iter().position(|arr| {
            let count = (arr.rows * arr.cols) as usize;
            (0..count).any(|k| format!("{}_{}", arr.id_prefix, k) == id)
        }) else {
            return false; // not an array cell either -- unknown id
        };
        let arr = self.arrays.remove(arr_idx);
        let mut idx = 0usize;
        for r in 0..arr.rows {
            for c in 0..arr.cols {
                self.instances.push(MachineInstance {
                    id: format!("{}_{}", arr.id_prefix, idx),
                    machine: arr.machine.clone(),
                    room: arr.room.clone(),
                    offset: (
                        arr.origin.0 + c as f32 * arr.spacing.0,
                        arr.origin.1,
                        arr.origin.2 + r as f32 * arr.spacing.1,
                    ),
                    rotation: arr.rotation,
                    zone: arr.zone.clone(),
                    screen_source: None,
                    screen_size_m: None,
                });
                idx += 1;
            }
        }
        true
    }

    /// Mint a unique conduit-node id (v0.581), e.g. "node_3".
    pub fn unique_node_id(&self) -> String {
        let mut n = self.conduit_nodes.len();
        loop {
            let id = format!("node_{n}");
            if !self.conduit_nodes.iter().any(|c| c.id == id) {
                return id;
            }
            n += 1;
        }
    }

    /// Add a conduit junction node at `pos`; returns its new id. (v0.581)
    pub fn add_conduit_node(&mut self, pos: (f32, f32, f32), kind: &str) -> String {
        let id = self.unique_node_id();
        self.conduit_nodes.push(ConduitNode { id: id.clone(), pos, tier: 0, kind: kind.to_string(), grid_tie: false });
        id
    }

    /// Move a conduit node; returns true if found. (v0.581)
    pub fn move_conduit_node(&mut self, id: &str, pos: (f32, f32, f32)) -> bool {
        if let Some(n) = self.conduit_nodes.iter_mut().find(|n| n.id == id) {
            n.pos = pos;
            true
        } else {
            false
        }
    }

    /// Remove a conduit node AND prune every edge touching it. (v0.581)
    /// A read-only ship node (`end_locked`) is kept.
    pub fn remove_conduit_node(&mut self, id: &str) {
        if self.end_locked(&ConduitEnd::Node(id.to_string())) {
            return;
        }
        self.conduit_nodes.retain(|n| n.id != id);
        let end = ConduitEnd::Node(id.to_string());
        self.conduit_edges.retain(|e| e.from != end && e.to != end);
    }

    /// Whether a ConduitEnd resolves to a live machine or an existing node. (v0.581)
    fn conduit_end_is_live(&self, end: &ConduitEnd) -> bool {
        match end {
            ConduitEnd::Machine(id) => self.all_instances().into_iter().any(|i| &i.id == id),
            ConduitEnd::Node(id) => self.conduit_nodes.iter().any(|n| &n.id == id),
        }
    }

    /// Add a conduit edge between two endpoints. Refuses a self-edge, a dead endpoint, or an exact
    /// duplicate -- so the editor + an AI can only ever produce valid, routable wiring. (v0.581)
    pub fn add_conduit_edge(&mut self, from: ConduitEnd, to: ConduitEnd, kind: &str) -> bool {
        if from == to || !self.conduit_end_is_live(&from) || !self.conduit_end_is_live(&to) {
            return false;
        }
        // Not to a read-only ship row or node (`end_locked`): the save outside Dev would drop it.
        if self.end_locked(&from) || self.end_locked(&to) {
            return false;
        }
        if self.conduit_edges.iter().any(|e| e.from == from && e.to == to) {
            return false;
        }
        self.conduit_edges.push(ConduitEdge { from, to, kind: kind.to_string() });
        true
    }

    /// Remove a conduit edge by index; returns true if removed. (v0.581)
    /// An edge touching a read-only ship row or node (`end_locked`) is kept.
    pub fn remove_conduit_edge(&mut self, idx: usize) -> bool {
        match self.conduit_edges.get(idx) {
            Some(e) if !self.end_locked(&e.from) && !self.end_locked(&e.to) => {
                self.conduit_edges.remove(idx);
                true
            }
            _ => false,
        }
    }

    /// True when a conduit end is a read-only ship row (`is_locked`), or a conduit node that came
    /// from the ship file while the ship part is locked (`ShipPart::locked`).
    fn end_locked(&self, end: &ConduitEnd) -> bool {
        match end {
            ConduitEnd::Machine(id) => self.is_locked(id),
            ConduitEnd::Node(id) => {
                self.ship_part.locked && self.ship_machines.is_some() && self.ship_part.conduit_nodes.contains(id)
            }
        }
    }

    /// Resolve a ConduitEnd to a world anchor (v0.581): a MACHINE uses the SAME low pipe anchor the
    /// renderer uses (placement pos + 0.35 m up); a NODE uses its clamped position. `placements` are
    /// the resolved machine placements; `bounds` is the world (min, max) AABB to clamp nodes into --
    /// the single home box pre-v0.754, the whole ship's zone AABB now (nodes carry no zone id; they
    /// are free graph junctions anywhere on the ship).
    pub fn conduit_anchor(
        &self,
        end: &ConduitEnd,
        placements: &[(String, (f32, f32, f32), f32)], // (id, pos, floor_y)
        bounds: ((f32, f32, f32), (f32, f32, f32)),    // world (min xyz, max xyz)
    ) -> Option<(f32, f32, f32)> {
        let (mn, mx) = bounds;
        match end {
            ConduitEnd::Machine(id) => placements
                .iter()
                .find(|(pid, _, _)| pid == id)
                .map(|(_, pos, floor_y)| (pos.0, floor_y + 0.35, pos.2)),
            ConduitEnd::Node(id) => self.conduit_nodes.iter().find(|n| &n.id == id).map(|n| {
                (
                    n.pos.0.clamp(mn.0 + 0.3, (mx.0 - 0.3).max(mn.0 + 0.3)),
                    n.pos.1.clamp(mn.1 + 0.1, mx.1.max(mn.1 + 0.1)),
                    n.pos.2.clamp(mn.2 + 0.3, (mx.2 - 0.3).max(mn.2 + 0.3)),
                )
            }),
        }
    }

    /// Drop every machine (explicit instance + array grid) placed in `room_id`, then prune any
    /// connection whose endpoint no longer resolves. Called when a room is deleted in the
    /// construction editor so its machines do not become orphaned -- invisible in-world (the
    /// renderer skips a machine whose room is gone) AND un-removable through the GUI (you can no
    /// longer select the deleted room to reach them). Returns true if anything was removed, so
    /// the caller knows whether to persist. (v0.522)
    ///
    /// NOTE (v0.538): this matches by the stored `.room` STRING id, which is the legacy AABB-room
    /// (ship) model. In a HomeStructure box home `.room` is advisory and machines are positioned
    /// absolutely, so this would not reliably find a machine sitting in a flood-fill region -- but
    /// the box editor (`draw_wall_editor`) deletes machines individually by id via `remove_instance`
    /// and has no room-delete action, so the gap does not manifest there. A geometric
    /// remove-in-AABB is a follow-up if box homes ever gain room deletion.
    pub fn remove_room(&mut self, room_id: &str) -> bool {
        let count = |h: &Self| h.instances.len() + h.arrays.len() + h.screen_walls.len() + h.connections.len();
        let before = count(self);
        self.instances.retain(|i| i.room != room_id);
        self.arrays.retain(|a| a.room != room_id);
        self.screen_walls.retain(|w| w.room != room_id);
        // Prune connections whose endpoints no longer exist among the surviving machines.
        let live: std::collections::HashSet<String> =
            self.all_instances().into_iter().map(|i| i.id).collect();
        self.connections.retain(|c| live.contains(&c.from) && live.contains(&c.to));
        count(self) != before
    }

    /// Add a connection (pipe/cable) between two existing machines. Refuses a self-loop, an
    /// empty/unknown endpoint, or an exact (from,to) duplicate, so the editor's connection UI
    /// (and an AI edit) can only ever produce valid, loadable wiring. Returns true if added.
    /// (v0.523)
    /// Also refused: a wire to or from a read-only ship row (`is_locked`), which the save outside
    /// the Dev mode would drop.
    pub fn add_connection(&mut self, from: &str, to: &str, kind: &str) -> bool {
        if from == to || from.is_empty() || to.is_empty() || self.connection_locked(from, to) {
            return false;
        }
        let live: std::collections::HashSet<String> =
            self.all_instances().into_iter().map(|i| i.id).collect();
        if !live.contains(from) || !live.contains(to) {
            return false;
        }
        if self.connections.iter().any(|c| c.from == from && c.to == to) {
            return false;
        }
        self.connections.push(MachineConnection {
            from: from.to_string(),
            to: to.to_string(),
            kind: kind.to_string(),
            spec: None,
            under_floor: false,
        });
        true
    }

    /// Remove the connection at `idx` (an index into `connections`). Returns true if removed.
    /// (v0.523)
    /// A connection touching a read-only ship row (`is_locked`) is kept.
    pub fn remove_connection(&mut self, idx: usize) -> bool {
        match self.connections.get(idx) {
            Some(c) if !self.connection_locked(&c.from, &c.to) => {
                self.connections.remove(idx);
                true
            }
            _ => false,
        }
    }

    /// Remove the connection between two machines, in EITHER direction (v0.626). Lets the viewport
    /// "click a pipe -> Remove" gizmo drop a wire by its endpoints without knowing its list index.
    /// Returns true if a connection was removed. One touching a read-only ship row is kept.
    pub fn remove_connection_between(&mut self, a: &str, b: &str) -> bool {
        if self.connection_locked(a, b) {
            return false;
        }
        let before = self.connections.len();
        self.connections
            .retain(|c| !((c.from == a && c.to == b) || (c.from == b && c.to == a)));
        self.connections.len() != before
    }

    /// Per-utility USAGE METERS for the home (v0.630, grid S2): daily generation vs demand + a self-
    /// sufficiency fraction for power (kWh/day), water (L/day), and data (Mbps). Pure + world-free
    /// (computed from the placed machines' catalog defs), so it runs in the editor + an AI can read it.
    /// Non-punitive: it tells you what you make + use, never penalises consuming. `sun_hours` ~ 4.5.
    /// Power demand is what each machine takes from the home's grid averaged over a day
    /// (`MachineDef::average_load_watts`, 2026-09-27; it was every consumer's full draw for 24 h),
    /// with ship life support on the grid or not by `basis`; a work station's working draw, which
    /// only runs while a craft does, is named in the summary instead of charged for the day.
    /// Power generation is what the home makes on its own averaged over a day
    /// (`MachineDef::average_supply_watts`, 2026-09-27: each panel's yield at the site, a wind
    /// turbine's site average); a backstop genset is shown apart, as what it can add while it runs
    /// (`UtilityMeter::backstop_watts`), because it makes nothing until fuel is burned for it.
    /// The share of the household's draw at fixtures of `inst`'s kind that `inst` takes
    /// (`MachineDef::household_use`, 2026-10-20, ship homes increment 7): one over the number of
    /// placed machines of that kind in its zone (`all`, usually `all_instances()`), so the kind
    /// draws the household's use however many fixtures share it. 1 for a machine whose draw is its
    /// own, and for one not in the catalog.
    pub fn household_share(&self, inst: &MachineInstance, all: &[MachineInstance]) -> f32 {
        if !self.catalog.get(&inst.machine).map_or(false, |d| d.household_use) {
            return 1.0;
        }
        let n = all.iter().filter(|i| i.machine == inst.machine && i.zone == inst.zone).count().max(1);
        1.0 / n as f32
    }

    /// Litres a minute of water the placed machine `inst` draws (2026-10-20): its def's draw
    /// (`MachineDef::water_demand_lpm`) times its `household_share`. What the water meter adds
    /// up; the live plumbing splits a household fixture's draw the same way every tick
    /// (`ecs::components::HouseholdUse`, systems::plumbing). 0 for a machine not in the catalog.
    pub fn water_demand_lpm_of(&self, inst: &MachineInstance, all: &[MachineInstance]) -> f32 {
        self.catalog.get(&inst.machine).map_or(0.0, |d| d.water_demand_lpm() * self.household_share(inst, all))
    }

    /// Litres a minute through the placed machine `inst`'s ports of `utility` going `dir`
    /// (2026-10-21): its def's figure times its `household_share`, so what a household's fixtures
    /// send out is shared the way what they draw is. The house's two toilets send the septic tank
    /// the household's flushing once, what its inlet takes, not twice. 0 for a machine not in
    /// the catalog.
    pub fn port_flow_lpm_of(&self, inst: &MachineInstance, all: &[MachineInstance], utility: humanity_core::utilities::Utility, dir: humanity_core::utilities::PortDir) -> f32 {
        self.catalog.get(&inst.machine).map_or(0.0, |d| {
            d.derive_ports().iter().filter(|p| p.utility == utility && p.dir == dir).map(|p| p.flow_lpm).sum::<f32>() * self.household_share(inst, all)
        })
    }

    /// What the placed machine `inst` (of catalog type `def`) draws averaged over a day, W, and
    /// where that figure comes from (2026-10-22, the operator's "Do rooms not automatically
    /// calculate their volumes on the fly?"): what it really drew over its last game day, from
    /// the simulation's record (`recorded`, `machines::day_energy`), once it has run a whole one;
    /// until then, and for a machine the record does not decide (`MachineDef::day_is_recorded`),
    /// its data's figure (`MachineDef::average_load_watts`). Its own draw, whoever powers it:
    /// `grid_day_draw` says what of it the home's grid carries.
    ///
    /// Before this a controller-driven machine was charged the `average_watts` a person had
    /// measured once in the shipped home, so a room resized, a fan moved or a player's own room
    /// left the figure where it was (`day_energy_tests`).
    pub fn day_draw(&self, inst: &MachineInstance, def: &MachineDef, recorded: Option<&crate::machines::day_energy::DayEnergy>) -> DayDraw {
        let estimate = def.average_load_watts(MeterBasis { life_support_on_grid: true, recorded: None }, is_grow_light(&inst.machine));
        if !def.day_is_recorded() {
            return DayDraw { watts: estimate, shed_watts: 0.0, source: DaySource::Data };
        }
        match recorded.and_then(|r| r.day_of(&inst.id, &inst.machine)) {
            Some(day) => DayDraw {
                watts: day.average_w() as f32,
                shed_watts: (day.shed_wh / crate::machines::day_energy::DAY_HOURS as f64) as f32,
                source: DaySource::Measured,
            },
            None => DayDraw {
                watts: estimate,
                shed_watts: 0.0,
                source: DaySource::Estimated { hours: recorded.map_or(0.0, |r| r.hours_of(&inst.id, &inst.machine)) as f32 },
            },
        }
    }

    /// What the placed machine `inst` takes from the home's GRID averaged over a day under
    /// `basis` (2026-10-22): its `day_draw`, or nothing for a ship life support machine the
    /// station's plant powers (Station-supplied).
    pub fn grid_day_draw(&self, inst: &MachineInstance, def: &MachineDef, basis: MeterBasis) -> DayDraw {
        let d = self.day_draw(inst, def, basis.recorded);
        if def.is_ship_life_support() && !basis.life_support_on_grid {
            DayDraw { watts: 0.0, shed_watts: 0.0, ..d }
        } else {
            d
        }
    }

    /// The live line a Home page loop shows (`HomeLoop::meter`, 2026-10-22): for `Power`, what
    /// the home uses a day and what it makes, by the power meter under `basis`; for `Air` and
    /// `Water`, what that loop's machines draw a day, by type. Each says how many of its figures
    /// are measured over the last game day and how many are still the data's estimate. None when
    /// nothing in the home answers it.
    pub fn loop_meter_line(&self, which: LoopMeter, sun_hours: f32, basis: MeterBasis) -> Option<String> {
        let power = self.utility_meters(sun_hours, basis).into_iter().find(|m| m.utility == "power")?;
        let catalog = &self.catalog;
        let pick = |s: &MeterSource| {
            let Some(def) = catalog.get(&s.machine) else { return false };
            match which {
                LoopMeter::Power => true,
                LoopMeter::Air => def.holds_air(),
                LoopMeter::Water => def.is_water_machine() && !def.holds_air(),
            }
        };
        let picked = UtilityMeter { sources: power.sources.iter().filter(|s| pick(s)).cloned().collect(), ..power.clone() };
        let (measured, estimated) = picked.measured_and_estimated();
        let how = day_sources_sentence(measured, estimated);
        if which == LoopMeter::Power {
            let (used, made) = (format!("{:.1}", power.demand), format!("{:.1}", power.generation));
            return Some(words::tf("construction.meters.loop_power", &[("used", &used), ("made", &made)]) + &how);
        }
        if picked.sources.is_empty() {
            return None;
        }
        let kwh: f32 = picked.sources.iter().map(|s| s.draw.watts * 24.0 / 1000.0).sum();
        let groups = group_sources(picked.sources.iter(), catalog);
        let list = source_group_line(&groups);
        Some(words::tf("construction.meters.loop_machines", &[("kwh", &format!("{kwh:.1}")), ("list", &list)]) + &how)
    }

    pub fn utility_meters(&self, sun_hours: f32, basis: MeterBasis) -> Vec<UtilityMeter> {
        let (mut supply_watts, mut consumer_watts) = (0.0f32, 0.0f32);
        let (mut backstop_w, mut backstop_lph) = (0.0f32, 0.0f32);
        let mut working_watts = 0.0f32;
        let mut life_support_watts = 0.0f32; // Station-supplied: what the reactor gives ship life support
        let (mut water_prod, mut water_dem) = (0.0f32, 0.0f32);
        let (mut data_sup, mut data_dem) = (0.0f32, 0.0f32);
        let mut sources = Vec::new();
        // The household's own machines only (2026-11-21, `owner`): the ship's rows merged in are
        // the ship's, powered by its reactor and counted in `ship_share`.
        let all = self.instances_of(Owner::Household);
        for inst in &all {
            if let Some(def) = self.catalog.get(&inst.machine) {
                supply_watts += def.average_supply_watts(sun_hours);
                let (w, lph) = def.backstop_watts();
                backstop_w += w;
                backstop_lph += lph;
                // Each machine's day (2026-10-22): measured once it has run one, else its data's
                // estimate. A battery is STORAGE, not demand (fixed v0.664; it draws 0 here).
                let day = self.day_draw(inst, def, basis.recorded);
                consumer_watts += self.grid_day_draw(inst, def, basis).watts;
                if def.is_ship_life_support() && !basis.life_support_on_grid {
                    life_support_watts += day.watts;
                }
                if day.watts > 0.0 || def.day_is_recorded() {
                    sources.push(MeterSource { id: inst.id.clone(), machine: inst.machine.clone(), draw: day });
                }
                working_watts += def.working_extra_watts();
                water_prod += def.water_production_lpm();
                // A household fixture adds its share of the household's draw (2026-10-20).
                water_dem += self.water_demand_lpm_of(inst, &all);
                data_sup += def.data_supply_mbps();
                data_dem += def.data_demand_mbps();
            }
        }
        let mut meters = Vec::new();
        // POWER: kWh/day, what the home makes on its own against what it uses, each averaged
        // over a day; the backstop apart.
        let p_gen = supply_watts * 24.0 / 1000.0;
        let p_dem = consumer_watts * 24.0 / 1000.0;
        if p_gen > 0.0 || p_dem > 0.0 || backstop_w > 0.0 {
            let mut m = make_utility_meter("power", p_gen, p_dem, "kWh/day");
            if working_watts > 0.0 {
                m.summary.push_str(&words::tf("construction.meters.stations", &[("kw", &format!("{:.1}", working_watts / 1000.0))]));
            }
            if backstop_w > 0.0 {
                m.summary.push_str(&backstop_summary(backstop_w, backstop_lph, p_dem - p_gen));
            }
            m.backstop_watts = backstop_w;
            m.backstop_fuel_lph = backstop_lph;
            // The ship's reactor (2026-09-27, systems::ship_power): the default mode feeds
            // every home island past what the home makes, and ship life support, metered.
            if basis.life_support_on_grid {
                if p_dem > p_gen {
                    m.summary.push_str(words::t("construction.meters.realistic"));
                }
            } else {
                let ls = life_support_watts * 24.0 / 1000.0;
                m.reactor = (p_dem - p_gen).max(0.0) + ls;
                m.returned = (p_gen - p_dem).max(0.0);
                let grid = format!("{:.1}", (p_dem - p_gen).max(0.0));
                m.summary.push_str(&words::tf(
                    "construction.meters.reactor",
                    &[("total", &format!("{:.1}", m.reactor)), ("grid", &grid), ("life", &format!("{ls:.1}"))],
                ));
                if m.returned > 0.0 {
                    m.summary.push_str(&words::tf("construction.meters.returned", &[("kwh", &format!("{:.1}", m.returned))]));
                }
            }
            // Where the figures come from (2026-10-22): measured, or the data's estimate.
            m.sources = sources;
            let (measured, estimated) = m.measured_and_estimated();
            m.summary.push_str(&day_sources_sentence(measured, estimated));
            meters.push(m);
        }
        // WATER: L/day (lpm over 1440 min).
        let w_gen = water_prod * 1440.0;
        let w_dem = water_dem * 1440.0;
        if w_gen > 0.0 || w_dem > 0.0 {
            meters.push(make_utility_meter("water", w_gen, w_dem, "L/day"));
        }
        // DATA: Mbps (instantaneous link rate, not a daily total).
        if data_sup > 0.0 || data_dem > 0.0 {
            meters.push(make_utility_meter("data", data_sup, data_dem, "Mbps"));
        }
        meters
    }

    /// The GROW-LIGHT POWER METER (v0.664): the honest teaching artifact from
    /// docs/design/self-sufficiency.md ("a live grow-light draw vs power budget meter that turns
    /// red the instant any LED is added past the free pump headroom") and the one-person design's
    /// gap #5 (2026-07-01). Pure + world-free, computed from the placed machines' catalog defs, so it runs in
    /// the construction editor and an AI can read it before committing a design.
    ///
    /// Returns `None` when no grow light is placed (the meter row only appears once one exists).
    /// A grow light is any placed machine whose catalog id is `grow_light` or starts with
    /// `grow_light_` (data-driven: add wattage variants to the catalog, no code change).
    ///
    /// The math, all in kWh/day like `utility_meters`:
    /// - lights draw = fixture watts x `GROW_LIGHT_DUTY_HOURS` (6 h: the garden timer runs them
    ///   from sunset to its 18 h photoperiod, unlike the 24 h worst-case the generic meter charges
    ///   every consumer).
    /// - free headroom = generation - every NON-grow-light demand (its average draw for 24 h,
    ///   `MachineDef::average_load_watts` under `basis`, matching `utility_meters`); batteries are
    ///   storage, never demand.
    /// - verdict: lights within headroom (green) / past headroom, eating battery reserves daily
    ///   (amber) / lights ALONE exceed the whole home's generation (red).
    pub fn grow_light_report(&self, sun_hours: f32, basis: MeterBasis) -> Option<GrowLightReport> {
        let mut count = 0usize;
        let mut grow_watts = 0.0f32;
        // The lights' day (2026-10-22): measured once each has run one, else its timer's hours.
        let (mut lights_day_watts, mut lights_measured) = (0.0f32, 0usize);
        let (mut supply_watts, mut other_watts) = (0.0f32, 0.0f32);
        // The household's own machines, as `utility_meters` counts them (2026-11-21).
        for inst in self.instances_of(Owner::Household) {
            let Some(def) = self.catalog.get(&inst.machine) else { continue };
            // What the home makes on its own, as utility_meters counts it (2026-09-27; a
            // backstop genset is not headroom, it is fuel).
            supply_watts += def.average_supply_watts(sun_hours);
            if is_grow_light(&inst.machine) {
                count += 1;
                grow_watts += def.electrical_load_watts();
                let day = self.grid_day_draw(&inst, def, basis);
                lights_day_watts += day.watts;
                lights_measured += usize::from(day.source == DaySource::Measured);
            } else {
                // What the rest takes averaged over a day, as utility_meters charges it
                // (2026-09-27; batteries none; measured or estimated, 2026-10-22).
                other_watts += self.grid_day_draw(&inst, def, basis).watts;
            }
        }
        if count == 0 {
            return None;
        }
        let generation_kwh_day = supply_watts * 24.0 / 1000.0;
        let other_demand_kwh_day = other_watts * 24.0 / 1000.0;
        let headroom_kwh_day = generation_kwh_day - other_demand_kwh_day;
        let draw_kwh_day = lights_day_watts * 24.0 / 1000.0;
        let (verdict, tail) = if draw_kwh_day > generation_kwh_day {
            (
                GrowLightVerdict::ExceedsGeneration,
                words::tf("construction.meters.grow_exceeds", &[("made", &format!("{generation_kwh_day:.1}"))]),
            )
        } else if draw_kwh_day > headroom_kwh_day {
            (
                GrowLightVerdict::EatingReserves,
                words::tf(
                    "construction.meters.grow_reserves",
                    &[
                        ("free", &format!("{:.1}", headroom_kwh_day.max(0.0))),
                        ("short", &format!("{:.1}", draw_kwh_day - headroom_kwh_day.max(0.0))),
                    ],
                ),
            )
        } else {
            (
                GrowLightVerdict::WithinHeadroom,
                words::tf("construction.meters.grow_within", &[("free", &format!("{headroom_kwh_day:.1}"))]),
            )
        };
        let hours = format!("{GROW_LIGHT_DUTY_HOURS:.0}");
        let how = match lights_measured {
            0 => words::tf("construction.meters.grow_estimated", &[("watts", &format!("{grow_watts:.0}")), ("hours", &hours)]),
            n if n == count => words::t("construction.meters.grow_measured").to_string(),
            n => words::tf("construction.meters.grow_some_measured", &[("n", &n), ("hours", &hours)]),
        };
        let summary = words::tn("construction.meters.grow_lights", count as i64, &[("kwh", &format!("{draw_kwh_day:.1}")), ("how", &how), ("tail", &tail)]);
        Some(GrowLightReport {
            count,
            watts: grow_watts,
            draw_kwh_day,
            headroom_kwh_day,
            generation_kwh_day,
            verdict,
            summary,
        })
    }

    /// A design-time buildability check over the placed machines: is there a power source for the
    /// load, does energy balance over a representative day (with the battery carrying the solar-off
    /// window), and is the wiring intact. Pure + world-free so it runs in the construction editor
    /// AND is callable by an AI before it commits a design. `sun_hours` = representative daily peak-
    /// equivalent sun (the self-sufficiency model uses ~4.5; a panel with a sourced `average_watts`
    /// ignores it). Real kWh/day, not nameplate -- this is the home-design real-world-validity
    /// guarantee. (v0.524, Stage 3 -- docs/design/home-grid.md section 17.7.) Since 2026-09-27 the energy
    /// balance counts only what the home makes on its own (`MachineDef::average_supply_watts`); a
    /// home that balances only by running its backstop genset every day WARNS, naming the hours and
    /// the fuel, and one that cannot balance even with the genset running all day FAILS.
    ///
    /// Run lengths (the Conduits and Data links checks) measure between the two machines' offsets
    /// as written; on a ship, where offsets are zone-local, use `buildability_report_in` with the
    /// ship's zones so a run between two zones measures in ship metres.
    pub fn buildability_report(&self, sun_hours: f32, basis: MeterBasis) -> BuildabilityReport {
        self.buildability_report_in(sun_hours, basis, None)
    }

    /// Where a machine row stands for measuring a run to another machine: its ship position
    /// (`zone_world_pos` in its zone) when the ship's zones are known, else its offset as written.
    /// Since increment 1a offsets are zone-local, so subtracting two offsets in different zones
    /// measured the home's battery to the Commons at 10 m instead of the real 75 m.
    fn run_pos(inst: &MachineInstance, zones: Option<&ZoneRects>) -> (f32, f32, f32) {
        // Its centre kept inside the zone: a run's length needs no footprint (`zone_world_pos`).
        match zones.and_then(|z| z.resolve(&inst.zone)) {
            Some(zr) => zone_world_pos(zr, inst.offset, (0.0, 0.0)),
            None => inst.offset,
        }
    }

    /// The length of a run between machines `from` and `to` (metres, straight line, at least
    /// 1 m), measured the way the Conduits and Data links checks measure it. None when either
    /// id is not a placed machine.
    pub fn run_length(&self, from: &str, to: &str, zones: Option<&[ZoneRect]>) -> Option<f32> {
        let all = self.all_instances();
        let a = all.iter().find(|i| i.id == from)?;
        let b = all.iter().find(|i| i.id == to)?;
        let zones = zones.map(ZoneRects::of);
        let (p, q) = (Self::run_pos(a, zones.as_ref()), Self::run_pos(b, zones.as_ref()));
        Some((crate::det_math::powi(p.0 - q.0, 2) + crate::det_math::powi(p.1 - q.1, 2) + crate::det_math::powi(p.2 - q.2, 2)).sqrt().max(1.0))
    }

    /// `buildability_report` with the ship's zones (`ShipStructure::zone_rects`), so the run
    /// lengths it sizes cables and data links by are measured in ship metres (`run_pos`).
    pub fn buildability_report_in(&self, sun_hours: f32, basis: MeterBasis, zones: Option<&[ZoneRect]>) -> BuildabilityReport {
        let zones = zones.map(ZoneRects::of);
        // The HOUSEHOLD'S design (2026-11-21, `owner`): its own machines and its own wires. The
        // ship's rows merged in are the ship's, on the ship's supply, so the power circuit no
        // longer asks the Commons' loads to reach this household's panels (merging the ship's
        // rows into the one-person homestead failed that check before). `everyone` is every
        // placed row: a household wire to a ship machine reaches a real machine, not a dangling
        // end, and is sized like any other run the household pays for.
        let everyone = self.all_instances();
        let all: Vec<MachineInstance> = everyone.iter().filter(|i| self.owner_of(i) == Owner::Household).cloned().collect();
        let ship_ids: std::collections::HashSet<&str> =
            everyone.iter().filter(|i| self.owner_of(i) == Owner::Ship).map(|i| i.id.as_str()).collect();
        let wires: Vec<&MachineConnection> =
            self.connections.iter().filter(|c| !(ship_ids.contains(c.from.as_str()) && ship_ids.contains(c.to.as_str()))).collect();
        // Sum the electrical roles across every placed machine (via its catalog def's power).
        let mut solar_peak = 0.0f32; // W at full sun
        let mut steady_watts = 0.0f32; // W a fuel-free generator makes, averaged over a day (wind)
        let mut supply_watts = 0.0f32; // W the home makes on its own, averaged over a day
        let (mut backstop_w, mut backstop_lph) = (0.0f32, 0.0f32); // gensets: W while running, L/h
        let mut consumer_watts = 0.0f32; // W draw, full
        let mut average_watts = 0.0f32; // W draw averaged over a day (2026-09-27)
        let mut battery_wh = 0.0f32; // Wh storage
        for inst in &all {
            if let Some(def) = self.catalog.get(&inst.machine) {
                supply_watts += def.average_supply_watts(sun_hours);
                // Every load the meter charges, a machine whose electrical port carries its
                // continuous-equivalent without a power role (a tower's pump, the freezer)
                // included, so the balance and the Usage meter agree (2026-09-27; this counted
                // only the Consumers, 5.7 kWh a day short of the family meter). A battery's
                // terminal is storage, not load.
                if !matches!(def.power, Some(MachinePower::Battery { .. })) {
                    consumer_watts += def.electrical_load_watts();
                }
                // Measured over its last game day once it has run one (2026-10-22).
                average_watts += self.grid_day_draw(inst, def, basis).watts;
                match &def.power {
                    Some(MachinePower::Solar { peak_watts, .. }) => solar_peak += peak_watts,
                    Some(MachinePower::Generator { watts, fuel_lph, .. }) => {
                        if *fuel_lph > 0.0 {
                            backstop_w += watts;
                            backstop_lph += fuel_lph;
                        } else {
                            steady_watts += watts;
                        }
                    }
                    Some(MachinePower::Battery { capacity_wh, .. }) => battery_wh += capacity_wh,
                    _ => {}
                }
            }
        }
        let sun = sun_hours.clamp(0.0, 24.0);
        let gen_daily = supply_watts * 24.0; // Wh/day the home makes on its own
        // What the loads take in a day: each one's average draw
        // (`MachineDef::average_load_watts`), not its full draw for 24 h.
        let use_daily = average_watts * 24.0; // Wh/day
        let mut checks = Vec::new();

        // 1. A power source exists for the load.
        if consumer_watts > 0.0 {
            if solar_peak <= 0.0 && steady_watts <= 0.0 && backstop_w <= 0.0 {
                checks.push(BuildabilityCheck {
                    name: words::t("construction.checks.power_source").into(),
                    status: CheckStatus::Fail,
                    detail: words::tf("construction.checks.no_source", &[("watts", &format!("{consumer_watts:.0}"))]),
                });
            } else {
                checks.push(BuildabilityCheck {
                    name: words::t("construction.checks.power_source").into(),
                    status: CheckStatus::Pass,
                    detail: words::tf(
                        "construction.checks.sources",
                        &[("panels", &format!("{solar_peak:.0}")), ("steady", &format!("{steady_watts:.0}")), ("backstop", &format!("{backstop_w:.0}"))],
                    ),
                });
            }
        }

        // 2. Energy balances over a representative day, battery carries the solar-off window.
        if use_daily > 0.0 {
            let name = words::t("construction.checks.energy_balance").to_string();
            let (made, used) = (format!("{:.1}", gen_daily / 1000.0), format!("{:.1}", use_daily / 1000.0));
            if gen_daily + 1.0 < use_daily {
                let short_kwh = (use_daily - gen_daily) / 1000.0;
                let backstop_kwh_day = backstop_w * 24.0 / 1000.0;
                if backstop_w > 0.0 && backstop_kwh_day + 0.001 >= short_kwh {
                    // Balances only on fuel: say how much.
                    let hours = short_kwh / (backstop_w / 1000.0);
                    checks.push(BuildabilityCheck {
                        name,
                        status: CheckStatus::Warn,
                        detail: words::tf(
                            "construction.checks.balance_on_fuel",
                            &[
                                ("made", &made),
                                ("used", &used),
                                ("short", &format!("{short_kwh:.1}")),
                                ("hours", &format!("{hours:.1}")),
                                ("fuel", &format!("{:.1}", hours * backstop_lph)),
                            ],
                        ),
                    });
                } else {
                    let detail = if backstop_w > 0.0 {
                        words::tf(
                            "construction.checks.balance_short_with_backstop",
                            &[("made", &made), ("used", &used), ("backstop", &format!("{backstop_kwh_day:.1}"))],
                        )
                    } else {
                        words::tf("construction.checks.balance_short", &[("made", &made), ("used", &used)])
                    };
                    checks.push(BuildabilityCheck { name, status: CheckStatus::Fail, detail });
                }
            } else {
                // Generation covers the day; can the battery carry the load while solar is off?
                let night_h = (24.0 - sun).max(0.0);
                let night_deficit_w = (average_watts - steady_watts).max(0.0);
                let night_need = night_deficit_w * night_h; // Wh the battery must supply overnight
                let battery = format!("{:.1}", battery_wh / 1000.0);
                if battery_wh + 1.0 < night_need {
                    let (spare, night) = (format!("{:.1}", (gen_daily - use_daily) / 1000.0), format!("{:.1}", night_need / 1000.0));
                    checks.push(BuildabilityCheck {
                        name,
                        status: CheckStatus::Warn,
                        detail: words::tf("construction.checks.balance_night_short", &[("spare", &spare), ("battery", &battery), ("night", &night)]),
                    });
                } else {
                    checks.push(BuildabilityCheck {
                        name,
                        status: CheckStatus::Pass,
                        detail: words::tf("construction.checks.balance_ok", &[("made", &made), ("used", &used), ("battery", &battery)]),
                    });
                }
            }
        }

        // 3. Wiring integrity: no connection points at a machine that is not placed (an AI hand-
        //    edit could introduce a dangling reference the editor's add_connection would refuse).
        if !wires.is_empty() {
            let live: std::collections::HashSet<&str> = everyone.iter().map(|i| i.id.as_str()).collect();
            let dangling = wires.iter().filter(|c| !live.contains(c.from.as_str()) || !live.contains(c.to.as_str())).count();
            let name = words::t("construction.checks.wiring").to_string();
            if dangling > 0 {
                let detail = words::tf("construction.checks.wiring_missing", &[("n", &dangling)]);
                checks.push(BuildabilityCheck { name, status: CheckStatus::Fail, detail });
            } else {
                let detail = words::tf("construction.checks.wiring_ok", &[("n", &wires.len())]);
                checks.push(BuildabilityCheck { name, status: CheckStatus::Pass, detail });
            }
        }

        // 4. Conduits (v0.605): every POWER run needs a real copper cable that carries the load it
        //    serves over the run length, within ampacity + <=5% voltage drop. Auto-picks the lightest
        //    copper that passes (the teaching moment: a lamp run takes thin 14 AWG; an industrial feeder
        //    needs 6 AWG). Run length is the straight line between the two machines in ship metres
        //    (`run_pos`, given the zones). A connection may pin a cable via `spec`; otherwise it's
        //    auto-sized.
        let power_runs: Vec<&MachineConnection> = wires.iter().copied().filter(|c| c.kind == "power").collect();
        if !power_runs.is_empty() {
            const VOLTS: f32 = 120.0; // residential default; per-connection voltage is a later increment
            let by_id: std::collections::HashMap<&str, &MachineInstance> =
                everyone.iter().map(|i| (i.id.as_str(), i)).collect();
            let dist = |a: (f32, f32, f32), b: (f32, f32, f32)| {
                (crate::det_math::powi(a.0 - b.0, 2) + crate::det_math::powi(a.1 - b.1, 2) + crate::det_math::powi(a.2 - b.2, 2)).sqrt()
            };
            let mut worst = CheckStatus::Pass;
            let mut sized = 0usize; // runs we auto-sized or validated OK/marginal
            let mut failing: Vec<String> = Vec::new();
            for c in &power_runs {
                let (Some(from), Some(to)) =
                    (by_id.get(c.from.as_str()), by_id.get(c.to.as_str()))
                else {
                    continue; // a dangling run is already flagged by the Wiring check
                };
                // Load the cable must carry: the destination's draw, else the source's supply.
                let dest_load = self.catalog.get(&to.machine).map(|d| d.electrical_load_watts()).unwrap_or(0.0);
                let load = if dest_load > 0.0 {
                    dest_load
                } else {
                    self.catalog.get(&from.machine).map(|d| d.electrical_supply_watts()).unwrap_or(0.0)
                };
                if load <= 0.0 {
                    continue; // no real electrical load on this run -- nothing to size
                }
                let len = dist(Self::run_pos(from, zones.as_ref()), Self::run_pos(to, zones.as_ref())).max(1.0);
                match &c.spec {
                    // An explicitly pinned cable: validate it against the load.
                    Some(id) => match conduit_type(id) {
                        Some(cable) => {
                            let chk = check_cable(cable, load, VOLTS, len);
                            match chk.verdict {
                                CableVerdict::Pass => sized += 1,
                                CableVerdict::Warn => {
                                    sized += 1;
                                    worst = worst.max(CheckStatus::Warn);
                                }
                                CableVerdict::Fail => {
                                    worst = CheckStatus::Fail;
                                    failing.push(run_line(c, chk.reason));
                                }
                            }
                        }
                        None => {
                            worst = CheckStatus::Fail;
                            failing.push(run_line(c, words::tf("construction.checks.cable_unknown", &[("id", id)])));
                        }
                    },
                    // Auto-pick the lightest copper that carries it.
                    None => match lightest_cable_for(load, VOLTS, len) {
                        Some(_) => sized += 1,
                        None => {
                            worst = CheckStatus::Fail;
                            let (watts, metres) = (format!("{load:.0}"), format!("{len:.0}"));
                            failing.push(run_line(c, words::tf("construction.checks.cable_none", &[("watts", &watts), ("metres", &metres)])));
                        }
                    },
                }
            }
            let detail = if failing.is_empty() {
                words::tf("construction.checks.cables_ok", &[("n", &sized)])
            } else {
                failing.join(words::t("common.long_list_separator"))
            };
            // Only emit the check if at least one run had a real load to size (sized + failing > 0).
            if sized > 0 || !failing.is_empty() {
                checks.push(BuildabilityCheck { name: words::t("construction.checks.conduits").into(), status: worst, detail });
            }
        }

        // 5. Power circuit (v0.606): the operator's "no magic transmission". Every electrical LOAD
        //    must trace through power cabling to a real generation source (panel/generator) -- a load
        //    on a battery-only or unwired circuit can't actually run. Union-find over the power graph.
        if let Some(circuit) = self.power_circuit_check(&all) {
            checks.push(circuit);
        }

        // 6. Data links (v0.621): every DATA run needs a medium (ethernet/fibre/WiFi) that carries the
        //    destination's bandwidth demand over the run length. Auto-pick the plainest, or validate a
        //    pinned medium. A wireless medium is judged like a wired one, on bandwidth and range (its
        //    RF-harms-a-grow caution was removed 2026-09-27 with the crop harm). Length as the
        //    Conduits check measures it (`run_pos`).
        let data_runs: Vec<&MachineConnection> = wires.iter().copied().filter(|c| c.kind == "data").collect();
        if !data_runs.is_empty() {
            let by_id: std::collections::HashMap<&str, &MachineInstance> =
                everyone.iter().map(|i| (i.id.as_str(), i)).collect();
            let dist = |a: (f32, f32, f32), b: (f32, f32, f32)| {
                (crate::det_math::powi(a.0 - b.0, 2) + crate::det_math::powi(a.1 - b.1, 2) + crate::det_math::powi(a.2 - b.2, 2)).sqrt()
            };
            let mut worst = CheckStatus::Pass;
            let mut sized = 0usize;
            let mut notes: Vec<String> = Vec::new();
            for c in &data_runs {
                let (Some(from), Some(to)) = (by_id.get(c.from.as_str()), by_id.get(c.to.as_str())) else {
                    continue; // a dangling run is flagged by the Wiring check
                };
                let demand = self.catalog.get(&to.machine).map(|d| d.data_demand_mbps()).unwrap_or(0.0);
                if demand <= 0.0 {
                    continue; // nothing demands data on this run
                }
                let len = dist(Self::run_pos(from, zones.as_ref()), Self::run_pos(to, zones.as_ref())).max(1.0);
                let medium = match &c.spec {
                    Some(id) => data_medium(id),
                    None => plainest_link_for(demand, len),
                };
                match medium {
                    Some(m) => {
                        match check_data_link(m, demand, len).verdict {
                            DataVerdict::Pass => sized += 1,
                            DataVerdict::Warn => {
                                sized += 1;
                                worst = worst.max(CheckStatus::Warn);
                            }
                            DataVerdict::Fail => {
                                worst = CheckStatus::Fail;
                                let medium = m.label_words();
                                notes.push(run_line(
                                    c,
                                    words::tf(
                                        "construction.checks.medium_short",
                                        &[("medium", &medium), ("mbps", &format!("{demand:.0}")), ("metres", &format!("{len:.0}"))],
                                    ),
                                ));
                            }
                        }
                    }
                    None => {
                        worst = CheckStatus::Fail;
                        let why = match &c.spec {
                            Some(id) => words::tf("construction.checks.medium_unknown", &[("id", id)]),
                            None => words::tf(
                                "construction.checks.medium_none",
                                &[("mbps", &format!("{demand:.0}")), ("metres", &format!("{len:.0}"))],
                            ),
                        };
                        notes.push(run_line(c, why));
                    }
                }
            }
            if sized > 0 || !notes.is_empty() {
                let detail = if notes.is_empty() {
                    words::tf("construction.checks.data_ok", &[("n", &sized)])
                } else {
                    notes.join(words::t("common.long_list_separator"))
                };
                checks.push(BuildabilityCheck { name: words::t("construction.checks.data_links").into(), status: worst, detail });
            }
        }

        // 7. The bead pipe (ore-to-parts.md section 4.4).
        checks.extend(self.bead_pipe_check(&all));

        BuildabilityReport { checks }
    }

    /// THE MACHINES NO BEAD PIPE REACHES (2026-12-22): each one that takes beads and shares no pipe, or
    /// line of pipes, with a machine that makes them. At the real speed they wait (the crafting tick);
    /// Simplified pays the pipe no mind.
    pub fn off_the_bead_pipe(&self, all: &[MachineInstance]) -> std::collections::BTreeSet<String> {
        let has = |i: &MachineInstance, dir| self.catalog.get(&i.machine).is_some_and(|d| d.beads(dir));
        let roots = self.utility_component_roots(all, Utility::Beads.id(), &|i| has(i, PortDir::In) || has(i, PortDir::Out));
        let made: std::collections::HashSet<&String> = all.iter().filter(|i| has(i, PortDir::Out)).filter_map(|i| roots.get(&i.id)).collect();
        all.iter().filter(|i| has(i, PortDir::In) && !roots.get(&i.id).is_some_and(|r| made.contains(r))).map(|i| i.id.clone()).collect()
    }

    /// The "Bead pipe" check: a warning naming each machine no pipe reaches, for a home whose printers take
    /// beads. None for a home with none.
    fn bead_pipe_check(&self, all: &[MachineInstance]) -> Option<BuildabilityCheck> {
        let takes = all.iter().filter(|i| self.catalog.get(&i.machine).is_some_and(|d| d.beads(PortDir::In))).count();
        let off = self.off_the_bead_pipe(all);
        let (status, detail) = if off.is_empty() {
            (CheckStatus::Pass, format!("{takes} machine(s) take beads, and a pipe brings them to every one"))
        } else {
            let names: Vec<&str> = off.iter().map(String::as_str).collect();
            (CheckStatus::Warn, format!("no bead pipe from a refinery or a recycler reaches {}: at the real speed they wait", names.join(", ")))
        };
        (takes > 0).then(|| BuildabilityCheck { name: "Bead pipe".into(), status, detail })
    }

    /// Union-find over a UTILITY graph (connections + conduit edges of one `kind`, traversing junction
    /// nodes), returning each MEMBER machine id -> its component ROOT id (a stable representative).
    /// Generic over the utility so power + water (+ future air/data) share one tested implementation.
    /// `is_member` decides which machines participate (e.g. has a power role, or has a water port). An
    /// unwired member is its own component. Node endpoints are keyed "node:<id>" so they can't collide
    /// with a machine id. (v0.607/v0.608)
    fn utility_component_roots(
        &self,
        all: &[MachineInstance],
        kind: &str,
        is_member: &dyn Fn(&MachineInstance) -> bool,
    ) -> std::collections::HashMap<String, String> {
        use std::collections::HashMap;
        let mut parent: HashMap<String, String> = HashMap::new();
        fn find(parent: &mut HashMap<String, String>, x: &str) -> String {
            let p = parent.entry(x.to_string()).or_insert_with(|| x.to_string()).clone();
            if p == x {
                return p;
            }
            let root = find(parent, &p);
            parent.insert(x.to_string(), root.clone());
            root
        }
        fn union(parent: &mut HashMap<String, String>, a: &str, b: &str) {
            let ra = find(parent, a);
            let rb = find(parent, b);
            if ra != rb {
                parent.insert(ra, rb);
            }
        }
        // Seed every member machine as its own node (so an unwired member is its own component).
        for inst in all.iter().filter(|i| is_member(i)) {
            find(&mut parent, &inst.id);
        }
        for c in self.connections.iter().filter(|c| c.kind == kind) {
            union(&mut parent, &c.from, &c.to);
        }
        let end_key = |e: &ConduitEnd| match e {
            ConduitEnd::Machine(id) => id.clone(),
            ConduitEnd::Node(id) => format!("node:{id}"),
        };
        for e in self.conduit_edges.iter().filter(|e| e.kind == kind) {
            union(&mut parent, &end_key(&e.from), &end_key(&e.to));
        }
        let mut roots = HashMap::new();
        for inst in all.iter().filter(|i| is_member(i)) {
            let r = find(&mut parent, &inst.id);
            roots.insert(inst.id.clone(), r);
        }
        roots
    }

    /// Each ELECTRICAL machine id -> its component ROOT over the power graph. (v0.607)
    fn power_component_roots(&self, all: &[MachineInstance]) -> std::collections::HashMap<String, String> {
        let is_electrical =
            |inst: &MachineInstance| self.catalog.get(&inst.machine).and_then(|d| d.power.as_ref()).is_some();
        self.utility_component_roots(all, "power", &is_electrical)
    }

    /// Assign 0-based, deterministic ISLAND indices from a roots map (sorted-root order). (v0.607)
    fn islands_from_roots(roots: std::collections::HashMap<String, String>) -> std::collections::HashMap<String, u32> {
        let mut distinct: Vec<&String> = roots.values().collect();
        distinct.sort();
        distinct.dedup();
        let index: std::collections::HashMap<&String, u32> =
            distinct.iter().enumerate().map(|(i, r)| (*r, i as u32)).collect();
        roots.iter().map(|(id, r)| (id.clone(), index[r])).collect()
    }

    /// Map each ELECTRICAL machine id -> a 0-based ISLAND index (its connected power component), for the
    /// runtime `ElectricalSystem` to flow power per island instead of summing globally (sim-realism gap
    /// #2 -- no magic transmission). (v0.607)
    pub fn electrical_islands(&self, all: &[MachineInstance]) -> std::collections::HashMap<String, u32> {
        Self::islands_from_roots(self.power_component_roots(all))
    }

    /// Map each WATER machine id -> a 0-based ISLAND index over the water-pipe graph, so the
    /// `PlumbingSystem` flows water per plumbed circuit (no magic transmission). A "water machine" is one
    /// with a water/hot-water port OR water storage. (v0.608)
    pub fn water_islands(&self, all: &[MachineInstance]) -> std::collections::HashMap<String, u32> {
        let is_water = |inst: &MachineInstance| {
            self.catalog.get(&inst.machine).map(|d| d.is_water_machine()).unwrap_or(false)
        };
        Self::islands_from_roots(self.utility_component_roots(all, "water", &is_water))
    }

    /// The "Power circuit" buildability check (v0.606): build the electrical graph from power
    /// connections + power conduit edges, find connected components (union-find), and verify every
    /// electrical LOAD shares a component with a real generation source (solar/generator). A battery
    /// is STORAGE, not generation -- a load wired only to an uncharged battery (or to nothing) fails,
    /// because no cable carries power to it. Returns None if the home has no electrical machines.
    fn power_circuit_check(&self, all: &[MachineInstance]) -> Option<BuildabilityCheck> {
        // Classify each instance's electrical role from its catalog def.
        #[derive(PartialEq)]
        enum Role {
            Source,  // solar / generator -- real generation
            Load,    // consumer
            Storage, // battery
        }
        let role_of = |inst: &MachineInstance| -> Option<Role> {
            match self.catalog.get(&inst.machine).and_then(|d| d.power.as_ref()) {
                Some(MachinePower::Solar { .. }) | Some(MachinePower::Generator { .. }) => Some(Role::Source),
                Some(MachinePower::Consumer { .. }) => Some(Role::Load),
                Some(MachinePower::Battery { .. }) => Some(Role::Storage),
                None => None,
            }
        };
        let electrical: Vec<(&MachineInstance, Role)> =
            all.iter().filter_map(|i| role_of(i).map(|r| (i, r))).collect();
        if electrical.is_empty() {
            return None; // nothing electrical to check
        }

        // Connected components from the shared power-graph union-find.
        let roots = self.power_component_roots(all);
        // Which components contain real generation (a Source)?
        let mut powered_roots: std::collections::HashSet<&String> = std::collections::HashSet::new();
        for (inst, role) in &electrical {
            if *role == Role::Source {
                if let Some(r) = roots.get(&inst.id) {
                    powered_roots.insert(r);
                }
            }
        }
        // Tally the problems.
        let mut isolated_loads: Vec<String> = Vec::new();
        let mut uncharged_batteries = 0usize;
        for (inst, role) in &electrical {
            let powered = roots.get(&inst.id).map(|r| powered_roots.contains(r)).unwrap_or(false);
            match role {
                Role::Load if !powered => isolated_loads.push(inst.id.clone()),
                Role::Storage if !powered => uncharged_batteries += 1,
                _ => {}
            }
        }

        let (status, detail) = if !isolated_loads.is_empty() {
            let shown: Vec<&str> = isolated_loads.iter().take(4).map(|s| s.as_str()).collect();
            let mut list = shown.join(words::t("common.list_separator"));
            if isolated_loads.len() > 4 {
                list = words::tf("construction.checks.and_more", &[("list", &list), ("n", &(isolated_loads.len() - 4))]);
            }
            (CheckStatus::Fail, words::tf("construction.checks.loads_unpowered", &[("n", &isolated_loads.len()), ("list", &list)]))
        } else if uncharged_batteries > 0 {
            (CheckStatus::Warn, words::tf("construction.checks.batteries_uncharged", &[("n", &uncharged_batteries)]))
        } else {
            let loads = electrical.iter().filter(|(_, r)| *r == Role::Load).count();
            (CheckStatus::Pass, words::tf("construction.checks.circuit_ok", &[("n", &loads)]))
        };
        Some(BuildabilityCheck { name: words::t("construction.checks.power_circuit").into(), status, detail })
    }

    /// Resolve every placed machine (explicit + array-expanded) to its world draw position +
    /// appearance. Pure + renderer-free: `load_world` turns these into meshes on world entry, and
    /// the construction editor calls this to refresh the machine view LIVE on an edit.
    ///
    /// `zones` selects the coordinate model (v0.538 box mode, generalized per-zone v0.754):
    /// - **zones = Some(rects)** (a ShipStructure multi-zone home): each instance's
    ///   `offset.0`/`offset.2` is a ZONE-LOCAL x/z (increment 1a), kept inside ITS zone's
    ///   footprint and placed at that zone's origin (`zone_world_pos`; `resolve_zone_rect` falls
    ///   back "home" -> first zone for a stale zone id) so a machine with an out-of-box offset
    ///   still lands visibly INSIDE its zone; the y base is the ZONE's floor. No instance is skipped on
    ///   a stale room id -- position no longer depends on the churning flood-fill room ids, so a
    ///   machine survives wall edits and old data still renders.
    /// - **zones = None** (a legacy AABB-room ship layout): the offset is RELATIVE to the room
    ///   center, y up from the room floor, and a machine whose room is missing is skipped --
    ///   exactly as before.
    pub fn placements(
        &self,
        rooms: &std::collections::HashMap<String, RoomGeom>,
        zones: Option<&[ZoneRect]>,
    ) -> Vec<PlacedMachine> {
        let zones = zones.map(ZoneRects::of);
        let place = |inst: MachineInstance| match &zones {
            Some(z) => self.place(&inst, None, Some(z.resolve(&inst.zone)?)),
            None => self.place(&inst, Some(rooms.get(&inst.room)?), None),
        };
        self.all_instances().into_iter().filter_map(place).collect()
    }

    /// The one machine `inst`, placed as [`placements`](Self::placements) places it: in the zone `zone`, or without one in the room
    /// `room` of a layout of rooms. None for a machine the catalog does not have.
    pub fn place(&self, inst: &MachineInstance, room: Option<&RoomGeom>, zone: Option<&ZoneRect>) -> Option<PlacedMachine> {
        let def = self.catalog.get(&inst.machine)?;
        let mut rotation = inst.rotation;
        let (x, y, z, floor_y, ceiling_y) = if let Some(zr) = zone {
            // Zone-local x/z, its footprint kept inside the machine's zone, placed at that
            // zone's origin; y from that zone's floor (`zone_world_pos`).
            let half = plan_half_extents(&def.shape, drawn_size(def, inst), inst.rotation);
            let (x, y, z) = zone_world_pos(zr, inst.offset, half);
            let (_, oy, _) = zr.origin;
            rotation = zr.yaw(rotation);
            (x, y, z, oy, oy + zr.size.2)
        } else {
            let g = room?;
            (
                g.center_x + inst.offset.0,
                g.floor_y + inst.offset.1,
                g.center_z + inst.offset.2,
                g.floor_y,
                g.ceiling_y,
            )
        };
        // A screen resized in the build editor (in-world screens, any size, 2026-11-06): its
        // body follows its picture and its surface's pixels follow the picture's shape, so
        // everything downstream (the body mesh, the pick volume, the quad, the surface) reads
        // one size from here.
        let (size, screen_def) = match (&def.screen, inst.screen_size_m) {
            (Some(sd), Some(display)) => {
                let mut s = sd.clone();
                s.px = screen_px_for_shape(sd.px, display);
                (body_size_for_display(def.size, &sd.face, sd.bezel_m, display), Some(s))
            }
            _ => (def.size, def.screen.clone()),
        };
        // A sphere is center-origin; lift it by its radius so it rests on the floor.
        let (pos, top_y) = if def.shape == "sphere" {
            ((x, y + size.0, z), y + 2.0 * size.0)
        } else {
            ((x, y, z), y + size.1)
        };
        Some(PlacedMachine {
            id: inst.id.clone(),
            room: inst.room.clone(),
            pos,
            top_y,
            floor_y,
            ceiling_y,
            shape: def.shape.clone(),
            size,
            color: def.color,
            label: if def.label.is_empty() { inst.machine.clone() } else { def.label.clone() },
            stats: self.stats_for(&inst.machine),
            rotation,
            model: def.model.clone(),
            model_yaw: def.model_yaw,
            // The instance's own page wins over the def's default, so two
            // wall screens of one catalog type can show different pages.
            screen: screen_def.map(|mut s| {
                if let Some(source) = &inst.screen_source {
                    s.source = source.clone();
                }
                s
            }),
            camera: def.camera,
            camera_px: def.camera_px,
            mirror: def.mirror.clone(),
        })
    }

    /// Every pipe and cable: the written ones, and in each further town centre that stands those between two of its machines.
    pub fn all_connections(&self) -> Vec<MachineConnection> {
        let mut out = self.connections.clone();
        if self.ship_part.centres.is_empty() {
            return out;
        }
        let rows = self.all_instances();
        let zone: std::collections::HashMap<&str, &str> = rows.iter().map(|i| (i.id.as_str(), i.zone.as_str())).collect();
        for c in &self.connections {
            for (place, its) in &self.ship_part.centres {
                let centre = crate::ring_plots::centre_of(its).1;
                let (from, to) = (format!("{}{centre}", c.from), format!("{}{centre}", c.to));
                // Once for each centre, by the place it starts in.
                if zone.get(c.from.as_str()) == Some(&place.as_str()) && zone.contains_key(to.as_str()) {
                    out.push(MachineConnection { from, to, ..c.clone() });
                }
            }
        }
        out
    }

    /// What machine the placed one of this id is (an id `all_instances` gives, a further town centre's too), without placing
    /// them all; None for a screen wall's cell and for an id that is none.
    pub fn kind_of(&self, id: &str) -> Option<&str> {
        let row = crate::ring_plots::centre_of(id).0;
        if let Some(i) = self.instances.iter().find(|i| i.id == row) {
            return Some(&i.machine);
        }
        let (prefix, n) = row.rsplit_once('_').and_then(|(p, n)| Some((p, n.parse::<u64>().ok()?)))?;
        self.arrays.iter().find(|a| a.id_prefix == prefix && n < u64::from(a.rows) * u64::from(a.cols)).map(|a| a.machine.as_str())
    }

    /// All placed machines: the explicit `instances` plus every `arrays` grid expanded
    /// row-major into individual instances, then the ship's own again in every further town centre that stands
    /// (`ShipPart::centres`), their ids ending as their zones' do, and a screen there showing its own centre's camera. This is what
    /// the renderer should iterate.
    pub fn all_instances(&self) -> Vec<MachineInstance> {
        let mut out = self.instances.clone();
        for arr in &self.arrays {
            let mut idx = 0usize;
            for r in 0..arr.rows {
                for c in 0..arr.cols {
                    out.push(MachineInstance {
                        id: format!("{}_{}", arr.id_prefix, idx),
                        machine: arr.machine.clone(),
                        room: arr.room.clone(),
                        offset: (
                            arr.origin.0 + c as f32 * arr.spacing.0,
                            arr.origin.1,
                            arr.origin.2 + r as f32 * arr.spacing.1,
                        ),
                        rotation: arr.rotation,
                        zone: arr.zone.clone(),
                        // Array cells show their def's default page; a
                        // per-cell page needs an explicit instance.
                        screen_source: None,
                        screen_size_m: None,
                    });
                    idx += 1;
                }
            }
        }
        // Every screen wall's cells, one ordinary screen per page (a page named twice refused;
        // `screen_wall_problems` says which).
        out.extend(screen_walls::expand(&self.screen_walls, &self.instances, &self.catalog).0);
        let mut again = Vec::new();
        for (place, zone) in &self.ship_part.centres {
            let centre = crate::ring_plots::centre_of(zone).1;
            let stands_here = |id: &str| {
                let camera = out.iter().find(|i| i.id == id);
                camera.is_some_and(|c| self.ship_part.centres.iter().any(|(p, z)| *p == c.zone && crate::ring_plots::centre_of(z).1 == centre))
            };
            for row in out.iter().filter(|i| i.zone == *place) {
                let camera = row.screen_source.as_deref().and_then(|s| s.strip_prefix("camera:")).filter(|id| stands_here(id));
                let screen_source = camera.map(|id| format!("camera:{id}{centre}")).or_else(|| row.screen_source.clone());
                again.push(MachineInstance { id: format!("{}{centre}", row.id), zone: zone.clone(), screen_source, ..row.clone() });
            }
        }
        out.extend(again);
        out
    }

    /// The placement palette grouped by category: an ordered list of (category, [(id, label)]).
    /// Categories sort alphabetically and items by label, for a stable footer-palette layout.
    /// Data-driven: the categories are whatever the catalog's `category` fields contain. (v0.527)
    pub fn palette_categories(&self) -> Vec<(String, Vec<(String, String)>)> {
        let mut by_cat: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
        for (id, def) in self.catalog.iter().filter(|(_, d)| !d.shared) {
            let label = if def.label.is_empty() { id.clone() } else { def.label.clone() };
            by_cat.entry(def.category.clone()).or_default().push((id.clone(), label));
        }
        for items in by_cat.values_mut() {
            items.sort_by(|a, b| a.1.cmp(&b.1));
        }
        by_cat.into_iter().collect()
    }

    /// Colour (sRGB 0..1, rgba) for a connection kind: the utility-colour LEGEND of the build
    /// editor (port gizmos, the connection inspector, the meters).
    ///
    /// Since 2026-10-04 this is the ship's marking scheme (ISO 14726, data/piping/marking_schemes.ron):
    /// the content's MAIN colour, the band Simplified pipe markings draw, so the legend says what
    /// the pipes' marker bands say. The v0.622 legend it replaces was a hand-picked set (amber
    /// power, violet data, red hot water) that clashed with every published scheme
    /// (docs/reference/findings/2026-10-04-pipe-marking-standards.md). An unmarked kind is neutral
    /// grey. These are sRGB values, and several (ISO 14726's black, brown, maroon) are too dark to
    /// read on a dark background: the 3D port gizmos take them linearised and outlined
    /// (`gizmo_colours`), and the editor panels show them as an outlined swatch beside theme text,
    /// never as a text colour (2026-10-04 review).
    pub fn connection_color(kind: &str) -> [f32; 4] {
        crate::pipe_marking::marking().main_colour_srgb01(kind).unwrap_or([0.6, 0.6, 0.6, 1.0])
    }

    /// The build editor's 3D port gizmo colours for a connection kind, in LINEAR light, which is
    /// what the renderer's material base colours and line colours are (2026-10-04 review: the
    /// gizmos took `connection_color`'s sRGB as if it were linear, so they were paler than the
    /// bands they stand for). `fill`, the node sphere, is the pipes' band colour. `outline`, the
    /// port's arrows and the drag line, is that colour too when it stands out against black, the
    /// darkest a room gets, at WCAG's 3:1 for graphics, else `light_outline` (a theme token,
    /// linear), so ISO 14726's black for waste or brown for fuel still shows.
    pub fn gizmo_colours(kind: &str, light_outline: [f32; 4]) -> GizmoColours {
        use crate::pipe_marking::contrast_ratio;
        use crate::pipe_materials::srgb_to_linear;
        let c = Self::connection_color(kind);
        let lin = |v: f32| srgb_to_linear((v * 255.0).round().clamp(0.0, 255.0) as u8);
        let fill = [lin(c[0]), lin(c[1]), lin(c[2]), 1.0];
        let outline = if contrast_ratio(fill, [0.0, 0.0, 0.0, 1.0]) >= 3.0 { fill } else { light_outline };
        GizmoColours { fill, outline }
    }

    /// Every placed machine's id -> its machine type (arrays expanded), for `line_content`.
    pub fn instance_types(&self) -> std::collections::HashMap<String, String> {
        self.all_instances().into_iter().map(|i| (i.id, i.machine)).collect()
    }

    /// What a line of connection `kind` leaving the machine `from_id` CARRIES: the content its
    /// marker bands name (2026-10-04, pipe marking review). The source machine type's
    /// `outlet_media` entry for `kind` when it has one (water leaving the purifier is
    /// `potable_water`, water leaving an air handler `condensate`), else `kind` itself, whose
    /// scheme row marks only its group. `types` is `instance_types()`; a conduit-node end
    /// ("node:...") or an unknown id carries its kind. Derived from the machine the line leaves,
    /// never from anything typed on the line, so the markers stay honest by construction.
    pub fn line_content<'a>(&'a self, types: &std::collections::HashMap<String, String>, from_id: &str, kind: &'a str) -> &'a str {
        types
            .get(from_id)
            .and_then(|t| self.catalog.get(t))
            .and_then(|d| d.outlet_media.get(kind))
            .map(String::as_str)
            .unwrap_or(kind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Which household machine file loads is the live save's start and household, looked up in
    /// data/homes/starts.ron, never a setting of the install (ship homes increment 6): a
    /// homestead's one household is home_cell.ron (2026-12-18), and the file it names loads. The start and household are given straight to `home_ron_path` since the
    /// crate split's rung 0 (the live save that names them is above the ship,
    /// `persistence::live_save::active_home_machines_path`, and the ship's tests may not reach up
    /// into it).
    ///
    /// Seen red 2026-10-12 with `home_ron_path` still reading AppConfig's `home_variant`: "a
    /// homestead for solo" failed (home.ron for home_solo.ron; that install's setting said Family).
    #[cfg(feature = "native")]
    #[test]
    fn the_household_file_comes_from_the_start() {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        // The homestead on a cell of the ring holds one person (2026-12-18); its file is
        // home_cell.ron, and a household it has no row for takes its first.
        for (start, household, file) in [("homestead", "solo", "home_cell.ron"), ("homestead", "family", "home_cell.ron")] {
            let path = home_ron_path(&data, start, household);
            assert_eq!(path, data.join("machines").join(file), "a {start} for {household}");
            assert!(MachineHome::load(&path).is_some(), "{} loads", path.display());
        }
    }

    /// The build editor's utility legend (`connection_color`: the port gizmos, the connection
    /// inspector, the meters) is the ship's marking scheme, so it says what the pipes' marker
    /// bands say (2026-10-04). Seen red with the v0.622 legend still in place: "power's legend is
    /// the scheme's simplified band: [0.95, 0.75, 0.15, 1.0]".
    #[test]
    fn connection_colour_is_the_ship_schemes_main_colour() {
        let reg = crate::pipe_marking::marking();
        let power = MachineHome::connection_color("power");
        assert_eq!(power, reg.main_colour_srgb01("power").unwrap(), "power's legend is the scheme's simplified band: {power:?}");
        for kind in ["water", "potable_water", "condensate", "hot_water", "air", "gas", "fuel", "data", "nutrient", "waste", "greywater"] {
            assert_eq!(MachineHome::connection_color(kind), reg.main_colour_srgb01(kind).unwrap(), "{kind}");
        }
        assert_eq!(MachineHome::connection_color("no_such_utility"), [0.6, 0.6, 0.6, 1.0], "unknown stays neutral grey");
        assert_eq!(MachineHome::connection_color("food"), [0.6, 0.6, 0.6, 1.0], "an unmarked content is neutral grey");
    }

    /// The 3D port gizmos draw the pipes' band colour in LINEAR light, as the bands do (the
    /// renderer's material and line colours are linear), and their arrows stay visible however
    /// dark that colour is: at least WCAG's 3:1 for graphics against black, the darkest a room
    /// gets (2026-10-04 review: ISO 14726's black for waste, compost and grey water went in as
    /// sRGB and drew a near-black node with near-black arrows).
    ///
    /// Seen red with the gizmos taking `connection_color` as it is: "`water`'s port node is its
    /// band colour in linear light: [0.09411765, 0.34509805, 0.72156864, 1.0], the band is
    /// [0.009134057, 0.09758736, 0.47932023, 1.0]".
    #[test]
    fn port_gizmos_draw_the_band_colour_in_linear_light_and_stay_visible() {
        use crate::pipe_marking::{contrast_ratio, marking};
        let ship = marking().default_scheme().expect("the ship's scheme");
        let light = [0.45, 0.45, 0.49, 1.0]; // the theme's secondary text, linearised
        let black = [0.0, 0.0, 0.0, 1.0];
        let mut dark = 0;
        for row in ship.contents.iter().filter(|r| !r.unmarked) {
            let g = MachineHome::gizmo_colours(&row.content, light);
            let band = ship.colour(&row.main).expect("its main colour").linear_rgba();
            assert_eq!(g.fill, band, "`{}`'s port node is its band colour in linear light: {:?}, the band is {:?}", row.content, g.fill, band);
            let c = contrast_ratio(g.outline, black);
            assert!(c >= 3.0, "`{}`'s port arrows show against a dark room: {c:.2}:1 ({:?})", row.content, g.outline);
            if contrast_ratio(band, black) < 3.0 {
                dark += 1;
                assert_eq!(g.outline, light, "`{}`'s band is too dark to outline itself: the light outline", row.content);
            } else {
                assert_eq!(g.outline, band, "`{}` outlines in its own band colour", row.content);
            }
        }
        assert!(dark >= 3, "sanity: ISO 14726's black and brown rows need the outline ({dark})");
        // An unmarked or unknown content is neutral grey, linearised, and visible.
        let food = MachineHome::gizmo_colours("food", light);
        assert!(contrast_ratio(food.outline, black) >= 3.0 && food.fill == food.outline, "{food:?}");
    }

    #[test]
    fn parses_the_shipped_home_layout() {
        // Locate data/machines/home.ron relative to the crate root.
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT"))
            .join("data")
            .join("machines")
            .join("home.ron");
        let home = MachineHome::load(&path).expect("home.ron should parse");
        assert!(!home.catalog.is_empty(), "catalog non-empty");
        assert!(!home.instances.is_empty(), "instances non-empty");
        assert!(!home.connections.is_empty(), "connections non-empty");
        // Every array references a known catalog type.
        for arr in &home.arrays {
            assert!(
                home.catalog.contains_key(&arr.machine),
                "array {} references unknown machine type {}",
                arr.id_prefix,
                arr.machine
            );
        }
        // Expanded instances = explicit + every array grid + every screen wall's cells (a refused
        // page makes none: `screen_wall_problems` is empty for the shipped file), all referencing
        // known types.
        let all = home.all_instances();
        assert!(home.screen_wall_problems().is_empty(), "{:?}", home.screen_wall_problems());
        let expected: usize = home.instances.len()
            + home.arrays.iter().map(|a| (a.rows * a.cols) as usize).sum::<usize>()
            + home.screen_walls.iter().map(|w| w.pages.len()).sum::<usize>();
        assert_eq!(all.len(), expected, "all_instances() should expand every array grid and screen wall");
        let mut seen_ids = std::collections::HashSet::new();
        for inst in &all {
            assert!(
                home.catalog.contains_key(&inst.machine),
                "instance {} references unknown machine type {}",
                inst.id,
                inst.machine
            );
            assert!(seen_ids.insert(inst.id.clone()), "duplicate instance id {}", inst.id);
        }
        // Every connection references a defined instance (explicit or array-expanded).
        for c in &home.connections {
            assert!(seen_ids.contains(c.from.as_str()), "connection from unknown {}", c.from);
            assert!(seen_ids.contains(c.to.as_str()), "connection to unknown {}", c.to);
        }
    }

    /// EVERY machine stands in the room it claims (2026-09-19, the home redesign).
    ///
    /// In zone mode an instance's `offset` x/z is an ABSOLUTE world position that the
    /// renderer merely CLAMPS into its zone, so a machine with the wrong coordinates does
    /// not fail loudly: it slides to the edge of the acre and sits there. `room` now
    /// carries the zone id of the room it belongs to, which makes the intent checkable, and
    /// this is the check. It is what turns "I measured every placement carefully" into
    /// "the build fails if I did not".
    ///
    /// PROVEN RED: move any instance's x or z outside its room's rect and this names the
    /// machine, where it is, and the rect it should be in.
    #[test]
    fn every_placed_machine_stands_inside_the_room_it_names() {
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
        let ship = crate::ship_structure::ShipStructure::load_and_assemble_shipped(&root.join("data"), None)
            .expect("the shipped ship assembles");
        // The shipped homestead with its household (the ring's, 2026-12-18), and the two-storey
        // homestead with the acre's two (`crate::test_homes`), each with its least count.
        let shipped = ship.home_design().expect("the home on its plot is a design");
        let homes = [(shipped, vec!["home_cell.ron"], 9, 20), (crate::test_homes::two_storey_homestead(), crate::test_homes::TWO_STOREY_HOUSEHOLDS.to_vec(), 20, 30)];
        for (design, files, least_rooms, least_machines) in homes {
        // Only the sub-zones INSIDE the home's box are rooms (the mothership's macro districts
        // moved to ship level in increment 1a; the filter stays as the guard). Room rects are
        // home-local and machine offsets are measured from the design's trunk (minimum-home rung
        // 1): the trunk added back, they compare directly wherever the plot is.
        let (tx, tz) = design.trunk;
        let body = &design.body;
        let rooms: std::collections::HashMap<&str, &crate::home_structure::Zone> = body
            .zones
            .iter()
            .filter(|z| z.origin.0 >= 0.0 && z.origin.2 >= 0.0 && z.origin.0 + z.size.0 <= body.width && z.origin.2 + z.size.2 <= body.depth)
            .map(|z| (z.id.as_str(), z))
            .collect();
        assert!(rooms.len() >= least_rooms, "the home is partitioned into rooms, got {}", rooms.len());

        for file in files {
            let home = MachineHome::load(&root.join("data").join("machines").join(file))
                .unwrap_or_else(|| panic!("{file} parses"));
            let mut checked = 0usize;
            for inst in home.all_instances() {
                if inst.zone != "home" {
                    continue; // another zone's machine (the Commons), not this acre's
                }
                let Some(z) = rooms.get(inst.room.as_str()) else {
                    panic!(
                        "{file}: machine '{}' names room '{}', which is not a room zone in data/homes/shipped/homestead.ron",
                        inst.id, inst.room
                    );
                };
                let (x, zz) = (inst.offset.0 + tx, inst.offset.2 + tz);
                assert!(
                    x >= z.origin.0
                        && x <= z.origin.0 + z.size.0
                        && zz >= z.origin.2
                        && zz <= z.origin.2 + z.size.2,
                    "{file}: machine '{}' ({}) at ({x}, {zz}) is outside '{}' [{}..{}] x [{}..{}]",
                    inst.id,
                    inst.machine,
                    inst.room,
                    z.origin.0,
                    z.origin.0 + z.size.0,
                    z.origin.2,
                    z.origin.2 + z.size.2
                );
                checked += 1;
            }
            assert!(checked > least_machines, "{file}: expected a furnished home, only checked {checked} machines");
        }
        }
    }

    /// EVERY AUTOMATIC MACHINE SAYS WHEN IT STOPS (2026-10-12, first-hour audit F7). A machine
    /// with an `auto_recipe` and no `auto_keep` runs until an input is gone, which is right only
    /// when its inputs have no other use worth keeping. The sawmill had none and sawed every
    /// stored log (leaving none for charcoal, a bed's fiber or a raft), and the vehicle assembler
    /// turned all the steel into rovers. So a machine with no limit must be listed here with
    /// the reason it may run until its inputs are gone.
    ///
    /// Red, with the sawmill's `auto_keep` taken out of home.ron: "home.ron: the automatic
    /// machine 'sawmill' (saw_planks) has no auto_keep and is not listed as one that may run
    /// until its inputs are gone".
    #[test]
    fn every_automatic_machine_says_when_it_stops() {
        const RUNS_UNTIL_INPUTS_ARE_GONE: &[(&str, &str)] = &[
            ("smelter", "iron ore has no other use, and iron is what the home works with"),
            ("refinery", "rock has no other use, and everything comes out of it together"),
            ("fuel_refinery", "crude oil has no other use than refining"),
            ("metal_printer", "it makes only what a person puts on its list"),
            ("plastic_printer", "it makes only what a person puts on its list"),
            ("ceramic_printer", "it makes only what a person puts on its list"),
            ("rolling_mill", "it makes only what a person puts on its list"),
            ("dock_printer", "it makes only what a person puts on its list"),
            ("recycler", "scrap has no other use, and a whole thing goes in only when a person asks"),
        ];
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
        let mut automatic = 0usize;
        for file in ["home.ron", "home_solo.ron"] {
            let home = MachineHome::load(&root.join("data").join("machines").join(file))
                .unwrap_or_else(|| panic!("{file} parses"));
            for (name, def) in &home.catalog {
                let Some(recipe) = def.auto_recipe.as_deref() else { continue };
                automatic += 1;
                if def.auto_keep.is_none() {
                    assert!(
                        RUNS_UNTIL_INPUTS_ARE_GONE.iter().any(|(m, _)| m == name),
                        "{file}: the automatic machine '{name}' ({recipe}) has no auto_keep and is not \
                         listed as one that may run until its inputs are gone"
                    );
                }
            }
        }
        assert!(automatic >= 6, "the shipped homes' automatic machines were read, got {automatic}");
    }

    /// save() round-trips: the seed home.ron, saved + reloaded, preserves catalog +
    /// instances + arrays + connections. This is what makes the construction editor's
    /// machine save (and the AI's edits) safe + loadable.
    #[test]
    fn save_round_trips_the_home_layout() {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT"))
            .join("data")
            .join("machines")
            .join("home.ron");
        let home = MachineHome::load(&path).expect("home.ron parses");
        let tmp = std::env::temp_dir().join(format!("humanity_home_roundtrip_{}.ron", std::process::id()));
        home.save(&tmp).expect("save");
        let back = MachineHome::load(&tmp).expect("reload saved home");
        assert_eq!(back.catalog.len(), home.catalog.len(), "catalog round-trips");
        assert_eq!(back.instances.len(), home.instances.len(), "instances round-trip");
        assert_eq!(back.arrays.len(), home.arrays.len(), "arrays round-trip");
        assert_eq!(back.connections.len(), home.connections.len(), "connections round-trip");
        // A specific instance keeps its room + machine + offset through the round-trip.
        let first = home.instances.first().expect("at least one instance");
        let found = back.instances.iter().find(|i| i.id == first.id).expect("instance by id");
        assert_eq!(found.room, first.room);
        assert_eq!(found.machine, first.machine);
        assert!((found.offset.0 - first.offset.0).abs() < 1e-6);
        // unique_instance_id avoids existing ids.
        let new_id = home.unique_instance_id("solar_panel");
        assert!(!home.instances.iter().any(|i| i.id == new_id), "id is unused: {new_id}");
        let _ = std::fs::remove_file(&tmp);
    }

    /// The construction editor's "Add machine" flow at the data level: push a new
    /// instance into a room, save, reload -- it persists with the right room + type.
    /// This is the player-can-place-a-machine capability (v0.519 home-design parity).
    #[test]
    fn added_machine_persists_to_room() {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT"))
            .join("data")
            .join("machines")
            .join("home.ron");
        let mut home = MachineHome::load(&path).expect("home.ron parses");
        let mtype = home.catalog.keys().next().expect("a catalog type").clone();
        let id = home.unique_instance_id(&mtype);
        home.instances.push(MachineInstance {
            id: id.clone(),
            machine: mtype.clone(),
            room: "garage".to_string(),
            offset: (0.0, 0.0, 0.0),
            rotation: 0.0,
            zone: "home".to_string(),
            screen_source: None,
            screen_size_m: None,
        });
        let tmp = std::env::temp_dir().join(format!("humanity_home_add_{}.ron", std::process::id()));
        home.save(&tmp).expect("save");
        let back = MachineHome::load(&tmp).expect("reload");
        let found = back.instances.iter().find(|i| i.id == id).expect("added machine persisted");
        assert_eq!(found.room, "garage");
        assert_eq!(found.machine, mtype);
        let _ = std::fs::remove_file(&tmp);
    }

    /// A minimal machine def for building synthetic test homes.
    fn test_def(shape: &str) -> MachineDef {
        MachineDef {
            shape: shape.to_string(),
            size: (1.0, 1.0, 1.0),
            color: (0.5, 0.5, 0.5),
            label: String::new(),
            category: "Machines".to_string(),
            stats: Vec::new(),
            power: None,
            ports: Vec::new(),
            storage: Vec::new(),
            outlet_media: BTreeMap::new(),
            circulates_lpm: 0.0,
            auto_recipe: None,
            irrigates: false,
            household_use: false,
            shared: false,
            auto_keep: None,
            lights_crops: false,
            pollinates_crops: false,
            ventilation_m3_h: 0.0,
            co2_setpoint_ppm: 0.0,
            humidifies_l_h: 0.0,
            dehumidifies_m3_h: 0.0,
            scrubs_co2_kg_day: 0.0,
            heats_w: 0.0,
            heat_setpoint_c: 0.0,
            heat_setpoint_range_c: None,
            heat_cop: Vec::new(),
            burns_fuel: None,
            level_gauge: false,
            container_type: None,
            provides: None,
            works_as: Vec::new(),
            anchors: Vec::new(),
            model: None,
            finer_model: None,
            finer_yaw: 0.0,
            model_yaw: 0.0,
            clears_skirting: false,
            screen: None,
            camera: None,
            camera_px: CAMERA_PX_DEFAULT,
            mirror: None,
        }
    }

    /// v0.522 fix E: unique_instance_id must avoid array-expanded ids, not just explicit
    /// instances -- otherwise "Add solar_panel" could mint "solar_panel_0", colliding with an
    /// array whose id_prefix is "solar_panel" (silently mis-routing connections at load).
    #[test]
    fn unique_id_avoids_array_expanded_cells() {
        let mut catalog = BTreeMap::new();
        catalog.insert("solar_panel".to_string(), test_def("box"));
        let home = MachineHome {
            ship_machines: None,
            ship_part: Default::default(),
            overrides: Default::default(),
            catalog,
            instances: Vec::new(),
            arrays: vec![MachineArray {
                machine: "solar_panel".to_string(),
                room: "garage".to_string(),
                origin: (0.0, 0.0, 0.0),
                rows: 2,
                cols: 2, // expands to solar_panel_0..solar_panel_3
                spacing: (1.0, 1.0),
                id_prefix: "solar_panel".to_string(),
                rotation: 0.0,
                zone: "home".to_string(),
            }],
            connections: Vec::new(),
            loops: Vec::new(),
            conduit_nodes: Vec::new(),
            conduit_edges: Vec::new(),
            screen_walls: Vec::new(),
            grown: Default::default(),
            paid: Default::default(),
};
        let id = home.unique_instance_id("solar_panel");
        // The four array cells occupy _0.._3, so the next free id must be _4 (not _0).
        let taken: std::collections::HashSet<String> =
            home.all_instances().into_iter().map(|i| i.id).collect();
        assert!(!taken.contains(&id), "generated id {id} collides with an array cell");
        assert_eq!(id, "solar_panel_4");
    }

    /// v0.522 fix B: removing an instance also prunes connections that touched it, so home.ron
    /// never accumulates dangling connections pointing at a deleted machine.
    #[test]
    fn remove_instance_prunes_connections() {
        let mut catalog = BTreeMap::new();
        catalog.insert("pump".to_string(), test_def("box"));
        let inst = |id: &str| MachineInstance {
            id: id.to_string(),
            machine: "pump".to_string(),
            room: "garage".to_string(),
            offset: (0.0, 0.0, 0.0),
            rotation: 0.0,
            zone: "home".to_string(),
            screen_source: None,
            screen_size_m: None,
        };
        let conn = |from: &str, to: &str| MachineConnection {
            from: from.to_string(),
            to: to.to_string(),
            kind: "water".to_string(),
            spec: None,
            under_floor: false,
        };
        let mut home = MachineHome {
            ship_machines: None,
            ship_part: Default::default(),
            overrides: Default::default(),
            catalog,
            instances: vec![inst("a"), inst("b"), inst("c")],
            arrays: Vec::new(),
            connections: vec![conn("a", "b"), conn("b", "c"), conn("c", "a")],
            loops: Vec::new(),
            conduit_nodes: Vec::new(),
            conduit_edges: Vec::new(),
            screen_walls: Vec::new(),
            grown: Default::default(),
            paid: Default::default(),
};
        home.remove_instance("b");
        assert!(!home.instances.iter().any(|i| i.id == "b"), "instance b removed");
        // a->b and b->c referenced b and must be gone; c->a survives.
        assert_eq!(home.connections.len(), 1, "two connections touching b pruned");
        assert_eq!((&home.connections[0].from, &home.connections[0].to), (&"c".to_string(), &"a".to_string()));
    }

    /// v0.522 fix A: deleting a room drops its machines (instances + arrays) and prunes any now-
    /// dangling connections, so they never become orphaned (invisible + un-removable) dead data.
    #[test]
    fn remove_room_drops_machines_and_prunes_connections() {
        let mut catalog = BTreeMap::new();
        catalog.insert("box".to_string(), test_def("box"));
        let inst = |id: &str, room: &str| MachineInstance {
            id: id.to_string(),
            machine: "box".to_string(),
            room: room.to_string(),
            offset: (0.0, 0.0, 0.0),
            rotation: 0.0,
            zone: "home".to_string(),
            screen_source: None,
            screen_size_m: None,
        };
        let mut home = MachineHome {
            ship_machines: None,
            ship_part: Default::default(),
            overrides: Default::default(),
            catalog,
            instances: vec![inst("g1", "garden"), inst("g2", "garden"), inst("k1", "kitchen")],
            arrays: vec![MachineArray {
                machine: "box".to_string(),
                room: "garden".to_string(),
                origin: (0.0, 0.0, 0.0),
                rows: 1,
                cols: 1,
                spacing: (1.0, 1.0),
                id_prefix: "gtower".to_string(),
                rotation: 0.0,
                zone: "home".to_string(),
            }],
            // g1->k1 spans rooms; deleting garden removes g1 so this connection must go.
            connections: vec![MachineConnection {
                from: "g1".to_string(),
                to: "k1".to_string(),
                kind: "power".to_string(),
                spec: None,
                under_floor: false,
            }],
            loops: Vec::new(),
            conduit_nodes: Vec::new(),
            conduit_edges: Vec::new(),
            screen_walls: Vec::new(),
            grown: Default::default(),
            paid: Default::default(),
};
        let changed = home.remove_room("garden");
        assert!(changed, "remove_room reports it removed something");
        assert_eq!(home.instances.len(), 1, "only the kitchen instance survives");
        assert_eq!(home.instances[0].id, "k1");
        assert!(home.arrays.is_empty(), "the garden array is dropped");
        assert!(home.connections.is_empty(), "the cross-room connection is pruned");
        // A second delete of a room with nothing in it reports no change.
        assert!(!home.remove_room("garden"), "deleting an empty/absent room is a no-op");
    }

    /// v0.523 Stage 2: add_connection only ever produces valid wiring (no self-loop, no unknown
    /// endpoint, no duplicate), and remove_connection drops by index.
    #[test]
    fn connection_add_validates_and_remove_by_index() {
        let mut catalog = BTreeMap::new();
        catalog.insert("box".to_string(), test_def("box"));
        let inst = |id: &str| MachineInstance {
            id: id.to_string(),
            machine: "box".to_string(),
            room: "garage".to_string(),
            offset: (0.0, 0.0, 0.0),
            rotation: 0.0,
            zone: "home".to_string(),
            screen_source: None,
            screen_size_m: None,
        };
        let mut home = MachineHome {
            ship_machines: None,
            ship_part: Default::default(),
            overrides: Default::default(),
            catalog,
            instances: vec![inst("a"), inst("b")],
            arrays: Vec::new(),
            connections: Vec::new(),
            loops: Vec::new(),
            conduit_nodes: Vec::new(),
            conduit_edges: Vec::new(),
            screen_walls: Vec::new(),
            grown: Default::default(),
            paid: Default::default(),
};
        assert!(home.add_connection("a", "b", "power"), "valid connection added");
        assert!(!home.add_connection("a", "b", "power"), "exact duplicate refused");
        assert!(!home.add_connection("a", "a", "power"), "self-loop refused");
        assert!(!home.add_connection("a", "ghost", "power"), "unknown endpoint refused");
        assert!(!home.add_connection("", "b", "power"), "empty endpoint refused");
        assert_eq!(home.connections.len(), 1, "only the one valid connection exists");
        assert!(!home.remove_connection(9), "out-of-range index is a no-op");
        assert!(home.remove_connection(0), "in-range index removes");
        assert!(home.connections.is_empty(), "connection removed");
    }

    /// v0.625: detach_array_member explodes an array into direct instances (so a single array cell
    /// becomes movable) keeping the EXACT ids + positions all_instances() generated, and is a no-op
    /// for a direct instance or an unknown id.
    #[test]
    fn detach_array_member_explodes_into_movable_instances() {
        let mut catalog = BTreeMap::new();
        catalog.insert("box".to_string(), test_def("box"));
        let mut home = MachineHome {
            ship_machines: None,
            ship_part: Default::default(),
            overrides: Default::default(),
            catalog,
            instances: vec![MachineInstance { id: "solo".into(), machine: "box".into(), room: "garden".into(), offset: (1.0, 0.0, 2.0), rotation: 0.0, zone: "home".into(), screen_source: None, screen_size_m: None }],
            arrays: vec![MachineArray {
                machine: "box".to_string(),
                room: "garden".to_string(),
                origin: (10.0, 0.0, 20.0),
                rows: 2,
                cols: 3, // 6 cells: tray_0..tray_5
                spacing: (1.5, 2.0),
                id_prefix: "tray".to_string(),
                rotation: 0.0,
                zone: "home".to_string(),
            }],
            connections: Vec::new(),
            loops: Vec::new(),
            conduit_nodes: Vec::new(),
            conduit_edges: Vec::new(),
            screen_walls: Vec::new(),
            grown: Default::default(),
            paid: Default::default(),
};
        // A direct instance is already movable -> no-op.
        assert!(!home.detach_array_member("solo"), "a direct instance does not detach");
        // An unknown id -> no-op.
        assert!(!home.detach_array_member("ghost"), "an unknown id does not detach");
        // The world position of tray_4 BEFORE detaching (from all_instances).
        let before = home.all_instances().into_iter().find(|i| i.id == "tray_4").unwrap().offset;
        // Detach an array cell -> the whole array explodes into instances.
        assert!(home.detach_array_member("tray_4"), "an array cell detaches");
        assert!(home.arrays.is_empty(), "the array is consumed into instances");
        assert_eq!(home.instances.len(), 1 + 6, "solo + the 6 exploded cells");
        // tray_4 is now a DIRECT instance at the IDENTICAL position (nothing jumps).
        let after = home.instances.iter().find(|i| i.id == "tray_4").expect("tray_4 is now a direct instance");
        assert_eq!(after.offset, before, "the detached cell keeps its exact world position");
        // It is now movable (the editor would write a new offset here).
        // A second detach of the same id is a no-op (it's a direct instance now).
        assert!(!home.detach_array_member("tray_4"), "already-direct cell does not re-detach");
    }

    /// v0.626: remove_connection_between drops a wire by its endpoints in either direction (the
    /// viewport "click a pipe -> Remove" gizmo), and is a no-op for an absent pair.
    #[test]
    fn remove_connection_between_drops_either_direction() {
        let mut catalog = BTreeMap::new();
        catalog.insert("box".to_string(), test_def("box"));
        let inst = |id: &str| MachineInstance { id: id.into(), machine: "box".into(), room: "g".into(), offset: (0.0, 0.0, 0.0), rotation: 0.0, zone: "home".into(), screen_source: None, screen_size_m: None };
        let mut home = MachineHome {
            ship_machines: None,
            ship_part: Default::default(),
            overrides: Default::default(),
            catalog,
            instances: vec![inst("a"), inst("b"), inst("c")],
            arrays: Vec::new(),
            connections: Vec::new(),
            loops: Vec::new(),
            conduit_nodes: Vec::new(),
            conduit_edges: Vec::new(),
            screen_walls: Vec::new(),
            grown: Default::default(),
            paid: Default::default(),
};
        assert!(home.add_connection("a", "b", "power"));
        assert!(home.add_connection("b", "c", "water"));
        // Remove a->b by the REVERSED endpoints -> still found.
        assert!(home.remove_connection_between("b", "a"), "either-direction match removes");
        assert_eq!(home.connections.len(), 1, "only b->c remains");
        assert_eq!(home.connections[0].from, "b");
        // An absent pair is a no-op.
        assert!(!home.remove_connection_between("a", "c"), "absent pair is a no-op");
        assert!(home.remove_connection_between("c", "b"), "the forward-or-reverse remaining wire removes");
        assert!(home.connections.is_empty());
    }

    /// v0.632: a conduit node defaults to tier 0 (main) + not a grid tie; both edits survive a RON
    /// round-trip (the trunk hierarchy + service-entrance markers persist with the home).
    #[test]
    fn conduit_node_tier_and_grid_tie_round_trip() {
        let mut catalog = BTreeMap::new();
        catalog.insert("box".to_string(), test_def("box"));
        let mut home = MachineHome {
            ship_machines: None,
            ship_part: Default::default(),
            overrides: Default::default(),
            catalog,
            instances: Vec::new(),
            arrays: Vec::new(),
            connections: Vec::new(),
            loops: Vec::new(),
            conduit_nodes: Vec::new(),
            conduit_edges: Vec::new(),
            screen_walls: Vec::new(),
            grown: Default::default(),
            paid: Default::default(),
};
        let id = home.add_conduit_node((1.0, 0.5, 2.0), "power");
        {
            let n = home.conduit_nodes.iter().find(|n| n.id == id).unwrap();
            assert_eq!(n.tier, 0, "a new node defaults to the main tier");
            assert!(!n.grid_tie, "a new node is not a grid tie");
        }
        {
            let n = home.conduit_nodes.iter_mut().find(|n| n.id == id).unwrap();
            n.tier = 2;
            n.grid_tie = true;
        }
        let ron = ron::ser::to_string(&home).expect("serialize");
        let back: MachineHome = ron::from_str(&ron).expect("deserialize");
        let n = back.conduit_nodes.iter().find(|n| n.id == id).unwrap();
        assert_eq!(n.tier, 2, "tier survives the round-trip");
        assert!(n.grid_tie, "grid_tie survives the round-trip");
    }

    /// v0.633: a machine's yaw rotation round-trips through RON AND is carried into its placement (so the
    /// renderer can orient the mesh). A new instance with no `rotation` in the RON defaults to 0.
    #[test]
    fn machine_rotation_round_trips_and_placements_carry_it() {
        let mut catalog = BTreeMap::new();
        catalog.insert("box".to_string(), test_def("box"));
        let mut home = MachineHome {
            ship_machines: None,
            ship_part: Default::default(),
            overrides: Default::default(),
            catalog,
            instances: vec![MachineInstance { id: "m1".into(), machine: "box".into(), room: "g".into(), offset: (1.0, 0.0, 2.0), rotation: 90.0, zone: "home".into(), screen_source: None, screen_size_m: None }],
            arrays: Vec::new(),
            connections: Vec::new(),
            loops: Vec::new(),
            conduit_nodes: Vec::new(),
            conduit_edges: Vec::new(),
            screen_walls: Vec::new(),
            grown: Default::default(),
            paid: Default::default(),
};
        // placements (box mode) carry the yaw through to the renderer.
        let placed = home.placements(&std::collections::HashMap::new(), Some(&one_zone(20.0, 20.0, 4.0)));
        let m = placed.iter().find(|p| p.id == "m1").expect("m1 placed");
        assert_eq!(m.rotation, 90.0, "placement carries the instance rotation");
        // RON round-trip preserves it.
        let ron = ron::ser::to_string(&home).expect("serialize");
        let back: MachineHome = ron::from_str(&ron).expect("deserialize");
        assert_eq!(back.instances[0].rotation, 90.0, "rotation survives the round-trip");
        // An array-expanded cell defaults to 0 yaw.
        home.arrays.push(MachineArray { machine: "box".into(), room: "g".into(), origin: (5.0, 0.0, 5.0), rows: 1, cols: 1, spacing: (1.0, 1.0), id_prefix: "cell".into(), rotation: 0.0, zone: "home".into() });
        let cell = home.all_instances().into_iter().find(|i| i.id == "cell_0").expect("cell exists");
        assert_eq!(cell.rotation, 0.0, "an array cell defaults to 0 yaw");
    }

    /// A machine def carrying a specific electrical role, for buildability tests.
    fn def_with_power(power: Option<MachinePower>) -> MachineDef {
        MachineDef { power, ..test_def("box") }
    }

    /// v0.524 Stage 3: a load with no panel/generator fails the "Power source" check.
    #[test]
    fn buildability_flags_load_without_a_source() {
        let mut catalog = BTreeMap::new();
        catalog.insert("load".to_string(), def_with_power(Some(MachinePower::Consumer { watts: 100.0, priority: 1, idle_watts: None, average_watts: None })));
        let home = MachineHome {
            ship_machines: None,
            ship_part: Default::default(),
            overrides: Default::default(),
            catalog,
            instances: vec![MachineInstance { id: "l1".into(), machine: "load".into(), room: "garage".into(), offset: (0.0, 0.0, 0.0), rotation: 0.0, zone: "home".into(), screen_source: None, screen_size_m: None }],
            arrays: Vec::new(),
            connections: Vec::new(),
            loops: Vec::new(),
            conduit_nodes: Vec::new(),
            conduit_edges: Vec::new(),
            screen_walls: Vec::new(),
            grown: Default::default(),
            paid: Default::default(),
};
        let report = home.buildability_report(4.5, MeterBasis::default());
        assert_eq!(report.worst(), CheckStatus::Fail);
        assert!(report.checks.iter().any(|c| c.name == "Power source" && c.status == CheckStatus::Fail));
    }

    /// v0.630 grid S2: utility_meters reports per-utility daily generation vs demand + a self-sufficiency
    /// fraction, non-punitively. A 1000 W panel + a 100 W load: 4.5 kWh/day made vs 2.4 used -> self-suff.
    #[test]
    fn utility_meters_report_generation_demand_and_self_sufficiency() {
        let mut catalog = BTreeMap::new();
        catalog.insert("panel".to_string(), def_with_power(Some(MachinePower::Solar { peak_watts: 1000.0, average_watts: None })));
        catalog.insert("load".to_string(), def_with_power(Some(MachinePower::Consumer { watts: 100.0, priority: 1, idle_watts: None, average_watts: None })));
        let inst = |id: &str, m: &str| MachineInstance { id: id.into(), machine: m.into(), room: "g".into(), offset: (0.0, 0.0, 0.0), rotation: 0.0, zone: "home".into(), screen_source: None, screen_size_m: None };
        let home = MachineHome {
            ship_machines: None,
            ship_part: Default::default(),
            overrides: Default::default(),
            catalog,
            instances: vec![inst("r0-32-0", "panel"), inst("l1", "load")],
            arrays: Vec::new(),
            connections: Vec::new(),
            loops: Vec::new(),
            conduit_nodes: Vec::new(),
            conduit_edges: Vec::new(),
            screen_walls: Vec::new(),
            grown: Default::default(),
            paid: Default::default(),
};
        let meters = home.utility_meters(4.5, MeterBasis::default());
        let power = meters.iter().find(|m| m.utility == "power").expect("a power meter exists");
        // gen = 1000 W * 4.5 h / 1000 = 4.5 kWh/day; demand = 100 W * 24 h / 1000 = 2.4 kWh/day.
        assert!((power.generation - 4.5).abs() < 1e-3, "gen {}", power.generation);
        assert!((power.demand - 2.4).abs() < 1e-3, "demand {}", power.demand);
        assert!((power.self_sufficiency - 1.0).abs() < 1e-6, "generation covers demand -> 100% self-sufficient");
        assert!(power.summary.contains("self-sufficient"), "summary frames it non-punitively: {}", power.summary);
        // A pure consumer with no generation reports partial self-sufficiency, never a penalty.
        let m = make_utility_meter("power", 1.0, 4.0, "kWh/day");
        assert!((m.self_sufficiency - 0.25).abs() < 1e-6);
        assert!(m.summary.contains("imported"), "{}", m.summary);
    }

    /// The static meters charge what the machines really draw (2026-09-27): a ship life support
    /// machine nothing in the Station-supplied mode and its measured `average_watts` in the
    /// Realistic one, a work station its idle draw (its working draw named in the summary, not
    /// charged for the day), a grow light its timer's hours, anything else its full draw. And on
    /// the shipped family home, the two modes differ by exactly its seven air handlers' measured
    /// average. Seen red by charging every consumer its full electrical load for 24 h again (the
    /// old meter: an air handler read 7.8 kWh a day in either mode, the stove 28.8).
    #[test]
    fn the_static_meters_charge_what_the_machines_draw() {
        let mut catalog = BTreeMap::new();
        catalog.insert("panel".to_string(), def_with_power(Some(MachinePower::Solar { peak_watts: 1000.0, average_watts: None })));
        let mut handler = def_with_power(Some(MachinePower::Consumer { watts: 325.0, priority: 2, idle_watts: None, average_watts: Some(200.0) }));
        handler.dehumidifies_m3_h = 1842.0;
        catalog.insert("air_handler".to_string(), handler);
        catalog.insert("stove".to_string(), def_with_power(Some(MachinePower::Consumer { watts: 1200.0, priority: 2, idle_watts: Some(0.0), average_watts: None })));
        catalog.insert("grow_light".to_string(), def_with_power(Some(MachinePower::Consumer { watts: 100.0, priority: 5, idle_watts: None, average_watts: None })));
        catalog.insert("load".to_string(), def_with_power(Some(MachinePower::Consumer { watts: 100.0, priority: 1, idle_watts: None, average_watts: None })));
        let inst = |id: &str, m: &str| MachineInstance { id: id.into(), machine: m.into(), room: "g".into(), offset: (0.0, 0.0, 0.0), rotation: 0.0, zone: "home".into(), screen_source: None, screen_size_m: None };
        let home = MachineHome {
            ship_machines: None,
            ship_part: Default::default(),
            overrides: Default::default(),
            catalog,
            instances: vec![inst("r0-32-0", "panel"), inst("a1", "air_handler"), inst("s1", "stove"), inst("g1", "grow_light"), inst("l1", "load")],
            arrays: Vec::new(),
            connections: Vec::new(),
            loops: Vec::new(),
            conduit_nodes: Vec::new(),
            conduit_edges: Vec::new(),
            screen_walls: Vec::new(),
            grown: Default::default(),
            paid: Default::default(),
        };
        let power = |basis: MeterBasis| home.utility_meters(4.5, basis).into_iter().find(|m| m.utility == "power").unwrap();
        let (station, realistic) = (power(MeterBasis { life_support_on_grid: false, recorded: None }), power(MeterBasis { life_support_on_grid: true, recorded: None }));
        // Station-supplied: the handler 0, the idle stove 0, the light 100 W x 6 h, the load 100 W x 24 h.
        assert!((station.demand - 3.0).abs() < 1e-3, "station {}", station.demand);
        // Realistic: plus the handler's 200 W average for the day.
        assert!((realistic.demand - 7.8).abs() < 1e-3, "realistic {}", realistic.demand);
        assert!(station.summary.contains("1.2 kW more while a craft runs"), "{}", station.summary);
        let report = home.buildability_report(4.5, MeterBasis { life_support_on_grid: true, recorded: None });
        assert!(report.checks.iter().any(|c| c.name == "Energy balance" && c.detail.contains("< 7.8 consumed")), "{:?}", report.checks);

        // The shipped family home: the modes differ by its air handlers' measured average.
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("machines").join("home.ron");
        let family = MachineHome::load(&path).expect("home.ron parses");
        let kwh = |basis: MeterBasis| family.utility_meters(4.5, basis).into_iter().find(|m| m.utility == "power").unwrap().demand;
        let (s, r) = (kwh(MeterBasis { life_support_on_grid: false, recorded: None }), kwh(MeterBasis { life_support_on_grid: true, recorded: None }));
        let Some(MachinePower::Consumer { average_watts: Some(avg), .. }) = family.catalog["air_handler"].power else { panic!("an average") };
        let handlers = family.all_instances().iter().filter(|i| i.machine == "air_handler").count() as f32;
        let old: f32 = family
            .all_instances()
            .iter()
            .filter_map(|i| family.catalog.get(&i.machine))
            .filter(|d| !matches!(d.power, Some(MachinePower::Battery { .. })))
            .map(|d| d.electrical_load_watts())
            .sum::<f32>()
            * 24.0
            / 1000.0;
        println!("family home: {s:.1} kWh/day Station-supplied, {r:.1} Realistic; the old nameplate meter {old:.1}");
        // What the Station-supplied figure is made of, largest first.
        let mut by_type: BTreeMap<String, (usize, f32)> = BTreeMap::new();
        for i in family.all_instances() {
            if let Some(d) = family.catalog.get(&i.machine) {
                let e = by_type.entry(i.machine.clone()).or_insert((0, 0.0));
                e.0 += 1;
                e.1 += d.average_load_watts(MeterBasis::default(), is_grow_light(&i.machine)) * 24.0 / 1000.0;
            }
        }
        let mut rows: Vec<_> = by_type.into_iter().filter(|(_, (_, k))| *k > 0.0).collect();
        rows.sort_by(|a, b| b.1 .1.total_cmp(&a.1 .1));
        for (id, (n, k)) in rows.iter().take(12) {
            println!("  {id}: {n} placed, {k:.1} kWh/day");
        }
        assert!((r - s - handlers * avg * 24.0 / 1000.0).abs() < 0.01, "{r} - {s} is the {handlers} handlers' {avg} W");
    }

    /// The household machines charge the meter their real daily energy (2026-09-27), and each
    /// home's Energy loop says what the meter says. Before, the family water heater charged its
    /// 2 kW element for 24 hours (48.0 kWh a day), the washer its 500 W (12.0) and the 33 towers
    /// their 15 W ports (11.9), and the freezer charged nothing. Now: water heating, the washer's
    /// motor and the freezer are EIA's 2020 RECS averages for a household of the home's size
    /// (Tables CE5.3a and CE5.3b, kWh a year per household using the end use), and a tower's
    /// pump is its maker's rating on the maker's indoor timer
    /// (Tower Garden: 48 W or 35 W, 5 minutes on in every 50). The sources are quoted beside each
    /// machine in data/machines/*.ron. The electrical sim has no thermostat or wash-cycle model,
    /// so the water heater's and washer's runtime draw (`watts`) must be the same average, or
    /// the game drains the batteries at the nameplate while the meter says otherwise.
    ///
    /// Also since 2026-09-27: each fish tank's air pump (it had a 50 W stat and no power) is a
    /// HIBLOW HP-20, 17 W for 20 L of air a minute, inside FAO 589's 5 to 8 L a minute for each
    /// cubic metre of the tank's water; the Energy loop's supply is the meter's generation (what
    /// the home makes on its own, `the_power_sources_make_their_sourced_daily_energy`), and its
    /// `closes` is judged against that; and data/towers/aeroponic_configs.ron's pump timers say
    /// the indoor setting the pumps are charged on (they suggested "15 min on / 15 off").
    ///
    /// Seen red: home.ron's water heater `average_watts` removed (the meter read its 2 kW port,
    /// 48.0 kWh a day); the variety tower's port put back to 15 W (the tower check named it); the
    /// family Energy loop's Station-supplied figure left at the old 15.8 (the loop check named
    /// it against the meter's figure); home_solo.ron's fish tank without its power (charged 0 W);
    /// the family loop's supply left at 15.1 (against the meter's 10.98); the variety tower's
    /// timer note put back to "15 min on / 15 off"; and the Buildability energy balance counting
    /// only the machines with a power role again (it charged the family 18.3 kWh a day against
    /// the Usage meter's 24.0, leaving out the towers' pumps and the freezer).
    #[test]
    fn the_household_machines_charge_their_sourced_daily_energy() {
        // EIA RECS 2020 Table CE5.3a, kWh a year per household using the end use.
        const WATER_HEATING_KWH_YR: [(usize, f32); 2] = [(1, 1427.0), (3, 3482.0)];
        const CLOTHES_WASHER_KWH_YR: [(usize, f32); 2] = [(1, 46.0), (3, 77.0)];
        // And Table CE5.3b, separate freezers (the freezer had no power data at all).
        const FREEZER_KWH_YR: [(usize, f32); 2] = [(1, 539.0), (3, 559.0)];
        // Tower Garden pumps (W) and the maker's indoor timer, "5 min on, 45 min off".
        const PUMPS: [(&str, f32); 2] = [("aeroponic_tower_nutrition", 48.0), ("aeroponic_tower_apothecary", 35.0)];
        const INDOOR_DUTY: f32 = 5.0 / 50.0;
        // The fish tank's air pump: HIBLOW HP-20, "Power Consumption W 17", 20 L/min at 9.8 kPa;
        // FAO 589: "5–8 litres of air per minute for each cubic metre of water".
        const HP20_W: f32 = 17.0;
        const HP20_L_MIN: f32 = 20.0;
        const FAO_L_MIN_PER_M3: (f32, f32) = (5.0, 8.0);
        let per_year = |kwh: f32| kwh * 1000.0 / 8760.0;
        let recs = |table: &[(usize, f32)], people: usize| table.iter().find(|(n, _)| *n == people).map(|(_, k)| per_year(*k)).unwrap();
        // The figure the loop text states just before `tail` ("~21.2 kWh/day Station-supplied").
        let stated = |text: &str, tail: &str| -> f32 {
            let end = text.find(tail).unwrap_or_else(|| panic!("the Energy loop's demand has no `{tail}`: {text}"));
            let start = text[..end].rfind('~').expect("a ~figure before it");
            text[start + 1..end].trim().parse::<f32>().unwrap_or_else(|e| panic!("`{}`: {e}", &text[start + 1..end]))
        };
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let root = data.join("machines");
        for (file, people) in [("home.ron", 3usize), ("home_solo.ron", 1usize)] {
            let home = MachineHome::load(&root.join(file)).unwrap_or_else(|| panic!("{file} parses"));
            let charged = |id: &str| home.catalog[id].average_load_watts(MeterBasis::default(), false);
            let runtime = |id: &str| match home.catalog[id].power {
                Some(MachinePower::Consumer { watts, .. }) => watts,
                _ => panic!("{file}: {id} is a Consumer"),
            };
            for (id, want) in [("water_heater", recs(&WATER_HEATING_KWH_YR, people)), ("washer", recs(&CLOTHES_WASHER_KWH_YR, people))] {
                assert!((charged(id) - want).abs() < 0.1, "{file}: the meter charges {id} {} W, RECS gives {want:.2} W for {people}", charged(id));
                assert!((runtime(id) - want).abs() < 0.1, "{file}: {id} draws {} W in play, its daily average is {want:.2} W", runtime(id));
            }
            let freezer = recs(&FREEZER_KWH_YR, people);
            assert!((charged("freezer") - freezer).abs() < 0.1, "{file}: the meter charges the freezer {} W, RECS gives {freezer:.2} W for {people}", charged("freezer"));
            for (id, pump) in PUMPS {
                assert!((charged(id) - pump * INDOOR_DUTY).abs() < 1e-3, "{file}: the meter charges {id} {} W; its {pump} W pump on the indoor timer averages {}", charged(id), pump * INDOOR_DUTY);
            }
            // The fish tank's air pump, all day, sized to FAO's rate for the tank's water.
            let tank = &home.catalog["aquaponic_tank"];
            let m3 = tank.size.0 * tank.size.1 * tank.size.2;
            assert!(
                HP20_L_MIN >= FAO_L_MIN_PER_M3.0 * m3 && HP20_L_MIN <= FAO_L_MIN_PER_M3.1 * m3 + 0.5,
                "{file}: {HP20_L_MIN} L/min of air for a {m3} m3 tank, FAO asks {} to {}",
                FAO_L_MIN_PER_M3.0 * m3,
                FAO_L_MIN_PER_M3.1 * m3
            );
            assert!((charged("aquaponic_tank") - HP20_W).abs() < 1e-3, "{file}: the meter charges the fish tank {} W; its air pump draws {HP20_W} W all day", charged("aquaponic_tank"));
            assert!((runtime("aquaponic_tank") - HP20_W).abs() < 1e-3, "{file}: the fish tank's air pump draws {} W in play", runtime("aquaponic_tank"));

            // The Energy loop states the meter's figures, and whether the demand closes against
            // what the home makes on its own.
            let power = |basis: MeterBasis| home.utility_meters(4.5, basis).into_iter().find(|m| m.utility == "power").expect("a power meter");
            let (station, realistic) = (power(MeterBasis { life_support_on_grid: false, recorded: None }).demand, power(MeterBasis { life_support_on_grid: true, recorded: None }).demand);
            let made = power(MeterBasis::default()).generation;
            let energy = home.loops.iter().find(|l| l.name == "Energy").expect("an Energy loop");
            let (said_station, said_realistic) = (stated(&energy.demand, " kWh/day Station-supplied"), stated(&energy.demand, " kWh/day in the Realistic mode"));
            let supply = stated(&energy.supply, " kWh/day:");
            println!("{file}: meter {station:.3} kWh/day Station-supplied, {realistic:.3} Realistic, made {made:.3}; the loop says {said_station} and {said_realistic} against {supply}");
            if let Some(m) = home.utility_meters(4.5, MeterBasis::default()).into_iter().find(|m| m.utility == "power") {
                println!("  summary: {}", m.summary);
            }
            if let Some(m) = home.utility_meters(4.5, MeterBasis { life_support_on_grid: true, recorded: None }).into_iter().find(|m| m.utility == "power") {
                println!("  Realistic summary: {}", m.summary);
            }
            for c in home.buildability_report(4.5, MeterBasis::default()).checks.iter().chain(home.buildability_report(4.5, MeterBasis { life_support_on_grid: true, recorded: None }).checks.iter()) {
                if c.name == "Energy balance" || c.name == "Power source" {
                    println!("  {}: {:?} {}", c.name, c.status, c.detail);
                }
            }
            let mut by_type: BTreeMap<String, (usize, f32)> = BTreeMap::new();
            for i in home.all_instances() {
                if let Some(d) = home.catalog.get(&i.machine) {
                    let e = by_type.entry(i.machine.clone()).or_insert((0, 0.0));
                    e.0 += 1;
                    e.1 += d.average_load_watts(MeterBasis::default(), is_grow_light(&i.machine)) * 24.0 / 1000.0;
                }
            }
            let mut rows: Vec<_> = by_type.into_iter().filter(|(_, (_, k))| *k > 0.0).collect();
            rows.sort_by(|a, b| b.1 .1.total_cmp(&a.1 .1));
            for (id, (n, k)) in &rows {
                println!("  {id}: {n} placed, {k:.3} kWh/day");
            }
            assert!((said_station - station).abs() <= 0.05, "{file}: the Energy loop says ~{said_station} kWh/day Station-supplied, the meter {station:.2}");
            assert!((said_realistic - realistic).abs() <= 0.05, "{file}: the Energy loop says ~{said_realistic} kWh/day Realistic, the meter {realistic:.2}");
            assert!((supply - made).abs() <= 0.05, "{file}: the Energy loop says the home makes ~{supply} kWh/day, the meter {made:.2}");
            assert_eq!(energy.closes, station <= made && realistic <= made, "{file}: the Energy loop's `closes` against the {made:.2} kWh/day the home makes");
            // The Buildability panel's energy balance charges what the Usage meter charges.
            let b = home.buildability_report(4.5, MeterBasis::default()).checks.into_iter().find(|c| c.name == "Energy balance").expect("an energy balance");
            let used = format!("{station:.1}");
            assert!(
                [format!("< {used} used"), format!("< {used} consumed"), format!("vs {used} used")].iter().any(|s| b.detail.contains(s.as_str())),
                "{file}: the energy balance says `{}`, the Usage meter {used} kWh/day",
                b.detail
            );
        }

        // The towers' pump timers in the tower configs say the setting the pumps are charged on.
        let configs = std::fs::read_to_string(data.join("towers").join("aeroponic_configs.ron")).expect("the tower configs");
        let timers: Vec<&str> = configs.lines().filter(|l| l.contains("\"Repeat cycle timer\"")).collect();
        assert!(!timers.is_empty(), "the tower configs list a pump timer");
        for line in timers {
            let minutes = |tail: &str| -> f32 {
                let end = line.find(tail).unwrap_or_else(|| panic!("the timer note has no `{tail}`: {line}"));
                let start = line[..end].rfind(|c: char| !c.is_ascii_digit()).map_or(0, |i| i + 1);
                line[start..end].parse().unwrap_or_else(|e| panic!("`{}`: {e}", &line[start..end]))
            };
            let (on, off) = (minutes(" min on"), minutes(" min off"));
            assert!((on / (on + off) - INDOOR_DUTY).abs() < 1e-6, "a tower timer says {on} on and {off} off, the pumps are charged on {INDOOR_DUTY} of the time: {line}");
        }
    }

    /// What a Primus AIR 40 averages in a Rayleigh wind of `mean` m/s (2026-09-27): its power a
    /// cube law from its 3.13 m/s start-up speed, capped at its rated 160 W, fitted to its
    /// manual's "40 kWh/month @ 12 mph (5.5 m/s)" (the fit, `k`, is found by bisection), and
    /// averaged over the Rayleigh distribution AWEA 9.1-2009 rates small turbines by.
    fn air40_average_watts(mean: f64) -> f64 {
        const START_M_S: f64 = 3.13;
        const RATED_W: f64 = 160.0;
        let average = |u: f64, k: f64| -> f64 {
            let dv = 0.002;
            let mut sum = 0.0;
            let mut v = dv / 2.0;
            while v < 40.0 {
                let f = std::f64::consts::PI * v / (2.0 * u * u) * (-std::f64::consts::PI * v * v / (4.0 * u * u)).exp();
                if v >= START_M_S {
                    sum += f * (k * v * v * v).min(RATED_W) * dv;
                }
                v += dv;
            }
            sum
        };
        let target = 40_000.0 / (365.25 / 12.0 * 24.0); // 40 kWh a month, as watts
        let (mut lo, mut hi) = (0.0_f64, 2.0_f64);
        for _ in 0..50 {
            let mid = (lo + hi) / 2.0;
            if average(5.5, mid) < target {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        average(mean, (lo + hi) / 2.0)
    }

    /// The meter's supply is what each home makes on its own at its site (2026-09-27; it counted
    /// the backstop genset's 2 kW and the wind turbine's 150 W for 24 hours and each panel's 400 W
    /// for 4.5 sun-hours with nothing lost, so the family meter said it made 69.6 kWh a day,
    /// "fully self-sufficient", against its own Energy loop's 15.1). Now: a panel's
    /// `average_watts` is NREL PVWatts' 440.68 kWh a year at the site less Tesla's 90% battery
    /// round trip; the turbine's day-average `watts` is the AIR 40 in the Bremerton airport's
    /// 5.3 mph mean wind (recomputed here from the maker's figures, `air40_average_watts`), its
    /// 160 W nameplate on its port; and both homes carry the same backstop genset, a Honda
    /// EU2200i class set (1.8 kVA rated, a 3.6 L tank lasting 3.2 h at that load), which the meter
    /// shows apart and never counts as supply.
    ///
    /// Seen red three ways: home_solo.ron's generator left without its power role (the solo home
    /// had no backstop); the family wind turbine's `watts` put back to 150 (the recomputed
    /// average named it); and the backstop counted as supply again (`average_supply_watts` for a
    /// fueled genset: the genset check named it, and the family meter made 54.2 kWh a day).
    #[test]
    fn the_power_sources_make_their_sourced_daily_energy() {
        const PVWATTS_AC_KWH_YR: f32 = 440.68; // PVWatts 8.5.0, 0.4 kW at Silverdale, WA
        const BATTERY_ROUND_TRIP: f32 = 0.90; // Tesla Powerwall 2 datasheet
        const BREMERTON_MEAN_MPH: f64 = 5.3; // WRCC, KPWT 1996-2006
        const GENSET_W: f32 = 1800.0; // Honda EU2200i "Rated output" 1.8 kVA
        const GENSET_L_PER_H: f32 = 3.6 / 3.2; // its 3.6 L tank, "3.2hr @ rated load"
        let panel_w = PVWATTS_AC_KWH_YR * BATTERY_ROUND_TRIP * 1000.0 / 8760.0;
        let wind_w = air40_average_watts(BREMERTON_MEAN_MPH * 0.44704) as f32;
        println!("a panel averages {panel_w:.2} W, the turbine {wind_w:.2} W ({:.1}% of 160 W)", wind_w / 160.0 * 100.0);
        assert!((4.2..4.7).contains(&wind_w), "the AIR 40 in a 2.37 m/s wind averages {wind_w} W");
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("machines");
        for file in ["home.ron", "home_solo.ron"] {
            let home = MachineHome::load(&root.join(file)).unwrap_or_else(|| panic!("{file} parses"));
            let made = |id: &str| home.catalog[id].average_supply_watts(4.5);
            assert!((made("solar_panel") - panel_w).abs() < 0.05, "{file}: a panel makes {} W averaged, PVWatts less the batteries gives {panel_w:.2}", made("solar_panel"));
            assert!((made("wind_turbine_small") - wind_w).abs() < 0.1, "{file}: the turbine makes {} W averaged, the AIR 40 in the site's wind {wind_w:.2}", made("wind_turbine_small"));
            assert!((home.catalog["wind_turbine_small"].electrical_supply_watts() - 160.0).abs() < 1e-3, "{file}: the turbine's port carries its 160 W nameplate");
            assert_eq!(made("generator_portable"), 0.0, "{file}: a backstop genset makes nothing on its own");
            let (w, lph) = home.catalog["generator_portable"].backstop_watts();
            assert!((w - GENSET_W).abs() < 1e-3 && (lph - GENSET_L_PER_H).abs() < 1e-3, "{file}: the backstop runs at {w} W on {lph} L an hour, the EU2200i at {GENSET_W} on {GENSET_L_PER_H}");

            // The meter makes exactly the placed sources' averages, and shows the backstop apart.
            let all = home.all_instances();
            let count = |id: &str| all.iter().filter(|i| i.machine == id).count() as f32;
            let want = (count("solar_panel") * panel_w + count("wind_turbine_small") * wind_w) * 24.0 / 1000.0;
            let m = home.utility_meters(4.5, MeterBasis::default()).into_iter().find(|m| m.utility == "power").expect("a power meter");
            println!("{file}: makes {:.2} kWh/day, backstop {} W on {} L/h; {}", m.generation, m.backstop_watts, m.backstop_fuel_lph, m.summary);
            assert!((m.generation - want).abs() < 0.02, "{file}: the meter says the home makes {} kWh/day, its panels and turbine {want:.2}", m.generation);
            assert!((m.backstop_watts - count("generator_portable") * GENSET_W).abs() < 1e-3, "{file}: the meter's backstop is {} W", m.backstop_watts);
            assert!(m.summary.contains("not counted: a backstop generator"), "{file}: {}", m.summary);
        }
    }

    /// A backstop genset is shown apart from what the home makes (2026-09-27): the power meter,
    /// the grow-light meter and the energy balance count a panel's sourced average and a steady
    /// generator's day average, never the genset; the balance WARNS when the home covers its day
    /// only by running the genset (naming the hours and the fuel) and FAILS when even a whole
    /// day of it falls short. Seen red by counting the genset's `watts` for 24 hours again (the
    /// old meter: this home "made" 44.4 kWh a day).
    #[test]
    fn the_meter_shows_a_backstop_apart_from_what_the_home_makes() {
        let mut catalog = BTreeMap::new();
        catalog.insert("panel".to_string(), def_with_power(Some(MachinePower::Solar { peak_watts: 400.0, average_watts: Some(45.3) })));
        catalog.insert("wind".to_string(), def_with_power(Some(MachinePower::Generator { watts: 4.4, fuel_lph: 0.0, fuels: Vec::new() })));
        catalog.insert("genset".to_string(), def_with_power(Some(MachinePower::Generator { watts: 1800.0, fuel_lph: 1.125, fuels: vec!["gasoline_0".into()] })));
        catalog.insert("batt".to_string(), def_with_power(Some(MachinePower::Battery { capacity_wh: 4000.0, max_charge_w: 2000.0, max_discharge_w: 2000.0 })));
        catalog.insert("load".to_string(), def_with_power(Some(MachinePower::Consumer { watts: 1000.0, priority: 1, idle_watts: None, average_watts: None })));
        catalog.insert("big_load".to_string(), def_with_power(Some(MachinePower::Consumer { watts: 3000.0, priority: 1, idle_watts: None, average_watts: None })));
        catalog.insert("grow_light".to_string(), def_with_power(Some(MachinePower::Consumer { watts: 100.0, priority: 5, idle_watts: None, average_watts: None })));
        let inst = |id: &str, m: &str| MachineInstance { id: id.into(), machine: m.into(), room: "g".into(), offset: (0.0, 0.0, 0.0), rotation: 0.0, zone: "home".into(), screen_source: None, screen_size_m: None };
        let home = |loads: Vec<MachineInstance>| {
            let mut instances = vec![inst("r0-32-0", "panel"), inst("w1", "wind"), inst("g1", "genset"), inst("b1", "batt")];
            instances.extend(loads);
            MachineHome {
                ship_machines: None,
                ship_part: Default::default(),
                overrides: Default::default(),
                catalog: catalog.clone(),
                instances,
                arrays: Vec::new(),
                connections: Vec::new(),
                loops: Vec::new(),
                conduit_nodes: Vec::new(),
                conduit_edges: Vec::new(),
                screen_walls: Vec::new(),
                grown: Default::default(),
                paid: Default::default(),
            }
        };
        // One 1 kW load: 24 kWh a day against the (45.3 + 4.4) W x 24 h = 1.19 the home makes.
        let small = home(vec![inst("l1", "load"), inst("gl", "grow_light")]);
        let m = small.utility_meters(4.5, MeterBasis::default()).into_iter().find(|m| m.utility == "power").unwrap();
        assert!((m.generation - 1.1928).abs() < 1e-3, "the home makes {} kWh/day, not its genset", m.generation);
        assert!((m.backstop_watts - 1800.0).abs() < 1e-3 && (m.backstop_fuel_lph - 1.125).abs() < 1e-6, "{m:?}");
        // 24.6 - 1.19 = 23.41 kWh short: 13.0 h of the genset on 14.6 L.
        assert!(m.summary.contains("would run 13.0 h a day on 14.6 L of fuel"), "{}", m.summary);
        let gl = small.grow_light_report(4.5, MeterBasis::default()).expect("a grow light");
        assert!((gl.generation_kwh_day - 1.1928).abs() < 1e-3, "the grow-light meter's generation is {}", gl.generation_kwh_day);
        let balance = |h: &MachineHome| h.buildability_report(4.5, MeterBasis::default()).checks.into_iter().find(|c| c.name == "Energy balance").expect("an energy balance");
        let b = balance(&small);
        assert_eq!(b.status, CheckStatus::Warn, "{}", b.detail);
        assert!(b.detail.contains("backstop generator covers") && b.detail.contains("13.0 h a day"), "{}", b.detail);
        // A 3 kW load as well: 96.6 kWh a day, more than the genset's 43.2 on top of 1.19.
        let big = home(vec![inst("l1", "load"), inst("l2", "big_load"), inst("gl", "grow_light")]);
        let b = balance(&big);
        assert_eq!(b.status, CheckStatus::Fail, "{}", b.detail);
        assert!(b.detail.contains("running all day adds only 43.2"), "{}", b.detail);
        let m = big.utility_meters(4.5, MeterBasis::default()).into_iter().find(|m| m.utility == "power").unwrap();
        assert!(m.summary.contains("even running all day (27.0 L of fuel) would make only 43.2"), "{}", m.summary);
    }

    /// Each home's hot water adds up (2026-09-27): every fixture's hot feed is the measured hot
    /// share of that fixture's water (the Water Research Foundation's Residential End Uses of
    /// Water, 94 homes, as LBNL tables it for the EPA: showers 66.2%, faucets 57.0%, clothes
    /// washers 20.0%), the fixtures' hot feeds add up to exactly what the water heater makes,
    /// the heater takes in as much cold as it gives out hot, the washer has a hot and a cold
    /// feed and a hose from the heater, and the household's taps and fixtures draw
    /// data/home_outline.json's one-person fixture list (85 L a day) for each resident. Before,
    /// the family's hot ports added to 403 L a day against its heater's 432 and a 240 L
    /// household (whose tap drew 245 on top of fixtures drawing 1,267), and the washer had only
    /// a cold feed. Seen red three ways: the family shower's hot feed put back to 0.20 L/min;
    /// home_solo.ron's washer without its hot fill; and the family household tap put back to
    /// 0.17 L/min.
    ///
    /// THE SHOWER ROOM (2026-10-20, ship homes increment 7): the house has a second toilet, basin
    /// and shower on its entrance floor, and a household's fixtures share its water
    /// (`MachineDef::household_use`, `MachineHome::household_share`), so the fixtures of a kind
    /// together draw the household's use of that kind, once. Seen red that day with the shower
    /// room's fixtures placed and each drawing its def's whole figure: "home.ron: the heater makes
    /// 110.3 L a day hot, the fixtures draw 188.4".
    #[test]
    fn the_household_hot_water_is_each_fixtures_measured_share() {
        const HOT_SHARE: [(&str, f32); 4] = [("shower", 0.662), ("kitchen_sink", 0.570), ("bath_sink", 0.570), ("washer", 0.200)];
        const PER_PERSON_L_DAY: f32 = 85.0; // drinking 5, kitchen 15, basin 5, shower 35, toilet 14, laundry 11
        const HOUSEHOLD: [&str; 6] = ["home_water_use", "kitchen_sink", "bath_sink", "shower", "toilet", "washer"];
        let l_day = |def: &MachineDef, u: humanity_core::utilities::Utility, dir: humanity_core::utilities::PortDir| -> f32 {
            def.derive_ports().iter().filter(|p| p.utility == u && p.dir == dir).map(|p| p.flow_lpm).sum::<f32>() * 1440.0
        };
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("machines");
        for (file, people) in [("home.ron", 3usize), ("home_solo.ron", 1usize)] {
            let home = MachineHome::load(&root.join(file)).unwrap_or_else(|| panic!("{file} parses"));
            let all = home.all_instances();
            let placed = |id: &str| all.iter().filter(|i| i.machine == id).count() as f32;
            // What every placed fixture of a kind draws together, in units of the def's figure:
            // 1 for a household fixture however many there are, the count for any other machine.
            let together = |id: &str| all.iter().filter(|i| i.machine == id).map(|i| home.household_share(i, &all)).sum::<f32>();
            for id in ["toilet", "bath_sink", "shower"] {
                assert_eq!(placed(id), 2.0, "{file}: the house has two of {id}, upstairs and in the shower room");
                assert!((together(id) - 1.0).abs() < 1e-6, "{file}: its {id}s draw {} household days of water, not one", together(id));
            }
            for (id, share) in HOT_SHARE {
                let def = &home.catalog[id];
                let (hot, cold) = (l_day(def, humanity_core::utilities::Utility::HotWater, humanity_core::utilities::PortDir::In), l_day(def, humanity_core::utilities::Utility::Water, humanity_core::utilities::PortDir::In));
                assert!(hot > 0.0 && cold > 0.0, "{file}: {id} takes a hot and a cold feed ({hot} and {cold} L a day)");
                assert!((hot / (hot + cold) - share).abs() < 0.005, "{file}: {id} draws {:.1}% of its water hot, the measured share is {}%", hot / (hot + cold) * 100.0, share * 100.0);
            }
            let fixtures_hot: f32 = HOT_SHARE.iter().map(|(id, _)| together(id) * l_day(&home.catalog[*id], humanity_core::utilities::Utility::HotWater, humanity_core::utilities::PortDir::In)).sum();
            let heater = &home.catalog["water_heater"];
            let (made, taken) = (l_day(heater, humanity_core::utilities::Utility::HotWater, humanity_core::utilities::PortDir::Out), l_day(heater, humanity_core::utilities::Utility::Water, humanity_core::utilities::PortDir::In));
            assert!((placed("water_heater") * made - fixtures_hot).abs() < 0.2, "{file}: the heater makes {made:.1} L a day hot, the fixtures draw {fixtures_hot:.1}");
            assert!((made - taken).abs() < 0.01, "{file}: the heater takes {taken:.1} L cold for {made:.1} hot");
            let household: f32 = HOUSEHOLD
                .iter()
                .map(|id| together(id) * (l_day(&home.catalog[*id], humanity_core::utilities::Utility::Water, humanity_core::utilities::PortDir::In) + l_day(&home.catalog[*id], humanity_core::utilities::Utility::HotWater, humanity_core::utilities::PortDir::In)))
                .sum();
            println!("{file}: household {household:.1} L a day, {fixtures_hot:.1} of it hot ({:.0}%)", fixtures_hot / household * 100.0);
            assert!((household - PER_PERSON_L_DAY * people as f32).abs() < 0.5, "{file}: the household draws {household:.1} L a day, {people} x {PER_PERSON_L_DAY}");
            let hose = home.connections.iter().any(|c| c.kind == "hot_water" && all.iter().any(|i| i.id == c.from && i.machine == "water_heater") && all.iter().any(|i| i.id == c.to && i.machine == "washer"));
            assert!(hose, "{file}: a hot hose runs from the water heater to the washer");
        }
    }

    /// v0.664: a battery bank is STORAGE, not demand -- its inferred bidirectional bus terminal
    /// (a cable rating) must not inflate the power meter's kWh/day demand. Pre-fix, each shipped
    /// bank added max_discharge_w x 24 h (48 kWh/day of phantom demand per bank).
    #[test]
    fn utility_meters_do_not_count_batteries_as_demand() {
        let mut catalog = BTreeMap::new();
        catalog.insert("panel".to_string(), def_with_power(Some(MachinePower::Solar { peak_watts: 1000.0, average_watts: None })));
        catalog.insert("batt".to_string(), def_with_power(Some(MachinePower::Battery { capacity_wh: 4000.0, max_charge_w: 2000.0, max_discharge_w: 2000.0 })));
        catalog.insert("load".to_string(), def_with_power(Some(MachinePower::Consumer { watts: 100.0, priority: 1, idle_watts: None, average_watts: None })));
        let inst = |id: &str, m: &str| MachineInstance { id: id.into(), machine: m.into(), room: "g".into(), offset: (0.0, 0.0, 0.0), rotation: 0.0, zone: "home".into(), screen_source: None, screen_size_m: None };
        let home = MachineHome {
            ship_machines: None,
            ship_part: Default::default(),
            overrides: Default::default(),
            catalog,
            instances: vec![inst("r0-32-0", "panel"), inst("b1", "batt"), inst("l1", "load")],
            arrays: Vec::new(),
            connections: Vec::new(),
            loops: Vec::new(),
            conduit_nodes: Vec::new(),
            conduit_edges: Vec::new(),
            screen_walls: Vec::new(),
            grown: Default::default(),
            paid: Default::default(),
};
        let meters = home.utility_meters(4.5, MeterBasis::default());
        let power = meters.iter().find(|m| m.utility == "power").expect("a power meter exists");
        // Demand is ONLY the 100 W consumer (2.4 kWh/day) -- not 2.4 + the battery's 48.
        assert!((power.demand - 2.4).abs() < 1e-3, "battery must not count as demand: {}", power.demand);
        assert!((power.self_sufficiency - 1.0).abs() < 1e-6, "the home stays self-sufficient");
    }

    /// v0.664, the one-person design's gap #5: the grow-light power meter. No grow lights -> no
    /// report; a light inside the free solar headroom is GREEN; past the headroom is AMBER (the
    /// home eats battery reserves daily); enough lights that the draw ALONE exceeds the whole
    /// home's generation is RED. Exact thresholds asserted: a 1000 W panel at 4.5 sun-hours makes
    /// 4.5 kWh/day; the 100 W base load uses 2.4 (24 h) -> 2.1 kWh/day free headroom; each 100 W
    /// grow light draws 100 x 6 h = 0.6 kWh/day (the timer's hours).
    #[test]
    fn grow_light_meter_green_amber_red_thresholds() {
        let mut catalog = BTreeMap::new();
        catalog.insert("panel".to_string(), def_with_power(Some(MachinePower::Solar { peak_watts: 1000.0, average_watts: None })));
        catalog.insert("load".to_string(), def_with_power(Some(MachinePower::Consumer { watts: 100.0, priority: 1, idle_watts: None, average_watts: None })));
        catalog.insert("grow_light".to_string(), def_with_power(Some(MachinePower::Consumer { watts: 100.0, priority: 5, idle_watts: None, average_watts: None })));
        let inst = |id: &str, m: &str| MachineInstance { id: id.into(), machine: m.into(), room: "g".into(), offset: (0.0, 0.0, 0.0), rotation: 0.0, zone: "home".into(), screen_source: None, screen_size_m: None };
        let mut home = MachineHome {
            ship_machines: None,
            ship_part: Default::default(),
            overrides: Default::default(),
            catalog,
            instances: vec![inst("r0-32-0", "panel"), inst("l1", "load")],
            arrays: Vec::new(),
            connections: Vec::new(),
            loops: Vec::new(),
            conduit_nodes: Vec::new(),
            conduit_edges: Vec::new(),
            screen_walls: Vec::new(),
            grown: Default::default(),
            paid: Default::default(),
};
        // Zero grow lights -> no report (the meter row only appears once one is placed).
        assert!(home.grow_light_report(4.5, MeterBasis::default()).is_none(), "no lights -> no report");

        // (CHANGED 2026-09-26: a light runs the timer's 6 h a day, not 14, so
        // each is 0.6 kWh; the thresholds are the same, the light counts are
        // higher.) 1 light: 0.6 kWh/day <= 2.1 headroom -> GREEN.
        home.instances.push(inst("gl1", "grow_light"));
        let r = home.grow_light_report(4.5, MeterBasis::default()).expect("one light -> a report");
        assert_eq!(r.count, 1);
        assert!((r.watts - 100.0).abs() < 1e-3, "watts {}", r.watts);
        assert!((r.draw_kwh_day - 0.6).abs() < 1e-3, "draw {}", r.draw_kwh_day);
        assert!((r.headroom_kwh_day - 2.1).abs() < 1e-3, "headroom {}", r.headroom_kwh_day);
        assert!((r.generation_kwh_day - 4.5).abs() < 1e-3, "gen {}", r.generation_kwh_day);
        assert_eq!(r.verdict, GrowLightVerdict::WithinHeadroom);
        assert!(r.summary.contains("inside"), "{}", r.summary);

        // 4 lights: 2.4 > 2.1 headroom but <= 4.5 generated -> AMBER (daily reserve deficit).
        for id in ["gl2", "gl3", "gl4"] {
            home.instances.push(inst(id, "grow_light"));
        }
        let r = home.grow_light_report(4.5, MeterBasis::default()).expect("a report");
        assert_eq!(r.count, 4);
        assert_eq!(r.verdict, GrowLightVerdict::EatingReserves);
        assert!(r.summary.contains("battery reserves"), "{}", r.summary);

        // 8 lights: 4.8 kWh/day > the whole home's 4.5 generated -> RED.
        for id in ["gl5", "gl6", "gl7", "gl8"] {
            home.instances.push(inst(id, "grow_light"));
        }
        let r = home.grow_light_report(4.5, MeterBasis::default()).expect("a report");
        assert_eq!(r.count, 8);
        assert!((r.draw_kwh_day - 4.8).abs() < 1e-3, "draw {}", r.draw_kwh_day);
        assert_eq!(r.verdict, GrowLightVerdict::ExceedsGeneration);
        assert!(r.summary.contains("more than the whole home generates"), "{}", r.summary);
    }

    /// Every cable, pipe or data medium a shipped machine file pins (`MachineConnection::spec`)
    /// resolves through the one material catalog, `data/piping/pipe_materials.ron`: a size row or a
    /// radio link (spline routing rung 0, 2026-11-02, when the cable registry `conduits.ron` merged
    /// into it with every id kept). Nothing else holds the water specs (`pex_half`,
    /// `copper_threequarter`): the Conduits and Data links checks look up only power and data runs.
    /// Seen red with `cu_awg12` renamed in the catalog: "home.ron: ... pins `cu_awg12`, which the
    /// material catalog does not have".
    #[test]
    fn shipped_connection_specs_resolve_through_the_material_catalog() {
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
        let text = std::fs::read_to_string(root.join("data").join("piping").join("pipe_materials.ron")).expect("the catalog");
        let catalog = humanity_core::run_materials::RunMaterials::parse(&text).expect("the catalog parses");
        let mut pinned = 0usize;
        for file in ["home.ron", "home_solo.ron", "home_cell.ron", "ship.ron"] {
            let home = MachineHome::load_file(&root.join("data").join("machines").join(file))
                .unwrap_or_else(|| panic!("{file} parses"));
            for c in &home.connections {
                let Some(spec) = &c.spec else { continue };
                pinned += 1;
                assert!(
                    catalog.size(spec).is_some() || catalog.link(spec).is_some(),
                    "{file}: {}->{} pins `{spec}`, which the material catalog does not have",
                    c.from,
                    c.to
                );
            }
        }
        assert!(pinned >= 20, "the shipped homes pin specs (cables, pipes, media): {pinned}");
    }

    /// v0.664: the shipped catalogs must offer a PLACEABLE grow light (a Consumer in the palette),
    /// or the grow-light meter is unreachable in-app. Also pins the seed designs to ship with ZERO
    /// grow lights placed -- the reference homes grow under the sun; the meter is the player's
    /// discovery when they add one.
    #[test]
    fn shipped_catalogs_offer_a_placeable_grow_light() {
        for file in ["home.ron", "home_solo.ron"] {
            let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT"))
                .join("data")
                .join("machines")
                .join(file);
            let home = MachineHome::load(&path).unwrap_or_else(|| panic!("{file} parses"));
            let def = home.catalog.get("grow_light").unwrap_or_else(|| panic!("{file} catalogs a grow_light"));
            assert!(
                matches!(def.power, Some(MachinePower::Consumer { watts, .. }) if watts > 0.0),
                "{file}: grow_light is a real electrical consumer"
            );
            assert!(
                home.grow_light_report(4.5, MeterBasis::default()).is_none(),
                "{file}: the seed design places no grow lights (sun-lit by design)"
            );
        }
    }

    /// Gardening depth, rung 2 (2026-09-26): the grow light in both shipped
    /// catalogs is the light FarmingSystem reads, so it must carry
    /// `lights_crops` (without it, placing one would draw 100 W and light
    /// nothing, the gap this closes), and nothing else may: a pump or a
    /// heater flagged by mistake would light the whole indoor garden. Grow
    /// lights are named the way `grow_light_report` finds them.
    #[test]
    fn shipped_grow_lights_light_crops_and_nothing_else_does() {
        for file in ["home.ron", "home_solo.ron"] {
            let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT"))
                .join("data")
                .join("machines")
                .join(file);
            let home = MachineHome::load(&path).unwrap_or_else(|| panic!("{file} parses"));
            for (id, def) in &home.catalog {
                let is_grow_light = id == "grow_light" || id.starts_with("grow_light_");
                assert_eq!(
                    def.lights_crops, is_grow_light,
                    "{file}: `{id}` lights_crops should be {is_grow_light}"
                );
                if def.lights_crops {
                    assert!(
                        matches!(def.power, Some(MachinePower::Consumer { .. })),
                        "{file}: `{id}` lights crops, so it needs a Consumer power role to be switched on"
                    );
                }
            }
        }
    }

    /// Greenhouse humidity (2026-09-26): the exhaust fan in both shipped
    /// catalogs is the machine FarmingSystem reads as a fan, with its cited
    /// airflow (1604 CFM, 2,725 m3/h) and a 250 W Consumer power role (its
    /// controller scales that draw), and nothing else ventilates. The
    /// 3-person home places one in its greenhouse, which needs it
    /// (data/garden/humidity.ron); the one-person home, which does not,
    /// places none. Seen red by dropping the fan instance from home.ron.
    #[test]
    fn shipped_exhaust_fan_ventilates_and_only_the_family_home_places_one() {
        for (file, placed) in [("home.ron", 1usize), ("home_solo.ron", 0)] {
            let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("machines").join(file);
            let home = MachineHome::load(&path).unwrap_or_else(|| panic!("{file} parses"));
            for (id, def) in &home.catalog {
                // The humidity fan, and since 2026-09-27 the two CO2 fans.
                let is_fan = id == "exhaust_fan" || id == "tent_co2_fan" || id == "room_co2_fan";
                assert_eq!(def.ventilation_m3_h > 0.0, is_fan, "{file}: `{id}` ventilates only if it is a fan");
                assert_eq!(def.co2_setpoint_ppm > 0.0, id.ends_with("co2_fan"), "{file}: `{id}` is switched on CO2 only if it is a CO2 fan");
                if id == "exhaust_fan" {
                    assert!((def.ventilation_m3_h - 2725.0).abs() < 1.0, "{file}: 1604 CFM");
                    assert!(
                        matches!(def.power, Some(MachinePower::Consumer { watts, .. }) if (watts - 250.0).abs() < 1e-3),
                        "{file}: a 250 W Consumer, so it can be switched on and shed"
                    );
                }
            }
            let fans: Vec<MachineInstance> =
                home.all_instances().into_iter().filter(|i| i.machine == "exhaust_fan").collect();
            assert_eq!(fans.len(), placed, "{file}: fans placed");
            assert!(fans.iter().all(|f| f.room == "room-greenhouse"), "{file}: in the greenhouse");
        }
    }

    /// The mushroom CO2 fans (2026-09-27): both shipped catalogs carry the tent
    /// fan (AC Infinity CLOUDLINE S4: 226 CFM = 384 m3/h, a 28 W Consumer,
    /// switched at 900 ppm) and the room fan (CLOUDLINE S6: 425 CFM = 722.1
    /// m3/h, 70 W, at 600 ppm); every mushroom rack has a tent fan at its spot,
    /// high enough to stand inside its tent, and each home's mushroom room one
    /// room fan, the household's own all cabled to a battery. Seen red by deleting home.ron's
    /// `mushfan` array (the six home racks then had none).
    ///
    /// The Commons' rack (data/machines/ship.ron, merged into every household file) is the
    /// SHIP'S (2026-11-21, `owner`): its fan is on the ship's own supply, so no household wire
    /// reaches it. Until then the family home's battery_7 powered it and this test asked for that
    /// wire; with home_solo.ron merging the ship's rows it failed "home_solo.ron: mushfan_c1
    /// cabled to a battery", the one-person home asked to power the ship's machine.
    #[test]
    fn every_shipped_mushroom_rack_has_a_wired_co2_fan() {
        for file in ["home.ron", "home_solo.ron"] {
            let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("machines").join(file);
            let home = MachineHome::load(&path).unwrap_or_else(|| panic!("{file} parses"));
            for (id, m3_h, w, set) in [("tent_co2_fan", 384.0, 28.0, 900.0), ("room_co2_fan", 722.1, 70.0, 600.0)] {
                let def = &home.catalog[id];
                assert!((def.ventilation_m3_h - m3_h).abs() < 0.1 && (def.co2_setpoint_ppm - set).abs() < 1e-3, "{file}: {id}");
                assert!(
                    matches!(def.power, Some(MachinePower::Consumer { watts, .. }) if (watts - w).abs() < 1e-3),
                    "{file}: {id} a {w} W Consumer, so it can be switched on and shed"
                );
                // 226 and 425 CFM at 1.69901 m3/h a CFM.
                assert!((def.ventilation_m3_h - (if w < 50.0 { 226.0 } else { 425.0 }) * 1.69901).abs() < 0.1, "{file}: {id} CFM");
            }
            let all = home.all_instances();
            let wired = |id: &str| home.connections.iter().any(|c| c.kind == "power" && c.to == id && c.from.starts_with("battery_"));
            for r in all.iter().filter(|i| i.machine == "mushroom_rack") {
                let fan = all
                    .iter()
                    .find(|f| f.machine == "tent_co2_fan" && f.offset.0 == r.offset.0 && f.offset.2 == r.offset.2)
                    .unwrap_or_else(|| panic!("{file}: no CO2 fan in rack {}'s tent", r.id));
                // Inside the tent: the medium's 1.9 m tall enclosure stands on the rack's floor.
                assert!(fan.offset.1 > r.offset.1 && fan.offset.1 < r.offset.1 + 1.9, "{file}: {} inside the tent", fan.id);
                match home.owner_of(r) {
                    Owner::Household => assert!(wired(&fan.id), "{file}: {} cabled to a battery", fan.id),
                    Owner::Ship => assert!(!wired(&fan.id), "{file}: {} is the ship's, on no household battery", fan.id),
                }
            }
            let room_fans: Vec<_> = all.iter().filter(|i| i.machine == "room_co2_fan").collect();
            assert_eq!(room_fans.len(), 1, "{file}: one room fan");
            assert!(room_fans[0].room == "room-mushroom" && wired(&room_fans[0].id), "{file}: in the mushroom room, cabled");
        }
    }

    /// The mushroom racks' humidifiers (2026-09-26): both shipped catalogs
    /// carry two humidifiers and nothing else humidifies, each with its cited
    /// output and a Consumer power role (the controller scales that draw):
    /// the room unit (AC Infinity CLOUDFORGE T7, 1300 ml/h, 100 W), which
    /// neither home places now its racks fruit in tents, and the tent unit
    /// (CLOUDFORGE T3, 240 ml/h, 24 W), one placed on every mushroom rack
    /// (at the rack's spot, inside its tent) and cabled to a battery. Seen
    /// red by turning home.ron's `mushhum` array into another machine (the
    /// six home racks then had none). The Commons' rack's humidifier is the ship's, on no
    /// household wire (2026-11-21, as the CO2 fan test above says; red the same way:
    /// "home_solo.ron: mushhum_c1 cabled to a battery").
    #[test]
    fn every_shipped_mushroom_rack_has_a_wired_tent_humidifier() {
        for file in ["home.ron", "home_solo.ron"] {
            let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("machines").join(file);
            let home = MachineHome::load(&path).unwrap_or_else(|| panic!("{file} parses"));
            for (id, def) in &home.catalog {
                let humidifier = id == "humidifier" || id == "tent_humidifier";
                assert_eq!(def.humidifies_l_h > 0.0, humidifier, "{file}: `{id}` humidifies only if it is a humidifier");
            }
            for (id, l_h, w) in [("humidifier", 1.3, 100.0), ("tent_humidifier", 0.24, 24.0)] {
                let def = &home.catalog[id];
                assert!((def.humidifies_l_h - l_h).abs() < 1e-6, "{file}: {id} {l_h} L/h");
                assert!(
                    matches!(def.power, Some(MachinePower::Consumer { watts, .. }) if (watts - w).abs() < 1e-3),
                    "{file}: {id} a {w} W Consumer, so it can be switched on and shed"
                );
            }
            let all = home.all_instances();
            assert!(!all.iter().any(|i| i.machine == "humidifier"), "{file}: no whole-room humidifier placed");
            let racks: Vec<&MachineInstance> = all.iter().filter(|i| i.machine == "mushroom_rack").collect();
            assert!(!racks.is_empty(), "{file}: mushroom racks");
            for r in racks {
                let hum = all
                    .iter()
                    .find(|h| h.machine == "tent_humidifier" && h.offset == r.offset)
                    .unwrap_or_else(|| panic!("{file}: no tent humidifier on rack {}", r.id));
                let wired = home.connections.iter().any(|c| c.kind == "power" && c.to == hum.id && c.from.starts_with("battery_"));
                match home.owner_of(r) {
                    Owner::Household => assert!(wired, "{file}: {} cabled to a battery", hum.id),
                    Owner::Ship => assert!(!wired, "{file}: {} is the ship's, on no household battery", hum.id),
                }
            }
        }
    }

    /// Ship life support (2026-09-26): both shipped catalogs carry the air
    /// handler (Carrier 42CT size 14: 1,842 m3/h, a 325 W Consumer) and the CO2
    /// scrubber (the ISS CDRA: 4.74 kg a day, an 860 W Consumer shed last), and
    /// nothing else dehumidifies or scrubs. Each home places air handlers in its
    /// greenhouse and in its own air, and every one is cabled to a battery and
    /// piped onto the cistern's water island, so its condensate has a way back to
    /// the tanks. Seen red by deleting home.ron's line from air_handler_h1 to the
    /// cistern (it then stood on an island of its own).
    #[test]
    fn every_shipped_air_handler_is_cabled_and_piped_back_to_the_cistern() {
        for file in ["home.ron", "home_solo.ron"] {
            let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("machines").join(file);
            let home = MachineHome::load(&path).unwrap_or_else(|| panic!("{file} parses"));
            for (id, def) in &home.catalog {
                assert_eq!(def.dehumidifies_m3_h > 0.0, id == "air_handler", "{file}: `{id}` dehumidifies only if it is the air handler");
                assert_eq!(def.scrubs_co2_kg_day > 0.0, id == "air_recycler", "{file}: `{id}` scrubs only if it is the CO2 scrubber");
            }
            let ah = &home.catalog["air_handler"];
            assert!((ah.dehumidifies_m3_h - 1842.0).abs() < 1.0, "{file}: 1084 CFM");
            assert!(matches!(ah.power, Some(MachinePower::Consumer { watts, .. }) if (watts - 325.0).abs() < 1e-3), "{file}: 325 W");
            let sc = &home.catalog["air_recycler"];
            assert!((sc.scrubs_co2_kg_day - 4.74).abs() < 1e-6, "{file}: 4.74 kg a day");
            assert!(matches!(sc.power, Some(MachinePower::Consumer { watts, priority: 1, .. }) if (watts - 860.0).abs() < 1e-3), "{file}: 860 W, shed last");
            let all = home.all_instances();
            let handlers: Vec<&MachineInstance> = all.iter().filter(|i| i.machine == "air_handler").collect();
            assert!(handlers.iter().any(|h| h.room == "room-greenhouse"), "{file}: one in the greenhouse");
            assert!(handlers.iter().any(|h| h.room != "room-greenhouse"), "{file}: one in the home's own air");
            let islands = home.water_islands(&all);
            let cistern = islands.get("cistern_1").copied().unwrap_or_else(|| panic!("{file}: the cistern is on an island"));
            for h in handlers {
                assert!(
                    home.connections.iter().any(|c| c.kind == "power" && c.to == h.id && c.from.starts_with("battery_")),
                    "{file}: {} cabled to a battery",
                    h.id
                );
                assert_eq!(islands.get(&h.id), Some(&cistern), "{file}: {} piped onto the cistern's island", h.id);
            }
        }
    }

    /// v0.524 Stage 3: panel + battery sized for the night + a modest load passes every check.
    #[test]
    fn buildability_passes_a_balanced_home() {
        let mut catalog = BTreeMap::new();
        catalog.insert("panel".to_string(), def_with_power(Some(MachinePower::Solar { peak_watts: 1000.0, average_watts: None })));
        catalog.insert("batt".to_string(), def_with_power(Some(MachinePower::Battery { capacity_wh: 2000.0, max_charge_w: 500.0, max_discharge_w: 500.0 })));
        catalog.insert("load".to_string(), def_with_power(Some(MachinePower::Consumer { watts: 100.0, priority: 1, idle_watts: None, average_watts: None })));
        let inst = |id: &str, m: &str| MachineInstance { id: id.into(), machine: m.into(), room: "garage".into(), offset: (0.0, 0.0, 0.0), rotation: 0.0, zone: "home".into(), screen_source: None, screen_size_m: None };
        let home = MachineHome {
            ship_machines: None,
            ship_part: Default::default(),
            overrides: Default::default(),
            catalog,
            instances: vec![inst("r0-32-0", "panel"), inst("b1", "batt"), inst("l1", "load")],
            arrays: Vec::new(),
            // Wired panel -> battery -> load so the Power circuit check sees a complete circuit.
            connections: vec![
                MachineConnection { from: "r0-32-0".into(), to: "b1".into(), kind: "power".into(), spec: None, under_floor: false },
                MachineConnection { from: "b1".into(), to: "l1".into(), kind: "power".into(), spec: None, under_floor: false },
            ],
            loops: Vec::new(),
            conduit_nodes: Vec::new(),
            conduit_edges: Vec::new(),
            screen_walls: Vec::new(),
            grown: Default::default(),
            paid: Default::default(),
};
        // 1000W * 4.5h = 4500 Wh/day made vs 100W * 24h = 2400 used; night need = 100W * 19.5h =
        // 1950 Wh <= 2000 Wh battery, so every check passes.
        let report = home.buildability_report(4.5, MeterBasis::default());
        assert_eq!(report.worst(), CheckStatus::Pass, "balanced home passes: {:?}", report.checks);
    }

    /// v0.524 Stage 3: an under-sized battery warns (covers the day, not the night).
    #[test]
    fn buildability_warns_on_undersized_battery() {
        let mut catalog = BTreeMap::new();
        catalog.insert("panel".to_string(), def_with_power(Some(MachinePower::Solar { peak_watts: 1000.0, average_watts: None })));
        catalog.insert("batt".to_string(), def_with_power(Some(MachinePower::Battery { capacity_wh: 200.0, max_charge_w: 500.0, max_discharge_w: 500.0 })));
        catalog.insert("load".to_string(), def_with_power(Some(MachinePower::Consumer { watts: 100.0, priority: 1, idle_watts: None, average_watts: None })));
        let inst = |id: &str, m: &str| MachineInstance { id: id.into(), machine: m.into(), room: "garage".into(), offset: (0.0, 0.0, 0.0), rotation: 0.0, zone: "home".into(), screen_source: None, screen_size_m: None };
        let home = MachineHome {
            ship_machines: None,
            ship_part: Default::default(),
            overrides: Default::default(),
            catalog,
            instances: vec![inst("r0-32-0", "panel"), inst("b1", "batt"), inst("l1", "load")],
            arrays: Vec::new(),
            // Wired panel -> battery -> load so the Power circuit check sees a complete circuit.
            connections: vec![
                MachineConnection { from: "r0-32-0".into(), to: "b1".into(), kind: "power".into(), spec: None, under_floor: false },
                MachineConnection { from: "b1".into(), to: "l1".into(), kind: "power".into(), spec: None, under_floor: false },
            ],
            loops: Vec::new(),
            conduit_nodes: Vec::new(),
            conduit_edges: Vec::new(),
            screen_walls: Vec::new(),
            grown: Default::default(),
            paid: Default::default(),
};
        let report = home.buildability_report(4.5, MeterBasis::default());
        assert_eq!(report.worst(), CheckStatus::Warn, "tiny battery warns: {:?}", report.checks);
    }

    /// v0.524 Stage 3: a connection to a missing machine fails the Wiring check.
    #[test]
    fn buildability_flags_a_dangling_connection() {
        let mut catalog = BTreeMap::new();
        catalog.insert("box".to_string(), test_def("box"));
        let home = MachineHome {
            ship_machines: None,
            ship_part: Default::default(),
            overrides: Default::default(),
            catalog,
            instances: vec![MachineInstance { id: "a".into(), machine: "box".into(), room: "garage".into(), offset: (0.0, 0.0, 0.0), rotation: 0.0, zone: "home".into(), screen_source: None, screen_size_m: None }],
            arrays: Vec::new(),
            connections: vec![MachineConnection { from: "a".into(), to: "ghost".into(), kind: "power".into(), spec: None, under_floor: false }],
            loops: Vec::new(),
            conduit_nodes: Vec::new(),
            conduit_edges: Vec::new(),
            screen_walls: Vec::new(),
            grown: Default::default(),
            paid: Default::default(),
};
        let report = home.buildability_report(4.5, MeterBasis::default());
        assert!(report.checks.iter().any(|c| c.name == "Wiring" && c.status == CheckStatus::Fail));
        assert_eq!(report.worst(), CheckStatus::Fail);
    }

    /// v0.524 Stage 3: the shipped seed home produces checks and has intact wiring (it is the
    /// reference design, so its connections must all resolve).
    #[test]
    fn buildability_seed_home_is_sane() {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT"))
            .join("data")
            .join("machines")
            .join("home.ron");
        let home = MachineHome::load(&path).expect("home.ron parses");
        let report = home.buildability_report(4.5, MeterBasis::default());
        assert!(!report.checks.is_empty(), "seed home produces checks");
        assert!(
            !report.checks.iter().any(|c| c.name == "Wiring" && c.status == CheckStatus::Fail),
            "seed wiring must be intact: {:?}",
            report.checks
        );
    }

    fn pos_test_home() -> MachineHome {
        let mut catalog = BTreeMap::new();
        catalog.insert("box".to_string(), test_def("box"));
        let mut sphere_def = test_def("sphere");
        sphere_def.size = (0.5, 0.0, 0.0); // radius 0.5
        catalog.insert("ball".to_string(), sphere_def);
        MachineHome {
            ship_machines: None,
            ship_part: Default::default(),
            overrides: Default::default(),
            catalog,
            instances: vec![
                MachineInstance { id: "b1".into(), machine: "box".into(), room: "garage".into(), offset: (1.0, 0.0, 2.0), rotation: 0.0, zone: "home".into(), screen_source: None, screen_size_m: None },
                MachineInstance { id: "s1".into(), machine: "ball".into(), room: "garage".into(), offset: (0.0, 0.0, 0.0), rotation: 0.0, zone: "home".into(), screen_source: None, screen_size_m: None },
                MachineInstance { id: "ghost".into(), machine: "box".into(), room: "nowhere".into(), offset: (0.0, 0.0, 0.0), rotation: 0.0, zone: "home".into(), screen_source: None, screen_size_m: None },
            ],
            arrays: Vec::new(),
            connections: Vec::new(),
            loops: Vec::new(),
            conduit_nodes: Vec::new(),
            conduit_edges: Vec::new(),
            screen_walls: Vec::new(),
            grown: Default::default(),
            paid: Default::default(),
}
    }

    /// A single "home" zone at the world origin -- the pre-v0.754 single-box world, expressed in
    /// the new per-zone form, so the legacy box-mode tests keep asserting the same behavior.
    fn one_zone(w: f32, d: f32, h: f32) -> Vec<ZoneRect> {
        vec![ZoneRect { id: "home".into(), origin: (0.0, 0.0, 0.0), size: (w, d, h), frame: (0.0, 0.0, 0.0), half_turn: false }]
    }

    /// v0.754 (ship-superstructure increment A): a machine whose `zone` names a second zone stays
    /// inside THAT zone's footprint at that zone's origin -- not the home's -- and its y sits on
    /// that zone's deck. A stale zone id falls back to "home" deterministically. Since increment
    /// 1a the offset is ZONE-LOCAL: (5, 0, 5) in a zone at (70, 2, 5) stands at (75, 2, 10).
    #[test]
    fn machine_clamps_into_its_zones_footprint_at_that_zones_origin() {
        let mut home = pos_test_home();
        home.instances = vec![
            // At the commons zone's very corner: its 1 m box kept inside, its centre at 70.5 x, 5.5 z.
            MachineInstance { id: "shop".into(), machine: "box".into(), room: "g".into(), offset: (0.0, 0.0, 0.0), rotation: 0.0, zone: "commons".into(), screen_source: None, screen_size_m: None },
            // Inside the commons footprint: zone origin + offset, y on the commons deck (y=2).
            MachineInstance { id: "stall".into(), machine: "box".into(), room: "g".into(), offset: (5.0, 0.0, 5.0), rotation: 0.0, zone: "commons".into(), screen_source: None, screen_size_m: None },
            // A stale zone id: falls back to the "home" zone's footprint.
            MachineInstance { id: "lost".into(), machine: "box".into(), room: "g".into(), offset: (75.0, 0.0, 10.0), rotation: 0.0, zone: "deleted_zone".into(), screen_source: None, screen_size_m: None },
        ];
        let zones = vec![
            ZoneRect { id: "home".into(), origin: (0.0, 0.0, 0.0), size: (55.0, 89.0, 3.0), frame: (0.0, 0.0, 0.0), half_turn: false },
            ZoneRect { id: "commons".into(), origin: (70.0, 2.0, 5.0), size: (20.0, 30.0, 6.0), frame: (0.0, 0.0, 0.0), half_turn: false },
        ];
        let placed = home.placements(&std::collections::HashMap::new(), Some(&zones));
        let shop = placed.iter().find(|p| p.id == "shop").unwrap();
        assert!((shop.pos.0 - 70.5).abs() < 1e-5, "clamped to the commons' near x edge, got {}", shop.pos.0);
        assert!((shop.pos.2 - 5.5).abs() < 1e-5, "clamped to the commons' near z edge, got {}", shop.pos.2);
        assert_eq!(shop.floor_y, 2.0, "floor is the commons deck height");
        assert_eq!(shop.ceiling_y, 8.0, "ceiling is deck + zone height");
        let stall = placed.iter().find(|p| p.id == "stall").unwrap();
        assert_eq!(stall.pos, (75.0, 2.0, 10.0), "an in-footprint machine is unmoved, y on its deck");
        let lost = placed.iter().find(|p| p.id == "lost").unwrap();
        assert!(lost.pos.0 <= 55.0 - 0.5 + 1e-5 && lost.pos.2 <= 89.0 - 0.5 + 1e-5, "a stale zone id falls back to the home footprint");
        assert_eq!(lost.floor_y, 0.0);
    }

    /// A HOME'S ROWS ARE MEASURED FROM ITS TRUNK (minimum-home rung 1, 2026-12-12). A zone's
    /// `frame` is the point its rows are measured from (the home zone's is the design's trunk):
    /// a row stands at the zone's corner + frame + offset, still kept inside the zone, so moving
    /// the trunk moves every machine with it. And on the shipped acre every home row stands where
    /// the trunk and its offset put it. Seen red 2026-12-12 with `zone_world_pos` leaving the frame
    /// out: "a row 1 m east of the trunk stands at 101 x" (for 104).
    #[test]
    fn a_homes_rows_are_measured_from_its_trunk() {
        let mut home = pos_test_home();
        home.instances = vec![
            MachineInstance { id: "near".into(), machine: "box".into(), room: "g".into(), offset: (1.0, 0.0, -2.0), rotation: 0.0, zone: "home".into(), screen_source: None, screen_size_m: None },
            // West of the trunk past the zone's edge: still kept inside, its 1 m box at the edge.
            MachineInstance { id: "past".into(), machine: "box".into(), room: "g".into(), offset: (-10.0, 0.0, 0.0), rotation: 0.0, zone: "home".into(), screen_source: None, screen_size_m: None },
        ];
        let at = |frame: (f32, f32, f32)| {
            let zones = vec![ZoneRect { id: "home".into(), origin: (100.0, 0.0, 200.0), size: (20.0, 30.0, 3.0), frame, half_turn: false }];
            home.placements(&std::collections::HashMap::new(), Some(&zones))
        };
        let placed = at((3.0, 0.0, 6.0));
        let near = placed.iter().find(|p| p.id == "near").unwrap();
        assert!((near.pos.0 - 104.0).abs() < 1e-5, "a row 1 m east of the trunk stands at {} x", near.pos.0);
        assert!((near.pos.2 - 204.0).abs() < 1e-5, "and 2 m north of it at {} z", near.pos.2);
        let past = placed.iter().find(|p| p.id == "past").unwrap();
        assert!((past.pos.0 - 100.5).abs() < 1e-5, "kept inside the zone, at {} x", past.pos.0);
        // Move the trunk 5 m east: the row moves 5 m with it.
        let moved = at((8.0, 0.0, 6.0));
        let near_moved = moved.iter().find(|p| p.id == "near").unwrap();
        assert!((near_moved.pos.0 - near.pos.0 - 5.0).abs() < 1e-5, "the row follows the trunk: {} then {}", near.pos.0, near_moved.pos.0);

        // The two-storey acre (the test fixture since 2026-12-18): every home row is its zone's
        // corner + the design's trunk + its offset.
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let ship = crate::test_homes::two_storey_ship();
        let zones = ship.zone_rects();
        let homez = zones.iter().find(|z| z.id == "home").expect("the home zone");
        let (tx, tz) = crate::test_homes::two_storey_homestead().trunk;
        assert_eq!(homez.frame, (tx, 0.0, tz), "the home zone is measured from the design's trunk");
        let layout = MachineHome::load(&data.join("machines").join("home.ron")).expect("home.ron loads");
        let placed = layout.placements(&std::collections::HashMap::new(), Some(&zones));
        let mut checked = 0;
        for inst in layout.all_instances().into_iter().filter(|i| i.zone == "home") {
            let Some(p) = placed.iter().find(|p| p.id == inst.id) else { continue };
            let def = &layout.catalog[&inst.machine];
            if def.shape == "sphere" {
                continue; // lifted by its radius
            }
            let want = (homez.origin.0 + tx + inst.offset.0, homez.origin.2 + tz + inst.offset.2);
            assert!((p.pos.0 - want.0).abs() < 1e-3 && (p.pos.2 - want.1).abs() < 1e-3, "{} stands at ({}, {}), not ({}, {})", inst.id, p.pos.0, p.pos.2, want.0, want.1);
            checked += 1;
        }
        assert!(checked > 200, "the acre's rows: {checked}");
    }

    /// A SAVE WRITES NO CATALOG AND KEEPS THE OVERRIDES (minimum-home rung 1). The types live in
    /// data/machines/catalog.ron, so a Dev save of a home writes its rows and its own `overrides`
    /// and never the resolved catalog (which would copy every type back into every file).
    #[test]
    fn a_save_writes_no_catalog_and_keeps_the_overrides() {
        let src = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("machines");
        let dir = humanity_core::test_temp::dir("save_no_catalog");
        for f in ["catalog.ron", "home_solo.ron", "ship.ron"] {
            std::fs::copy(src.join(f), dir.join(f)).unwrap();
        }
        let home = MachineHome::load(&dir.join("home_solo.ron")).expect("home_solo.ron loads");
        assert!(home.catalog.len() > 100 && home.overrides.len() >= 20, "{} types resolved, {} overrides", home.catalog.len(), home.overrides.len());
        home.save(&dir.join("home_solo.ron")).expect("saves");
        let text = std::fs::read_to_string(dir.join("home_solo.ron")).unwrap();
        assert!(!text.contains("catalog:"), "the save wrote a catalog");
        assert!(text.contains("overrides:"), "the save dropped the overrides");
        let back = MachineHome::load(&dir.join("home_solo.ron")).expect("reloads");
        assert_eq!(back.overrides.keys().collect::<Vec<_>>(), home.overrides.keys().collect::<Vec<_>>());
        let flow = |h: &MachineHome| -> f32 { h.catalog["shower"].ports.iter().map(|p| p.flow_lpm).sum() };
        assert_eq!(flow(&back), flow(&home), "the one-person shower survives the save");
        assert_eq!(back.all_instances().len(), home.all_instances().len());
    }

    /// Increment 1a (docs/design/ship-homes-and-logistics.md): the Commons' 11 rows live in
    /// data/machines/ship.ron, Commons-local. home.ron links it, so loading home.ron gives the
    /// same machines as before the split, and on the ship assembled at r0-32-0 every Commons machine
    /// stands exactly where it stood (its old absolute position). home_solo.ron links it too since
    /// 2026-11-21 (`owner`: a household's figures count only its own machines). Saving writes the household's part to the home file and the ship's part only through
    /// `save_ship_part`. Red check, run: dropping `merge_ship_machines` from `load` fails the
    /// first assertion (the Commons machines are missing).
    #[test]
    fn the_commons_machines_live_in_the_ship_file_and_merge_back_in() {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let machines = data.join("machines");
        let commons_ids = ["mushhum_c1", "mushfan_c1", "aqua_c1", "composter_c1", "mush_c1", "apoth_c1", "apoth_c2", "market_c1", "market_c2", "market_c3"];
        let merged = MachineHome::load(&machines.join("home.ron")).expect("home.ron loads");
        let ids: Vec<String> = merged.all_instances().into_iter().map(|i| i.id).collect();
        for id in commons_ids.iter().chain(["ctower_0", "ctower_8"].iter()) {
            assert!(ids.iter().any(|i| i == id), "{id} is merged in from ship.ron");
        }
        let home_only = MachineHome::load_file(&machines.join("home.ron")).expect("parses");
        assert_eq!(home_only.ship_machines.as_deref(), Some("ship.ron"));
        assert!(home_only.all_instances().iter().all(|i| i.zone == "home"), "home.ron holds only home rows");
        let ship_only = MachineHome::load_file(&machines.join("ship.ron")).expect("parses");
        // The 11 Commons rows of increment 1a (its garden and market stalls), and since increment
        // 6 the mess halls' and the recreation room's furniture beside them, in the Commons and
        // the South Commons. The connections are those between the ship's own rows: the 2 to the
        // nutrition towers, and since 2026-12-24 the 4 cables of the ship's cameras. The family
        // home's 3 power wires to the Commons were ship.ron's until increment 6 lane 1A and are
        // home.ron's now (`split_for_save`: a household's wire is the household's).
        let ship_ids: Vec<String> = ship_only.all_instances().into_iter().map(|i| i.id).collect();
        for id in commons_ids.iter().chain(["ctower_0", "ctower_8"].iter()) {
            assert!(ship_ids.iter().any(|i| i == id), "{id} is in ship.ron");
        }
        assert!(ship_only.arrays.iter().any(|a| a.zone == "commons" && a.id_prefix == "ctower"), "the Commons' nutrition towers");
        assert_eq!(ship_only.connections.len(), 6, "the 6 connections between the ship's own rows");
        // Since 2026-11-21 (game-setting-and-intro.md rung 2) also General Services' respawner and
        // bunks, and since 2026-12-22 the rest of the town centre's furniture round them (and Cabin Block A's shared respawner, until the cabins went, 2026-12-18).
        // The shared places are the file's own, and what lies under one (the station).
        let places = crate::ring_plots::SharedPlaces::load(&data).expect("shared_places.ron").places;
        let shared: Vec<&str> = places.iter().flat_map(|p| std::iter::once(&p.zone).chain(&p.below).map(|z| z.id.as_str())).collect();
        assert!(shared.contains(&"commons"), "the Commons is a shared place: {shared:?}");
        for i in ship_only.all_instances() {
            assert!(shared.contains(&i.zone.as_str()), "{} stands in {}, no shared place: {shared:?}", i.id, i.zone);
        }
        // Since 2026-11-21 (`owner`) the Commons' machines are the ship's, on the ship's own supply:
        // no household wire reaches them (home.ron's battery_7 powered three until then), and the
        // one-person homestead merges them like every other household file (it loaded without
        // them until then; this check read "the solo home loads without them, as before", and
        // failed so when home_solo.ron first named ship.ron).
        let wired: Vec<&MachineConnection> = home_only.connections.iter().filter(|c| ship_ids.contains(&c.to) || ship_ids.contains(&c.from)).collect();
        assert!(wired.is_empty(), "no household wire to the Commons: {wired:?}");
        let solo = MachineHome::load(&machines.join("home_solo.ron")).expect("home_solo.ron loads");
        let solo_ids: Vec<String> = solo.all_instances().into_iter().map(|i| i.id).collect();
        assert_eq!(solo.ship_machines.as_deref(), Some("ship.ron"), "the solo home names the ship's file");
        for id in commons_ids.iter().chain(["ctower_0", "ctower_8"].iter()) {
            assert!(solo_ids.iter().any(|i| i == id), "{id} is merged into the solo home too");
        }

        // Every Commons machine stands where it stood before the split, in the Commons: its old
        // absolute place less the seed ship's Commons corner (65, 0, 20), on the Commons wherever
        // the ring puts it (2026-12-18).
        let ship = crate::ship_structure::ShipStructure::load_and_assemble_shipped(&data, None).expect("assembles");
        let commons = ship.zones.iter().find(|z| z.id == "commons").expect("the ring has its Commons").origin;
        let placed = merged.placements(&std::collections::HashMap::new(), Some(&ship.zone_rects()));
        for (id, was) in [("mush_c1", (76.5, 0.0, 49.0)), ("aqua_c1", (76.585, 0.0, 44.0)), ("market_c1", (97.0, 0.0, 32.0)), ("market_c3", (97.0, 0.0, 60.0)), ("ctower_0", (79.0, 0.0, 44.0)), ("apoth_c2", (86.5, 0.0, 52.0))] {
            let p = placed.iter().find(|p| p.id == id).unwrap_or_else(|| panic!("{id} is placed"));
            let want = (was.0 - 65.0 + commons.0, was.1 + commons.1, was.2 - 20.0 + commons.2);
            assert!(
                (p.pos.0 - want.0).abs() < 1e-3 && (p.pos.1 - want.1).abs() < 1e-3 && (p.pos.2 - want.2).abs() < 1e-3,
                "{id} stands at {:?}, not {want:?} in the Commons",
                p.pos
            );
        }

        // Saving splits: the household part to home.ron, the ship part only via save_ship_part.
        let dir = std::env::temp_dir().join(format!(
            "hos_ship_machines_{}",
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        let mdir = dir.join("machines");
        std::fs::create_dir_all(&mdir).unwrap();
        for f in ["home.ron", "ship.ron"] {
            std::fs::copy(machines.join(f), mdir.join(f)).unwrap();
        }
        let ship_bytes = std::fs::read(mdir.join("ship.ron")).unwrap();
        let mut layout = MachineHome::load(&mdir.join("home.ron")).expect("loads");
        layout.instances.iter_mut().find(|i| i.id == "market_c2").unwrap().offset.0 = 20.0;
        layout.save(&mdir.join("home.ron")).expect("saves");
        let written = MachineHome::load_file(&mdir.join("home.ron")).expect("parses");
        assert!(written.all_instances().iter().all(|i| i.zone == "home"), "a save never copies the Commons into the home file");
        assert_eq!(written.connections.len(), home_only.connections.len(), "only the household's connections");
        assert_eq!(std::fs::read(mdir.join("ship.ron")).unwrap(), ship_bytes, "save() leaves the ship file alone");
        layout.save_ship_part(&mdir.join("home.ron")).expect("writes the ship part");
        let back = MachineHome::load(&mdir.join("home.ron")).expect("loads");
        assert_eq!(back.instances.iter().find(|i| i.id == "market_c2").unwrap().offset.0, 20.0, "the ship part was written");
        assert_eq!(back.all_instances().len(), merged.all_instances().len(), "nothing lost or doubled");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Outside the Dev mode the ship's machines are read-only (`ShipPart::locked`), because
    /// only a Dev save writes data/machines/ship.ron: an edit to a Commons stall in Normal mode
    /// would be dropped on the next load without a word (the critic's review of increment 1a).
    /// Locked, the ship's rows (an array cell too) cannot be removed, wired, unwired or given a
    /// conduit edge, while the household's own machines edit as before. Unlocked (the Dev mode)
    /// they edit freely. A layout that links no ship file has nothing to lock.
    /// Red check, run: deleting the `is_locked` guard in `remove_instance` fails the first
    /// "still there" assertion.
    #[test]
    fn the_ships_machines_are_read_only_outside_the_dev_mode() {
        let machines = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("machines");
        let mut layout = MachineHome::load(&machines.join("home.ron")).expect("home.ron loads");
        // A household's own wire to a ship row, added in the Dev mode (home.ron ships none since
        // 2026-11-21, the Commons being on the ship's own supply): locked, it is read-only too.
        assert!(layout.add_connection("battery_7", "mushhum_c1", "power"), "the Dev mode wires a ship row");
        layout.ship_part.locked = true;
        let has = |h: &MachineHome, id: &str| h.all_instances().iter().any(|i| i.id == id);
        assert!(layout.is_locked("market_c2") && layout.is_locked("ctower_0"), "a Commons row and an array cell are the ship's");
        assert!(!layout.is_locked("battery_7"), "the household's battery is not");
        assert!(layout.locked_ids().contains("ctower_8") && !layout.locked_ids().contains("battery_7"));

        layout.remove_instance("market_c2");
        assert!(has(&layout, "market_c2"), "a locked ship row is still there after a remove");
        assert!(!layout.add_connection("battery_7", "market_c1", "power"), "no new wire to a ship row");
        let to_ship = layout.connections.iter().position(|c| c.from == "battery_7" && c.to == "mushhum_c1").expect("the battery feeds the Commons humidifier");
        assert!(!layout.remove_connection(to_ship), "that wire is the ship's too");
        assert!(!layout.remove_connection_between("mushhum_c1", "battery_7"), "in either direction");
        assert!(!layout.add_conduit_edge(ConduitEnd::Machine("aqua_c1".into()), ConduitEnd::Machine("battery_7".into()), "power"));

        // The household's own machines still edit.
        let home_wire = layout.connections.iter().position(|c| !layout.connection_locked(&c.from, &c.to)).expect("a household wire");
        assert!(layout.remove_connection(home_wire), "a household wire comes out");
        assert!(layout.add_connection("battery_7", "battery_8", "power") || layout.connections.iter().any(|c| c.from == "battery_7" && c.to == "battery_8"));
        layout.remove_instance("battery_8");
        assert!(!has(&layout, "battery_8"), "a household machine is removed");

        // Dev: unlocked, the ship's rows edit.
        layout.ship_part.locked = false;
        assert!(!layout.is_locked("market_c2") && layout.locked_ids().is_empty());
        layout.remove_instance("market_c2");
        assert!(!has(&layout, "market_c2"), "in the Dev mode a ship row can be removed");

        // A self-contained file has no ship part to lock.
        // A layout that links no ship file: the one-person home's file as written with its link
        // taken off (since 2026-11-21 every shipped household file links ship.ron, the solo one
        // too, so this read the solo file as it loads and failed once it merged the ship's rows).
        let mut solo = MachineHome::load_file(&machines.join("home_solo.ron")).expect("home_solo.ron parses");
        solo.ship_machines = None;
        solo.ship_part.locked = true;
        let first = solo.instances[0].id.clone();
        assert!(!solo.is_locked(&first) && solo.locked_ids().is_empty());
    }

    /// A run between two zones measures in SHIP metres. Machine offsets are zone-local since
    /// increment 1a, so the home's battery (home-local 3, 34.2) and the Commons humidifier it
    /// feeds (Commons-local 11.5, 29) are 75 m apart on the ship, not the 10 m their offsets
    /// differ by. Then the report: a 1 kW load on pinned 12 AWG passes 2 m away in the same zone
    /// and fails once the load's zone is 500 m off, which the report only sees when it is given
    /// the zones. Red check, run: measuring `from.offset` to `to.offset` in the Conduits check
    /// again (the 1a code) fails the "fails 500 m away" assertion.
    #[test]
    fn a_run_between_zones_measures_in_ship_metres() {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let layout = MachineHome::load(&data.join("machines").join("home.ron")).expect("home.ron loads");
        // The two-storey acre beside the seed ship's Commons (`crate::test_homes`, 2026-12-18).
        let ship = crate::test_homes::two_storey_ship();
        let zones = ship.zone_rects();
        let real = layout.run_length("battery_7", "mushhum_c1", Some(&zones)).expect("both are placed");
        let expect = (73.5f32 * 73.5 + 14.8 * 14.8).sqrt(); // (3, 34.2) to (65 + 11.5, 20 + 29)
        assert!((real - expect).abs() < 0.01, "the run is {real} m, it is {expect} m on the ship");
        let frames_mixed = layout.run_length("battery_7", "mushhum_c1", None).unwrap();
        // Without the zones the offsets alone mix three frames (the trunk's, the Commons zone's
        // corner and none): far from the run on the ship.
        assert!((frames_mixed - expect).abs() > 10.0, "without the zones the offsets alone say {frames_mixed} m, near the {expect} m on the ship");

        let mut home = wired_pair(
            def_with_power(Some(MachinePower::Generator { watts: 5000.0, fuel_lph: 0.0, fuels: Vec::new() })),
            def_with_power(Some(MachinePower::Consumer { watts: 1000.0, priority: 1, idle_watts: None, average_watts: None })),
            2.0,
            Some("cu_awg12"),
        );
        let conduits = |r: BuildabilityReport| r.checks.into_iter().find(|c| c.name == "Conduits").expect("a Conduits check");
        let near = vec![
            ZoneRect { id: "home".into(), origin: (0.0, 0.0, 0.0), size: (10.0, 10.0, 3.0), frame: (0.0, 0.0, 0.0), half_turn: false },
            ZoneRect { id: "far".into(), origin: (500.0, 0.0, 0.0), size: (10.0, 10.0, 3.0), frame: (0.0, 0.0, 0.0), half_turn: false },
        ];
        assert_eq!(conduits(home.buildability_report_in(4.5, MeterBasis::default(), Some(&near))).status, CheckStatus::Pass, "2 m apart in one zone");
        home.instances[1].zone = "far".into();
        let far = conduits(home.buildability_report_in(4.5, MeterBasis::default(), Some(&near)));
        assert_eq!(far.status, CheckStatus::Fail, "500 m away a 12 AWG run drops too much: {}", far.detail);
    }

    /// Merge and split mirror each other for EVERY part of the ship's machine file: a loop, a
    /// conduit node and a conduit edge authored in the ship file go back there on a save and stay
    /// out of the home file, and the household's own node stays home. Before the fix the merge
    /// brought the ship's nodes in and the split gave every node to the home file (and dropped the
    /// ship's loops). Red check, run: returning `Vec::new()` for the ship part's conduit nodes
    /// again fails "the ship's node went back to the ship file".
    #[test]
    fn the_ships_loops_and_conduit_graph_round_trip_to_the_ship_file() {
        let src = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("machines");
        let dir = std::env::temp_dir().join(format!(
            "hos_ship_conduits_{}",
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::copy(src.join("home.ron"), dir.join("home.ron")).unwrap();
        let mut ship = MachineHome::load_file(&src.join("ship.ron")).expect("ship.ron parses");
        ship.conduit_nodes.push(ConduitNode { id: "commons_main".into(), pos: (70.0, 0.0, 30.0), tier: 0, kind: "water".into(), grid_tie: true });
        ship.conduit_edges.push(ConduitEdge { from: ConduitEnd::Node("commons_main".into()), to: ConduitEnd::Machine("aqua_c1".into()), kind: "water".into() });
        ship.loops.push(HomeLoop { name: "Commons water".into(), demand: "d".into(), supply: "s".into(), closes: true, weakest: false, note: String::new(), food_demand_kcal: None, meter: None });
        ship.write_ron(&dir.join("ship.ron")).unwrap();

        let mut layout = MachineHome::load(&dir.join("home.ron")).expect("loads merged");
        assert!(layout.conduit_nodes.iter().any(|n| n.id == "commons_main") && layout.loops.iter().any(|l| l.name == "Commons water"), "merged in");
        layout.conduit_nodes.push(ConduitNode { id: "home_main".into(), pos: (5.0, 0.0, 5.0), tier: 0, kind: "water".into(), grid_tie: false });
        layout.save(&dir.join("home.ron")).expect("saves the household part");
        layout.save_ship_part(&dir.join("home.ron")).expect("saves the ship part");

        let ship_back = MachineHome::load_file(&dir.join("ship.ron")).expect("parses");
        let home_back = MachineHome::load_file(&dir.join("home.ron")).expect("parses");
        assert!(ship_back.conduit_nodes.iter().any(|n| n.id == "commons_main"), "the ship's node went back to the ship file");
        assert!(!home_back.conduit_nodes.iter().any(|n| n.id == "commons_main"), "and not into the home file");
        assert_eq!(ship_back.conduit_edges.len(), 1, "the ship's edge went back to the ship file");
        assert!(ship_back.loops.iter().any(|l| l.name == "Commons water"), "the ship's loop went back to the ship file");
        assert!(!home_back.loops.iter().any(|l| l.name == "Commons water"), "and not into the home file");
        assert!(home_back.conduit_nodes.iter().any(|n| n.id == "home_main"), "the household's own node stays home");
        assert!(!ship_back.conduit_nodes.iter().any(|n| n.id == "home_main"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// NO HOUSEHOLD OVERRIDES A TYPE THE SHIP PLACES (minimum-home rung 1, 2026-12-12; before it,
    /// ship homes increment 6 held every type two files defined to be the same, field for field).
    /// Every type is defined once, in data/machines/catalog.ron, so a chair is the same chair in the
    /// Commons, the family home, the one-person home and the cell home by construction. What can still
    /// split is an override: a household file's `overrides` win over the ship's rows too once the
    /// ship file is merged in (`merge_ship_machines`), so a household that overrode the tent
    /// humidifier would change the Commons' humidifier in its own game only. So no file that merges
    /// ship.ron overrides a type ship.ron places, and ship.ron's every row resolves.
    ///
    /// Seen red 2026-12-12 with home_solo.ron's override of `humidifier` renamed to
    /// `tent_humidifier`: "home_solo.ron overrides tent_humidifier, which the ship places".
    #[test]
    fn no_household_overrides_a_type_the_ship_places() {
        let machines = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("machines");
        let ship = MachineHome::load_file(&machines.join("ship.ron")).expect("ship.ron parses");
        let placed: std::collections::BTreeSet<String> = ship.all_instances().into_iter().map(|i| i.machine).collect();
        assert!(placed.len() >= 10, "the Commons' types: {placed:?}");
        for i in ship.all_instances() {
            assert!(ship.catalog.contains_key(&i.machine), "ship.ron's {} is a {} the catalog does not define", i.id, i.machine);
        }
        let mut merging = 0;
        for f in ["home_cell.ron", "home.ron", "home_solo.ron"] {
            let home = MachineHome::load_file(&machines.join(f)).unwrap_or_else(|| panic!("{f} parses"));
            if home.ship_machines.as_deref() != Some("ship.ron") {
                continue;
            }
            merging += 1;
            for t in home.overrides.keys() {
                assert!(!placed.contains(t), "{f} overrides {t}, which the ship places");
            }
        }
        assert_eq!(merging, 3, "every household file merges the ship's");
    }

    /// A HOUSEHOLD'S METERS COUNT ONLY ITS OWN MACHINES, AND THE SHIP'S ARE COUNTED AS THE SHIP'S
    /// (2026-11-21, `owner`). In every household file that merges data/machines/ship.ron: a row in
    /// a ship zone is the ship's and every other the household's (the rule the save splits by),
    /// the power meter charges none of the ship's rows and exactly the household's, the ship's
    /// share counts the ship's rows and what they draw, and a file that links no ship file is all
    /// the household's.
    ///
    /// The home pod's rows (zone "home-pod", 2026-12-18) are the household's too: seen red that day
    /// with `is_ship_zone` true for every zone but "home", as the pod went in: "home_cell.ron: the
    /// ship's rows are its shared zones' rows" (the pod's rows among them) (and the engine's day soak found the pod's
    /// battery on the ship's feed, its smelter and workbench off the Home page).
    ///
    /// Seen red 2026-11-21 with `owner_of` calling every row the household's (the figures as they
    /// added up before): "home.ron: the ship's rows are its shared zones' rows". The same run
    /// failed `buildability_seed_home_power_circuit_is_connected` and
    /// `home_solo_variant_power_circuit_is_connected` ("3 load(s) not wired to any generator:
    /// mushhum_c1, mushfan_c1, aqua_c1": the Commons' loads asked of a household's circuit) and the
    /// family Energy loop's check (the meter at 23.99 kWh/day, the Commons' loads charged).
    #[test]
    fn a_households_meters_count_only_its_own_machines_and_the_ships_are_the_ships() {
        let machines = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("machines");
        let station = MeterBasis { life_support_on_grid: false, recorded: None };
        for file in ["home_cell.ron", "home.ron", "home_solo.ron"] {
            let home = MachineHome::load(&machines.join(file)).unwrap_or_else(|| panic!("{file} loads"));
            let all = home.all_instances();
            let ship: Vec<&MachineInstance> = all.iter().filter(|i| home.owner_of(i) == Owner::Ship).collect();
            let own_zone = |z: &str| z == "home" || z == crate::ship_structure::HOME_POD_ZONE_ID;
            assert!(ship.iter().all(|i| !own_zone(&i.zone)) && all.iter().filter(|i| !own_zone(&i.zone)).count() == ship.len(), "{file}: the ship's rows are its shared zones' rows");
            // The home pod's rows (zone "home-pod", under the plot: home-grid.md section 3) are the
            // household's, and the save keeps them in its own file.
            let pod: Vec<&MachineInstance> = all.iter().filter(|i| i.zone == crate::ship_structure::HOME_POD_ZONE_ID).collect();
            if file == "home_cell.ron" {
                assert!(!pod.is_empty(), "{file}: the home pod has machines");
            }
            let kept = home.household_rows();
            for i in &pod {
                assert_eq!(home.owner_of(i), Owner::Household, "{file}: the home pod's {} is the household's", i.id);
                assert!(kept.instances.iter().any(|k| k.id == i.id), "{file}: the save sends the home pod's {} to the ship's file", i.id);
            }
            assert!(ship.iter().any(|i| i.id == "ctower_0") && ship.iter().any(|i| i.id == "respawn_pod_gs"), "{file}: the Commons garden and General Services' pod are the ship's");
            assert_eq!(home.owner_of_id("ctower_0"), Some(Owner::Ship), "{file}");
            if let Some(power) = home.utility_meters(4.5, station).into_iter().find(|m| m.utility == "power") {
                for s in &power.sources {
                    assert_eq!(home.owner_of_id(&s.id), Some(Owner::Household), "{file}: the power meter charges the ship's {}", s.id);
                }
                let own: f32 = home
                    .instances_of(Owner::Household)
                    .iter()
                    .filter_map(|i| home.catalog.get(&i.machine).map(|d| home.grid_day_draw(i, d, station).watts))
                    .sum::<f32>()
                    * 24.0
                    / 1000.0;
                assert!((power.demand - own).abs() < 1e-3, "{file}: the meter's {:.3} kWh/day is the household's own {own:.3}", power.demand);
            }
            let share = home.ship_share(station);
            let drawn: f32 = ship.iter().filter_map(|i| home.catalog.get(&i.machine).map(|d| home.day_draw(i, d, None).watts)).sum::<f32>() * 24.0 / 1000.0;
            assert_eq!(share.machines, ship.len(), "{file}: the ship's share counts the ship's rows");
            assert!(share.power_kwh_day > 1.0 && (share.power_kwh_day - drawn).abs() < 1e-3, "{file}: the ship's machines draw {drawn:.3} kWh/day, its share says {:.3}", share.power_kwh_day);
        }
        // A self-contained file: every row is its own.
        let mut alone = MachineHome::load_file(&machines.join("home_solo.ron")).expect("parses");
        alone.ship_machines = None;
        assert!(alone.all_instances().iter().all(|i| alone.owner_of(i) == Owner::Household), "a file that links no ship file is all the household's");
    }

    /// A HOUSEHOLD WIRE TO A SHIP ROW STAYS WITH THE HOUSEHOLD (ship homes increment 6, lane 1A).
    /// The family home's battery bank powers the Commons' tent humidifier, CO2 fan and fish tank
    /// pump. Those three wires are home.ron's: a Dev save of the family layout writes them to
    /// home.ron and none to ship.ron, the save's household rows keep them through a round trip,
    /// and the cell home, which merges ship.ron too, has no connection naming a machine it lacks
    /// (the wires used to be ship.ron's, so every cabin carried three wires from a battery_7 it
    /// did not have; the cabins went 2026-12-18).
    ///
    /// Seen red 2026-10-12 with `split_for_save` sending every wire that touches a ship row to the
    /// ship file (the code before lane 1A): "battery_7 -> mushhum_c1 went into ship.ron".
    ///
    /// Since 2026-11-21 the Commons' machines are the ship's, on the ship's own supply (`owner`),
    /// and home.ron ships no wire to them; the rule still holds for a wire a household adds itself
    /// (in the Dev mode), so the test adds the same three to the loaded family layout first.
    #[test]
    fn a_household_wire_to_a_ship_row_stays_with_the_household() {
        let src = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("machines");
        let dir = humanity_core::test_temp::dir("household_wire");
        for f in ["home.ron", "ship.ron", "home_cell.ron"] {
            std::fs::copy(src.join(f), dir.join(f)).unwrap();
        }
        let wires = [("battery_7", "mushhum_c1"), ("battery_7", "mushfan_c1"), ("battery_7", "aqua_c1")];
        let has = |h: &MachineHome, (from, to): (&str, &str)| h.connections.iter().filter(|c| c.from == from && c.to == to).count();
        // A Dev save of the family layout: the household's part and the ship's part.
        let mut layout = MachineHome::load(&dir.join("home.ron")).expect("home.ron loads merged");
        for (from, to) in wires {
            assert!(layout.add_connection(from, to, "power"), "the household wires {from} -> {to}");
        }
        layout.save(&dir.join("home.ron")).expect("saves the household's part");
        layout.save_ship_part(&dir.join("home.ron")).expect("saves the ship's part");
        let home_back = MachineHome::load_file(&dir.join("home.ron")).expect("parses");
        let ship_back = MachineHome::load_file(&dir.join("ship.ron")).expect("parses");
        for w in wires {
            assert_eq!(has(&ship_back, w), 0, "{} -> {} went into ship.ron", w.0, w.1);
            assert_eq!(has(&home_back, w), 1, "{} -> {} is the family home's, once", w.0, w.1);
        }
        assert!(ship_back.connections.iter().all(|c| !c.from.starts_with("battery")), "no battery wire in ship.ron: {:?}", ship_back.connections);
        // The character's save keeps them: household rows out and back in.
        let rows = layout.household_rows();
        for w in wires {
            let saved = rows.connections.iter().filter(|c| c.from == w.0 && c.to == w.1).count();
            assert_eq!(saved, 1, "{} -> {} is one of the household's saved rows", w.0, w.1);
        }
        let mut again = MachineHome::load(&dir.join("home.ron")).expect("loads");
        again.set_household_rows(rows);
        for w in wires {
            assert_eq!(has(&again, w), 1, "{} -> {} comes back once from the save", w.0, w.1);
        }
        // The cell home merges ship.ron and names nothing it lacks.
        let cell = MachineHome::load(&dir.join("home_cell.ron")).expect("home_cell.ron loads merged");
        let ids: std::collections::HashSet<String> = cell.all_instances().into_iter().map(|i| i.id).collect();
        for c in &cell.connections {
            assert!(ids.contains(&c.from) && ids.contains(&c.to), "the cell home's wire {} -> {} names a machine it does not have", c.from, c.to);
        }
    }

    /// EVERY FLEET STORE HAS ITS SERVING COUNTER (ship homes increment 6, plan 3.3 and 3.8): each
    /// food store of data/food/ship_stores.ron stands where a player takes a meal at a counter, so
    /// each has a `serving_counter` row in data/machines/ship.ron within 1.5 m of it (measured to
    /// the counter's footprint, its size turned with its rotation), in ship metres: the store's
    /// place (a zone, or a labelled volume in one) and spot, the counter's zone and offset. E at
    /// the counter (lane 1D) then asks the store a player stands at.
    ///
    /// Seen red 2026-10-12 with the Commons' counter moved 3 m east (x 4.6 for 1.6): "the store
    /// mess-hall-stores at (67.0, 22.0) has no serving counter within 1.5 m (the nearest is 1.78
    /// m off)".
    #[test]
    fn every_fleet_store_has_its_serving_counter() {
        #[derive(serde::Deserialize)]
        struct Store {
            id: String,
            place: String,
            spot: (f32, f32),
        }
        #[derive(serde::Deserialize)]
        struct Stores {
            stores: Vec<Store>,
        }
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let stores: Stores = ron::from_str(&std::fs::read_to_string(data.join("food/ship_stores.ron")).unwrap()).expect("ship_stores.ron parses");
        assert!(stores.stores.len() >= 2, "the Commons' store and the South Commons'");
        let ship = crate::ship_structure::ShipStructure::load_ship_file(&data).expect("the ship file loads");
        // A room id's min corner, ship metres (x, z): a zone, or a labelled volume in one.
        let place = |id: &str| -> Option<(f32, f32)> {
            ship.zones.iter().find(|z| z.id == id).map(|z| (z.origin.0, z.origin.2)).or_else(|| {
                ship.zones.iter().find_map(|z| z.body.zones.iter().find(|v| v.id == id).map(|v| (z.origin.0 + v.origin.0, z.origin.2 + v.origin.2)))
            })
        };
        let rows = MachineHome::load_file(&data.join("machines/ship.ron")).expect("ship.ron parses");
        let counters: Vec<(String, (f32, f32), (f32, f32))> = rows
            .all_instances()
            .into_iter()
            .filter(|i| i.machine == "serving_counter")
            .map(|i| {
                let size = rows.catalog["serving_counter"].size;
                let turned = (i.rotation.rem_euclid(180.0) - 90.0).abs() < 1.0;
                let (w, d) = if turned { (size.2, size.0) } else { (size.0, size.2) };
                let (ox, oz) = place(&i.zone).unwrap_or_else(|| panic!("counter {} stands in zone {}, which is not a zone", i.id, i.zone));
                let (cx, cz) = (ox + i.offset.0, oz + i.offset.2);
                (i.id, (cx - w * 0.5, cz - d * 0.5), (cx + w * 0.5, cz + d * 0.5))
            })
            .collect();
        assert!(!counters.is_empty(), "ship.ron places serving counters");
        for s in &stores.stores {
            let (ox, oz) = place(&s.place).unwrap_or_else(|| panic!("store {} names place {}, which is not a room of the ship", s.id, s.place));
            let at = (ox + s.spot.0, oz + s.spot.1);
            let off = |lo: (f32, f32), hi: (f32, f32)| {
                let dx = (lo.0 - at.0).max(0.0).max(at.0 - hi.0);
                let dz = (lo.1 - at.1).max(0.0).max(at.1 - hi.1);
                (dx * dx + dz * dz).sqrt()
            };
            let nearest = counters.iter().map(|(_, lo, hi)| off(*lo, *hi)).fold(f32::INFINITY, f32::min);
            assert!(
                nearest <= 1.5,
                "the store {} at ({:.1}, {:.1}) has no serving counter within 1.5 m (the nearest is {nearest:.2} m off)",
                s.id,
                at.0,
                at.1
            );
        }
        // And the other way round: whoever stands at a counter, at its middle or either end, has a store in reach, or its card
        // offers a meal nobody can take (the mall's seven did until 2026-12-28, BUG-849).
        for (id, lo, hi) in &counters {
            for x in [lo.0, (lo.0 + hi.0) * 0.5, hi.0] {
                let near = stores.stores.iter().filter_map(|s| place(&s.place).map(|o| glam::Vec2::new(o.0 + s.spot.0 - x, o.1 + s.spot.1 - (lo.1 + hi.1) * 0.5).length())).fold(f32::INFINITY, f32::min);
                assert!(near < crate::moves::INTERACT_REACH_M - 0.5, "at x {x:.1} of counter {id} the nearest store is {near:.1} m off");
            }
        }
    }

    /// v0.525/v0.538: in SHIP mode (zones=None) placements() resolves room center + offset,
    /// floor-relative y, lifts spheres, and SKIPS a machine whose room has no geometry.
    #[test]
    fn placements_ship_mode_is_room_relative_and_skips() {
        let home = pos_test_home();
        let mut rooms = std::collections::HashMap::new();
        rooms.insert("garage".to_string(), RoomGeom { center_x: 10.0, center_z: 20.0, floor_y: 5.0, ceiling_y: 8.0 });
        let placed = home.placements(&rooms, None);
        assert_eq!(placed.len(), 2, "the machine in an unknown room is skipped in ship mode");
        let b = placed.iter().find(|p| p.id == "b1").unwrap();
        assert_eq!(b.pos, (11.0, 5.0, 22.0), "box at center+offset, floor-relative");
        let s = placed.iter().find(|p| p.id == "s1").unwrap();
        assert_eq!(s.pos, (10.0, 5.5, 20.0), "sphere lifted by its radius to rest on the floor");
        assert_eq!(s.floor_y, 5.0);
    }

    #[test]
    fn conduit_graph_nodes_edges_and_pruning() {
        let mut home = pos_test_home();
        let ids: Vec<String> = home.all_instances().into_iter().map(|i| i.id).collect();
        assert!(ids.len() >= 2);
        let nid = home.add_conduit_node((10.0, 1.0, 10.0), "water");
        assert_eq!(home.conduit_nodes.len(), 1);
        // machine -> node, node -> machine
        assert!(home.add_conduit_edge(ConduitEnd::Machine(ids[0].clone()), ConduitEnd::Node(nid.clone()), "water"));
        assert!(home.add_conduit_edge(ConduitEnd::Node(nid.clone()), ConduitEnd::Machine(ids[1].clone()), "water"));
        assert_eq!(home.conduit_edges.len(), 2);
        // refuse self / dead-endpoint / duplicate
        assert!(!home.add_conduit_edge(ConduitEnd::Node(nid.clone()), ConduitEnd::Node(nid.clone()), "water"));
        assert!(!home.add_conduit_edge(ConduitEnd::Node("nope".into()), ConduitEnd::Machine(ids[0].clone()), "water"));
        assert!(!home.add_conduit_edge(ConduitEnd::Machine(ids[0].clone()), ConduitEnd::Node(nid.clone()), "water"));
        assert!(home.move_conduit_node(&nid, (12.0, 1.5, 12.0)));
        assert_eq!(home.conduit_nodes[0].pos, (12.0, 1.5, 12.0));
        // removing the node prunes both edges; removing a machine prunes its edge too
        home.remove_conduit_node(&nid);
        assert_eq!(home.conduit_nodes.len(), 0);
        assert!(home.conduit_edges.is_empty(), "edges touching the node are pruned");
        let n2 = home.add_conduit_node((5.0, 1.0, 5.0), "power");
        assert!(home.add_conduit_edge(ConduitEnd::Machine(ids[0].clone()), ConduitEnd::Node(n2), "power"));
        home.remove_instance(&ids[0]);
        assert!(home.conduit_edges.is_empty(), "removing a machine prunes its conduit edges");
    }

    /// v0.538: in BOX mode (box_mode=true) offset is ABSOLUTE world x/z, NOTHING is skipped on a
    /// stale room id, floor/ceiling come from the box, and a sphere still lifts off floor 0.
    #[test]
    fn placements_box_mode_is_absolute_and_never_skips() {
        let home = pos_test_home();
        let rooms = std::collections::HashMap::new(); // empty -- box mode must not depend on it
        let placed = home.placements(&rooms, Some(&one_zone(55.0, 89.0, 3.0)));
        assert_eq!(placed.len(), 3, "box mode skips nothing -- all three render");
        let b = placed.iter().find(|p| p.id == "b1").unwrap();
        assert_eq!(b.pos, (1.0, 0.0, 2.0), "box at its absolute offset, y on the box floor");
        assert_eq!(b.floor_y, 0.0);
        assert_eq!(b.ceiling_y, 3.0, "ceiling from the box height");
        let s = placed.iter().find(|p| p.id == "s1").unwrap();
        // offset (0,0,0) clamps to (0.5, _, 0.5), the radius, so the ball is inside the box; it lifts by
        // its radius 0.5.
        assert!((s.pos.0 - 0.5).abs() < 1e-5 && (s.pos.2 - 0.5).abs() < 1e-5);
        assert!((s.pos.1 - 0.5).abs() < 1e-5, "sphere rests on floor 0 lifted by its radius");
    }

    /// 2026-11-14: a piece's FOOTPRINT is kept inside its zone, not its centre a flat 0.3 m in, so a
    /// thin piece stands flush against the zone's edge (a mirror on the shell). Red with the old
    /// clamp: the 0.03 m deep mirror written at x 54.985 was drawn at 54.7, 0.285 m out in the air.
    #[test]
    fn a_thin_piece_stands_flush_against_the_zones_edge() {
        let mut home = pos_test_home();
        let mut mirror = test_def("box");
        mirror.size = (0.6, 0.8, 0.03);
        home.catalog.insert("mirror".to_string(), mirror);
        let at = |id: &str, rotation: f32| MachineInstance { id: id.into(), machine: "mirror".into(), room: "g".into(), offset: (54.985, 1.1, 30.0), rotation, zone: "home".into(), screen_source: None, screen_size_m: None };
        // Turned a quarter, its 0.03 m depth runs along x: flush. Unturned, its 0.6 m width runs
        // along x, so it is kept 0.3 m in, its edge on the zone's.
        home.instances = vec![at("turned", 90.0), at("square", 0.0)];
        let placed = home.placements(&std::collections::HashMap::new(), Some(&one_zone(55.0, 89.0, 3.0)));
        let x = |id: &str| placed.iter().find(|p| p.id == id).unwrap().pos.0;
        assert!((x("turned") - 54.985).abs() < 1e-4, "a thin piece stands where it is written, flush: {}", x("turned"));
        assert!((x("square") - 54.7).abs() < 1e-4, "a wide piece is kept inside by its half width: {}", x("square"));
        assert_eq!(plan_half_extents("cylinder", (0.4, 1.0, 9.0), 33.0), (0.4, 0.4), "a cylinder reaches its radius every way");
    }

    /// v0.538: a negative legacy offset (a real shipped value) still RESOLVES (visible) in box mode,
    /// clamped into the box footprint rather than dropped.
    #[test]
    fn placements_box_mode_clamps_negative_offsets_into_the_box() {
        let mut home = pos_test_home();
        home.instances = vec![MachineInstance { id: "solar".into(), machine: "box".into(), room: "garage".into(), offset: (-7.0, 0.0, -22.0), rotation: 0.0, zone: "home".into(), screen_source: None, screen_size_m: None }];
        let placed = home.placements(&std::collections::HashMap::new(), Some(&one_zone(55.0, 89.0, 3.0)));
        assert_eq!(placed.len(), 1, "a negative-offset machine is visible, not skipped");
        assert!((placed[0].pos.0 - 0.5).abs() < 1e-5, "negative x clamps to the near edge, its 1 m box inside the box");
        assert!((placed[0].pos.2 - 0.5).abs() < 1e-5, "negative z clamps to the near edge, its 1 m box inside the box");
    }

    /// v0.538: the shipped home.ron renders EVERY machine in box mode (the direct regression test for
    /// the room-id-mismatch breakage -- placed count == all_instances count, nothing skipped).
    #[test]
    fn shipped_home_renders_all_machines_in_box_mode() {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT"))
            .join("data")
            .join("machines")
            .join("home.ron");
        let home = MachineHome::load(&path).expect("home.ron parses");
        let placed = home.placements(&std::collections::HashMap::new(), Some(&one_zone(55.0, 89.0, 3.0)));
        assert_eq!(placed.len(), home.all_instances().len(), "box mode skips nothing -- the seed home renders fully");
    }

    /// v0.639: the shipped home.ron has EXACTLY ONE "drone_hangar" instance, and it resolves to a
    /// real placement in box mode -- the same lookup `lib.rs::hangar_placement` performs each frame
    /// to park the mining-drone visual on the pad. This is the renderer-free half of the dock/undock
    /// feature: it proves the hangar the drone docks at actually exists and resolves, independent of
    /// wgpu/the live ECS Drone state (which needs a real World + can't run in this pure data module).
    #[test]
    fn shipped_home_has_one_resolvable_drone_hangar() {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT"))
            .join("data")
            .join("machines")
            .join("home.ron");
        let home = MachineHome::load(&path).expect("home.ron parses");
        let hangars: Vec<_> = home.all_instances().into_iter().filter(|i| i.machine == "drone_hangar").collect();
        assert_eq!(hangars.len(), 1, "v1 assumes exactly one drone hangar; update the visual's doc comment if this ever changes");
        let hangar_id = hangars[0].id.clone();
        // Box mode (the live HomeStructure home) never skips a machine, so this must resolve.
        let placed = home.placements(&std::collections::HashMap::new(), Some(&one_zone(55.0, 89.0, 3.0)));
        let hangar_placement = placed.iter().find(|p| p.id == hangar_id).expect("drone hangar resolves to a placement");
        assert_eq!(hangar_placement.shape, "box", "the hangar pad renders as its authored box shape");
    }

    /// v0.527: palette_categories groups the catalog by `category`, sorted, with every machine a home
    /// can place in exactly one category -- the data the footer placement palette renders.
    #[test]
    fn palette_groups_catalog_by_category() {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT"))
            .join("data")
            .join("machines")
            .join("home.ron");
        let home = MachineHome::load(&path).expect("home.ron parses");
        let cats = home.palette_categories();
        let total: usize = cats.iter().map(|(_, items)| items.len()).sum();
        let shared: Vec<&String> = home.catalog.iter().filter(|(_, d)| d.shared).map(|(id, _)| id).collect();
        assert_eq!(shared, ["dock_printer"], "the ship's own, which no home places");
        assert_eq!(total, home.catalog.len() - shared.len(), "every machine appears in exactly one category");
        let power = cats.iter().find(|(c, _)| c == "Power").expect("a Power category");
        assert!(power.1.iter().any(|(id, _)| id == "solar_panel"), "solar panel is under Power");
        let names: Vec<String> = cats.iter().map(|(c, _)| c.clone()).collect();
        let mut sorted = names.clone();
        sorted.sort();
        assert_eq!(names, sorted, "categories are sorted alphabetically");
    }

    /// v0.522 fix C: save() is deterministic -- the same home saved twice produces byte-identical
    /// output. Before the BTreeMap switch the HashMap catalog reshuffled on every save, producing
    /// a meaningless whole-file diff and breaking the home-design parity (clean round-trip) rule.
    #[test]
    fn save_is_deterministic() {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT"))
            .join("data")
            .join("machines")
            .join("home.ron");
        let home = MachineHome::load(&path).expect("home.ron parses");
        let a = std::env::temp_dir().join(format!("humanity_home_det_a_{}.ron", std::process::id()));
        let b = std::env::temp_dir().join(format!("humanity_home_det_b_{}.ron", std::process::id()));
        home.save(&a).expect("save a");
        home.save(&b).expect("save b");
        let ta = std::fs::read_to_string(&a).unwrap();
        let tb = std::fs::read_to_string(&b).unwrap();
        assert_eq!(ta, tb, "two saves of the same home must be byte-identical");
        // And a reload then re-save is identical too (round-trip stability).
        let reloaded = MachineHome::load(&a).expect("reload");
        let c = std::env::temp_dir().join(format!("humanity_home_det_c_{}.ron", std::process::id()));
        reloaded.save(&c).expect("save c");
        assert_eq!(ta, std::fs::read_to_string(&c).unwrap(), "reload+save round-trips byte-identically");
        let _ = std::fs::remove_file(&a);
        let _ = std::fs::remove_file(&b);
        let _ = std::fs::remove_file(&c);
    }

    /// v0.525 fix: save() preserves the existing file's leading comment block (the authored design
    /// header), so an in-game save no longer strips the documentation (the regression that degraded
    /// the shipped home.ron).
    #[test]
    fn save_preserves_the_leading_design_header() {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT"))
            .join("data")
            .join("machines")
            .join("home.ron");
        let home = MachineHome::load(&path).expect("home.ron parses");
        let tmp = std::env::temp_dir().join(format!("humanity_home_header_{}.ron", std::process::id()));
        home.save(&tmp).expect("first save");
        // Prepend a sentinel design note to the leading comment block, then reload + re-save.
        let with_note = format!("// SENTINEL_KEEP_ME design note\n{}", std::fs::read_to_string(&tmp).unwrap());
        std::fs::write(&tmp, with_note).unwrap();
        let reloaded = MachineHome::load(&tmp).expect("reload with the sentinel note");
        reloaded.save(&tmp).expect("re-save");
        let after = std::fs::read_to_string(&tmp).unwrap();
        assert!(after.contains("SENTINEL_KEEP_ME"), "the leading design header survives a save");
        // And the data still round-trips intact.
        let back = MachineHome::load(&tmp).expect("reload after re-save");
        assert_eq!(back.catalog.len(), home.catalog.len());
        let _ = std::fs::remove_file(&tmp);
    }

    // -- v0.605 wiring Stage 2: ports + the Conduits buildability check --------------------------

    /// A two-machine home wired source -> load, machines `gap` metres apart on a single power run.
    fn wired_pair(src: MachineDef, load: MachineDef, gap: f32, spec: Option<&str>) -> MachineHome {
        let mut catalog = BTreeMap::new();
        catalog.insert("src".to_string(), src);
        catalog.insert("load".to_string(), load);
        MachineHome {
            ship_machines: None,
            ship_part: Default::default(),
            overrides: Default::default(),
            catalog,
            instances: vec![
                MachineInstance { id: "s1".into(), machine: "src".into(), room: "g".into(), offset: (0.0, 0.0, 0.0), rotation: 0.0, zone: "home".into(), screen_source: None, screen_size_m: None },
                MachineInstance { id: "l1".into(), machine: "load".into(), room: "g".into(), offset: (gap, 0.0, 0.0), rotation: 0.0, zone: "home".into(), screen_source: None, screen_size_m: None },
            ],
            arrays: Vec::new(),
            connections: vec![MachineConnection {
                from: "s1".into(),
                to: "l1".into(),
                kind: "power".into(),
                spec: spec.map(|s| s.to_string()),
                under_floor: false,
            }],
            loops: Vec::new(),
            conduit_nodes: Vec::new(),
            conduit_edges: Vec::new(),
            screen_walls: Vec::new(),
            grown: Default::default(),
            paid: Default::default(),
}
    }

    /// derive_ports infers an electrical port from the `power` role, explicit ports override it, and
    /// the load helper sums IN + bidirectional electrical ports.
    #[test]
    fn derive_ports_infers_from_power_and_explicit_wins() {
        let consumer = def_with_power(Some(MachinePower::Consumer { watts: 200.0, priority: 1, idle_watts: None, average_watts: None }));
        assert_eq!(consumer.derive_ports().len(), 1, "a consumer infers one IN port");
        assert_eq!(consumer.electrical_load_watts(), 200.0);
        let panel = def_with_power(Some(MachinePower::Solar { peak_watts: 1000.0, average_watts: None }));
        assert_eq!(panel.electrical_supply_watts(), 1000.0, "a panel supplies, draws nothing");
        assert_eq!(panel.electrical_load_watts(), 0.0);
        // Explicit ports win over the power-role inference.
        let mut explicit = test_def("box");
        explicit.ports =
            vec![humanity_core::utilities::Port::fluid_in(humanity_core::utilities::Utility::Water, 14.0), humanity_core::utilities::Port::elec_in(50.0)];
        assert_eq!(explicit.derive_ports().len(), 2, "explicit ports are used verbatim");
        assert_eq!(explicit.electrical_load_watts(), 50.0, "only the electrical IN port counts as load");
        // A declared port that is not electrical leaves the power role's own: a printer takes beads and
        // still draws its 5 kW.
        let mut printer = def_with_power(Some(MachinePower::Consumer { watts: 5000.0, priority: 5, idle_watts: Some(0.0), average_watts: None }));
        printer.ports = vec![humanity_core::utilities::Port::beads(PortDir::In)];
        assert_eq!((printer.derive_ports().len(), printer.electrical_load_watts()), (2, 5000.0), "a bead port and the power one");
    }

    /// THE SHIPPED HOMES' PRINTERS ARE ON THE BEAD PIPE, and one cut off it is named: pull the plastic
    /// printer's pipe and it alone is off, and the check says so; a pipe through a junction counts.
    ///
    /// Seen red 2026-12-22 with home_cell.ron's lines left out: "home_cell.ron: no pipe reaches".
    #[test]
    fn a_bead_pipe_reaches_every_printer_and_one_cut_off_is_named() {
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("machines");
        for file in ["home.ron", "home_solo.ron", "home_cell.ron"] {
            let mut home = MachineHome::load(&dir.join(file)).unwrap_or_else(|| panic!("data/machines/{file} loads"));
            let all = home.all_instances();
            let takes = all.iter().filter(|i| home.catalog[&i.machine].beads(PortDir::In)).count();
            assert!(takes >= 4, "{file}: only {takes} machines take beads");
            let off = home.off_the_bead_pipe(&all);
            assert!(off.is_empty(), "{file}: no pipe reaches {off:?}");
            assert_eq!(home.bead_pipe_check(&all).map(|c| c.status), Some(CheckStatus::Pass), "{file}");

            let printer = all.iter().find(|i| i.machine == "plastic_printer").expect("a plastic printer").id.clone();
            home.connections.retain(|c| c.kind != "beads" || (c.to != printer && c.from != printer));
            let off = home.off_the_bead_pipe(&all);
            assert!(off.contains(&printer), "{file}: the printer with no pipe is off it: {off:?}");
            let check = home.bead_pipe_check(&all).expect("a home with printers has the check");
            assert!(check.status == CheckStatus::Warn && check.detail.contains(&printer), "{file}: {}", check.detail);

            let maker = all.iter().find(|i| i.machine == "refinery").expect("a refinery").id.clone();
            let edge = |from: ConduitEnd, to: ConduitEnd| ConduitEdge { from, to, kind: "beads".into() };
            home.conduit_edges.push(edge(ConduitEnd::Machine(maker), ConduitEnd::Node("tee".into())));
            home.conduit_edges.push(edge(ConduitEnd::Node("tee".into()), ConduitEnd::Machine(printer.clone())));
            assert!(!home.off_the_bead_pipe(&all).contains(&printer), "{file}: a pipe through a junction reaches it");
        }
    }

    /// A modest load over a short run auto-sizes to the lightest copper and PASSES the Conduits check.
    #[test]
    fn buildability_conduits_autosize_passes() {
        let home = wired_pair(
            def_with_power(Some(MachinePower::Solar { peak_watts: 1000.0, average_watts: None })),
            def_with_power(Some(MachinePower::Consumer { watts: 120.0, priority: 1, idle_watts: None, average_watts: None })),
            2.0,
            None,
        );
        let report = home.buildability_report(4.5, MeterBasis::default());
        let conduit = report.checks.iter().find(|c| c.name == "Conduits").expect("a Conduits check exists");
        assert_eq!(conduit.status, CheckStatus::Pass, "120 W over 2 m auto-sizes: {}", conduit.detail);
    }

    /// A pinned, undersized cable feeding a heavy load FAILS -- "not all cables can handle all power".
    #[test]
    fn buildability_conduits_undersized_pinned_cable_fails() {
        let home = wired_pair(
            def_with_power(Some(MachinePower::Generator { watts: 5000.0, fuel_lph: 0.0, fuels: Vec::new() })),
            def_with_power(Some(MachinePower::Consumer { watts: 3000.0, priority: 1, idle_watts: None, average_watts: None })),
            1.0,
            Some("cu_awg14"), // 15 A cable; 3000 W @ 120 V = 25 A -> over ampacity
        );
        let report = home.buildability_report(4.5, MeterBasis::default());
        let conduit = report.checks.iter().find(|c| c.name == "Conduits").expect("a Conduits check exists");
        assert_eq!(conduit.status, CheckStatus::Fail, "25 A on a 15 A cable fails: {}", conduit.detail);
    }

    /// A pinned cable id that isn't in the registry FAILS the check (an AI/hand edit can't reference a
    /// nonexistent cable and have it silently pass).
    #[test]
    fn buildability_conduits_unknown_cable_id_fails() {
        let home = wired_pair(
            def_with_power(Some(MachinePower::Generator { watts: 500.0, fuel_lph: 0.0, fuels: Vec::new() })),
            def_with_power(Some(MachinePower::Consumer { watts: 200.0, priority: 1, idle_watts: None, average_watts: None })),
            1.0,
            Some("unobtainium_42"),
        );
        let report = home.buildability_report(4.5, MeterBasis::default());
        let conduit = report.checks.iter().find(|c| c.name == "Conduits").expect("a Conduits check exists");
        assert_eq!(conduit.status, CheckStatus::Fail, "unknown cable id fails: {}", conduit.detail);
    }

    /// v0.621 telecom Stage 2: a DATA run sized to a wired medium PASSES, and so does the same run on
    /// WiFi, which carries the bandwidth over the range (2026-09-27: WiFi no longer raises an RF
    /// warning, removed with the Wi-Fi crop harm). A run beyond WiFi's range still fails. Builds the
    /// uplink -> server pair the Data-links check validates.
    #[test]
    fn buildability_data_links_wired_and_wifi_pass_on_bandwidth_and_range() {
        let mut uplink = test_def("box");
        uplink.ports = vec![humanity_core::utilities::Port::data_out(1000.0)];
        let mut server = test_def("box");
        server.ports = vec![humanity_core::utilities::Port::data_in(100.0)];
        let mut catalog = BTreeMap::new();
        catalog.insert("uplink".to_string(), uplink);
        catalog.insert("server".to_string(), server);
        let inst = |id: &str, m: &str| MachineInstance { id: id.into(), machine: m.into(), room: "g".into(), offset: (0.0, 0.0, 0.0), rotation: 0.0, zone: "home".into(), screen_source: None, screen_size_m: None };
        let mut home = MachineHome {
            ship_machines: None,
            ship_part: Default::default(),
            overrides: Default::default(),
            catalog,
            instances: vec![inst("u", "uplink"), inst("s", "server")],
            arrays: Vec::new(),
            connections: vec![MachineConnection { from: "u".into(), to: "s".into(), kind: "data".into(), spec: Some("eth_cat6".into()), under_floor: false }],
            loops: Vec::new(),
            conduit_nodes: Vec::new(),
            conduit_edges: Vec::new(),
            screen_walls: Vec::new(),
            grown: Default::default(),
            paid: Default::default(),
};
        let wired = home.buildability_report(4.5, MeterBasis::default());
        let d = wired.checks.iter().find(|c| c.name == "Data links").expect("a Data links check");
        assert_eq!(d.status, CheckStatus::Pass, "wired Cat6 carries 100 Mbps: {}", d.detail);

        // Swap to WiFi: it carries the bandwidth over this short run, so it passes like the cable.
        home.connections[0].spec = Some("wifi_6".to_string());
        let wifi = home.buildability_report(4.5, MeterBasis::default());
        let d2 = wifi.checks.iter().find(|c| c.name == "Data links").unwrap();
        assert_eq!(d2.status, CheckStatus::Pass, "WiFi carries 100 Mbps over a short run: {}", d2.detail);
        assert!(!d2.detail.contains("RF"), "no RF warning on a WiFi link: {}", d2.detail);

        // The genuine range check stays: 60 m is twice WiFi's 30 m reach.
        home.instances[1].offset = (60.0, 0.0, 0.0);
        let far = home.buildability_report(4.5, MeterBasis::default());
        let d3 = far.checks.iter().find(|c| c.name == "Data links").unwrap();
        assert_eq!(d3.status, CheckStatus::Fail, "WiFi out of range fails: {}", d3.detail);
    }

    /// The shipped seed home's data link (uplink -> server over Cat6) sizes OK (no FAIL).
    #[test]
    fn buildability_seed_home_data_links_are_sane() {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("machines").join("home.ron");
        let home = MachineHome::load(&path).expect("home.ron parses");
        let report = home.buildability_report(4.5, MeterBasis::default());
        if let Some(d) = report.checks.iter().find(|c| c.name == "Data links") {
            assert_ne!(d.status, CheckStatus::Fail, "seed data links must size: {}", d.detail);
        }
    }

    /// An electrical LOAD wired only to a battery (no generator on its circuit) FAILS the Power
    /// circuit check -- the operator's "no magic transmission": a battery is storage, not generation.
    #[test]
    fn buildability_power_circuit_flags_an_isolated_load() {
        let mut catalog = BTreeMap::new();
        catalog.insert("batt".to_string(), def_with_power(Some(MachinePower::Battery { capacity_wh: 1000.0, max_charge_w: 500.0, max_discharge_w: 500.0 })));
        catalog.insert("load".to_string(), def_with_power(Some(MachinePower::Consumer { watts: 100.0, priority: 1, idle_watts: None, average_watts: None })));
        let inst = |id: &str, m: &str| MachineInstance { id: id.into(), machine: m.into(), room: "g".into(), offset: (0.0, 0.0, 0.0), rotation: 0.0, zone: "home".into(), screen_source: None, screen_size_m: None };
        let mut home = MachineHome {
            ship_machines: None,
            ship_part: Default::default(),
            overrides: Default::default(),
            catalog,
            instances: vec![inst("b1", "batt"), inst("l1", "load")],
            arrays: Vec::new(),
            // load wired to a battery that itself reaches NO generator -> the load can't run.
            connections: vec![MachineConnection { from: "b1".into(), to: "l1".into(), kind: "power".into(), spec: None, under_floor: false }],
            loops: Vec::new(),
            conduit_nodes: Vec::new(),
            conduit_edges: Vec::new(),
            screen_walls: Vec::new(),
            grown: Default::default(),
            paid: Default::default(),
};
        let circuit = home.power_circuit_check(&home.all_instances()).expect("electrical machines -> a circuit check");
        assert_eq!(circuit.status, CheckStatus::Fail, "battery-only load fails: {}", circuit.detail);
        // Now wire a panel onto the same bus -> the load traces to generation -> Pass.
        home.catalog.insert("panel".to_string(), def_with_power(Some(MachinePower::Solar { peak_watts: 800.0, average_watts: None })));
        home.instances.push(inst("r0-32-0", "panel"));
        home.connections.push(MachineConnection { from: "r0-32-0".into(), to: "b1".into(), kind: "power".into(), spec: None, under_floor: false });
        let circuit = home.power_circuit_check(&home.all_instances()).expect("a circuit check");
        assert_eq!(circuit.status, CheckStatus::Pass, "panel->battery->load now traces: {}", circuit.detail);
    }

    /// A load that reaches a generator only through a junction NODE + power conduit edges still counts
    /// as wired (the check traverses the conduit graph, not just machine-to-machine connections).
    #[test]
    fn buildability_power_circuit_traverses_conduit_nodes() {
        let mut catalog = BTreeMap::new();
        catalog.insert("panel".to_string(), def_with_power(Some(MachinePower::Solar { peak_watts: 500.0, average_watts: None })));
        catalog.insert("load".to_string(), def_with_power(Some(MachinePower::Consumer { watts: 80.0, priority: 1, idle_watts: None, average_watts: None })));
        let inst = |id: &str, m: &str| MachineInstance { id: id.into(), machine: m.into(), room: "g".into(), offset: (0.0, 0.0, 0.0), rotation: 0.0, zone: "home".into(), screen_source: None, screen_size_m: None };
        let mut home = MachineHome {
            ship_machines: None,
            ship_part: Default::default(),
            overrides: Default::default(),
            catalog,
            instances: vec![inst("r0-32-0", "panel"), inst("l1", "load")],
            arrays: Vec::new(),
            connections: Vec::new(),
            loops: Vec::new(),
            conduit_nodes: Vec::new(),
            conduit_edges: Vec::new(),
            screen_walls: Vec::new(),
            grown: Default::default(),
            paid: Default::default(),
};
        let nid = home.add_conduit_node((1.0, 1.0, 1.0), "power");
        assert!(home.add_conduit_edge(ConduitEnd::Machine("r0-32-0".into()), ConduitEnd::Node(nid.clone()), "power"));
        assert!(home.add_conduit_edge(ConduitEnd::Node(nid), ConduitEnd::Machine("l1".into()), "power"));
        let circuit = home.power_circuit_check(&home.all_instances()).expect("a circuit check");
        assert_eq!(circuit.status, CheckStatus::Pass, "panel->node->load is wired: {}", circuit.detail);
    }

    /// The shipped seed home has a COHERENT, CONNECTED water sim (v0.610, after the adversarial-review
    /// fixes): the cistern + the powered well pump + the irrigation draw + the non-powered household tap
    /// all share ONE plumbing island, and there is a non-powered demand that exceeds the passive rain --
    /// so the cistern actually fills when powered and DRAINS when the grid is cut (the consequence the
    /// Live water card advertises). Guards against a regression to the old inert/disconnected topology.
    ///
    /// Since 2026-10-21 it sums each placed fixture's SHARE of the household's water (the house has
    /// two toilets, basins and showers since its upper floor, `MachineDef::household_use`), and
    /// holds the share: the fixtures that need no power draw no more than the household's 255 L a
    /// day, and the toilets send the septic tank the household's flushing once, what its inlet
    /// takes. Seen red first that day with each def's whole figure summed: "the fixtures that need
    /// no power draw 384.0 L a day, more than the household's 255".
    #[test]
    fn seed_home_water_topology_is_sane() {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("machines").join("home.ron");
        let home = MachineHome::load(&path).expect("home.ron parses");
        let all = home.all_instances();

        // Cistern stores 8000 L; its passive rain inflow is small (less than the household demand).
        let cistern = home.catalog.get("water_tank").expect("a cistern type");
        assert!((cistern.water_capacity_l() - 8000.0).abs() < 1.0, "cistern stores 8000 L");
        let rain = cistern.water_production_lpm();
        // The well pump is the POWERED water source.
        let pump = home.catalog.get("water_pump").expect("a pump type");
        assert!(pump.water_production_lpm() > 0.0, "pump produces water");
        assert!(pump.draws_power(), "pump is power-gated (its water output stops on a power cut)");
        // The household's taps are a NON-powered demand that exceeds rain -> drains the cistern when
        // the powered pump stops. This is what makes the consequence visible. Since 2026-09-27 the
        // household is carved into its fixtures (the drinking tap keeps 15 L a day), so the
        // unpowered demand is the drinking tap plus every fixture without a pump or an element.
        let household = home.catalog.get("home_water_use").expect("a household-water type");
        assert!(household.water_demand_lpm() > 0.0, "household draws water");
        assert!(!household.draws_power(), "household tap is NOT power-gated (taps flow in a blackout)");
        // Each placed fixture's draw is its share of the household's (`water_demand_lpm_of`):
        // summing every def's whole figure counted the house's two toilets, basins and showers
        // twice (2026-10-21).
        let tap: f32 = all
            .iter()
            .filter(|i| home.catalog.get(&i.machine).map_or(false, |d| !d.draws_power() && !d.irrigates && d.water_production_lpm() <= 0.0))
            .map(|i| home.water_demand_lpm_of(i, &all))
            .sum();
        assert!(tap > rain, "non-powered demand {tap} must exceed passive rain {rain} so the cistern can drain");
        // ...and that demand is the household's, once: the fixtures that need no power draw no
        // more than the three people's 255 L a day (data/home_outline.json's 85 L each), though
        // the house has two toilets, two basins and two showers (2026-10-21).
        assert!(tap * 1440.0 <= 255.0 + 0.5, "the fixtures that need no power draw {:.1} L a day, more than the household's 255", tap * 1440.0);
        // The toilets send the septic tank the household's flushing, once, what its inlet takes.
        // Seen red first (2026-10-21) with each toilet's black-water port summed at its def's whole
        // figure: "the toilets send 84.0 L a day into a septic whose inlet takes 42.0".
        let waste = |id: &str, dir: humanity_core::utilities::PortDir| -> f32 {
            all.iter().filter(|i| i.machine == id).map(|i| home.port_flow_lpm_of(i, &all, humanity_core::utilities::Utility::Waste, dir)).sum::<f32>() * 1440.0
        };
        let (sent, taken) = (waste("toilet", humanity_core::utilities::PortDir::Out), waste("septic_tank", humanity_core::utilities::PortDir::In));
        assert!((sent - taken).abs() < 0.05, "the toilets send {sent:.1} L a day into a septic whose inlet takes {taken:.1}");
        assert_eq!(all.iter().filter(|i| i.machine == "toilet").count(), 2, "the house has two toilets, so the share is what holds this");

        // The aeroponic towers no longer each form a standalone water island (HIGH-1 fix): they are
        // electricity-only now (water recirculates), so they are not water-graph members.
        let tower = home.catalog.get("aeroponic_tower_nutrition").expect("a tower type");
        assert!(!tower.is_water_machine(), "towers recirculate -> not standalone water sinks");
        assert!(tower.draws_power(), "towers still need electricity");

        // ONE connected plumbing island for the home's water (not 25). cistern + pump + irrigation +
        // household must share it.
        let islands = home.water_islands(&all);
        let distinct: std::collections::HashSet<u32> = islands.values().copied().collect();
        assert_eq!(distinct.len(), 1, "the seed home's water is ONE island, got {distinct:?}");
        for id in ["cistern_1", "pump_1", "irrigation_1", "household_1"] {
            assert!(islands.contains_key(id), "{id} is on the water graph");
        }
        let i = islands["cistern_1"];
        assert!(["pump_1", "irrigation_1", "household_1"].iter().all(|m| islands[*m] == i),
            "cistern, pump, irrigation, household share one island");
    }

    /// The shipped seed home is a fully-wired network: every load traces to a generator (no FAIL).
    #[test]
    fn buildability_seed_home_power_circuit_is_connected() {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("machines").join("home.ron");
        let home = MachineHome::load(&path).expect("home.ron parses");
        let report = home.buildability_report(4.5, MeterBasis::default());
        let circuit = report.checks.iter().find(|c| c.name == "Power circuit").expect("the seed has electrical machines");
        assert_ne!(circuit.status, CheckStatus::Fail, "seed power must be fully wired: {}", circuit.detail);
    }

    /// The shipped seed home's power runs all size to a real copper cable (the reference design must be
    /// buildable, not just internally consistent).
    #[test]
    fn buildability_seed_home_conduits_are_sane() {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT"))
            .join("data")
            .join("machines")
            .join("home.ron");
        let home = MachineHome::load(&path).expect("home.ron parses");
        let report = home.buildability_report(4.5, MeterBasis::default());
        // If the seed has power runs at all, the Conduits check must not FAIL (Pass or Warn is fine).
        if let Some(conduit) = report.checks.iter().find(|c| c.name == "Conduits") {
            assert_ne!(conduit.status, CheckStatus::Fail, "seed conduits must be sizable: {}", conduit.detail);
        }
    }

    /// The one-person `home_solo.ron` variant (2026-07-01; docs/design/home-grid.md section 17) parses,
    /// and every instance's `machine` id resolves against its own catalog -- guards against a
    /// typo'd machine id silently rendering nothing.
    #[test]
    fn home_solo_variant_parses_and_all_instances_resolve() {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("machines").join("home_solo.ron");
        let home = MachineHome::load(&path).expect("home_solo.ron parses");
        let all = home.all_instances();
        assert!(!all.is_empty(), "solo home has placed machines");
        for inst in &all {
            assert!(
                home.catalog.contains_key(&inst.machine),
                "instance '{}' references unknown machine id '{}'",
                inst.id,
                inst.machine
            );
        }
    }

    /// The solo home's power network is fully wired (every load traces to generation) -- the
    /// same "no magic transmission" guarantee the 3-person seed home holds.
    #[test]
    fn home_solo_variant_power_circuit_is_connected() {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("machines").join("home_solo.ron");
        let home = MachineHome::load(&path).expect("home_solo.ron parses");
        let report = home.buildability_report(4.5, MeterBasis::default());
        let circuit = report.checks.iter().find(|c| c.name == "Power circuit").expect("the solo home has electrical machines");
        assert_ne!(circuit.status, CheckStatus::Fail, "solo home power must be fully wired: {}", circuit.detail);
    }
}

/// The camera render size (`MachineDef::camera_px`, 2026-09-18): its default,
/// its clamp, and that it survives a RON round trip both when written out
/// and when left out of the file.
#[cfg(test)]
mod camera_px_tests {
    use super::*;

    /// A def with a camera resolves the default 640 x 360 when the file says
    /// nothing, and a zero side is clamped to 1 rather than making a
    /// zero-sized texture.
    #[test]
    fn camera_px_defaults_to_640_by_360_and_clamps_zero() {
        let mut p = PlacedMachine {
            id: "camera_post_1".into(),
            room: "garden".into(),
            pos: (0.0, 0.0, 0.0),
            top_y: 1.7,
            floor_y: 0.0,
            ceiling_y: 3.0,
            shape: "box".into(),
            size: (0.14, 1.7, 0.14),
            color: (0.2, 0.2, 0.22),
            label: "Camera post".into(),
            stats: Vec::new(),
            rotation: 0.0,
            model: None,
            model_yaw: 0.0,
            screen: None,
            camera: Some((0.0, -8.0, 70.0)),
            camera_px: CAMERA_PX_DEFAULT,
            mirror: None,
        };
        assert_eq!(CAMERA_PX_DEFAULT, (640, 360));
        assert_eq!(p.camera_pose().unwrap().px, (640, 360));
        p.camera_px = (0, 0);
        assert_eq!(p.camera_pose().unwrap().px, (1, 1), "a zero side clamps to 1");
        p.camera_px = (320, 180);
        assert_eq!(p.camera_pose().unwrap().px, (320, 180));
    }

    /// A machine def parsed from RON without `camera_px` gets the default;
    /// one that names it keeps it; and a def written back out and re-read
    /// carries the same value (the serde round trip).
    #[test]
    fn camera_px_round_trips_through_ron() {
        // The smallest def RON accepts (every other field is defaulted).
        let bare = r#"(shape: "box", size: (0.14, 1.7, 0.14), color: (0.2, 0.2, 0.22), camera: Some((0.0, -8.0, 70.0)))"#;
        let def: MachineDef = ron::from_str(bare).expect("a bare camera def parses");
        assert_eq!(def.camera_px, CAMERA_PX_DEFAULT, "absent camera_px reads the default");

        let named = r#"(shape: "box", size: (0.14, 1.7, 0.14), color: (0.2, 0.2, 0.22), camera: Some((0.0, -8.0, 70.0)), camera_px: (320, 180))"#;
        let def: MachineDef = ron::from_str(named).expect("a def naming camera_px parses");
        assert_eq!(def.camera_px, (320, 180));

        let out = ron::to_string(&def).expect("a def serialises");
        assert!(out.contains("camera_px"), "the field is written out: {out}");
        let back: MachineDef = ron::from_str(&out).expect("the written def parses again");
        assert_eq!(back.camera_px, (320, 180), "the value survives the round trip");
    }

}

/// In-world screens of any size (2026-11-06): the picture size a placed screen keeps, and what
/// follows from it.
#[cfg(test)]
mod screen_size_tests {
    use super::*;

    fn one_zone(w: f32, d: f32, h: f32) -> Vec<ZoneRect> {
        vec![ZoneRect { id: "home".into(), origin: (0.0, 0.0, 0.0), size: (w, d, h), frame: (0.0, 0.0, 0.0), half_turn: false }]
    }

    /// A screen resized in the build editor saves its picture size in the home file and loads it
    /// back, and its body and its surface's pixels follow (in-world screens, any size,
    /// 2026-11-06): a 100" 16:9 picture is 2.214 x 1.245 m, its body that plus the bezel, its
    /// surface 1280 x 720; a 200" 32:9 one is 2560 x 720; an unresized screen keeps the def's size
    /// and pixels and writes no size into the file.
    ///
    /// Seen red 2026-11-06 with `placements` reading `def.size` and the def's `px` (the override
    /// left out): "the body follows the picture" failed, left (1.2, 0.7, 0.05).
    #[test]
    fn a_resized_screen_saves_and_loads_its_size_and_its_body_and_pixels_follow() {
        // The smallest wall screen def RON accepts (every other field is defaulted).
        let tv: MachineDef = ron::from_str(r#"(shape: "box", size: (1.2, 0.7, 0.05), color: (0.1, 0.1, 0.1), screen: Some((source: "avatar", px: (1280, 720), face: "front", bezel_m: 0.02, brightness: 1.0)))"#).expect("a wall screen def parses");
        let mut catalog = BTreeMap::new();
        catalog.insert("wall_screen".to_string(), tv);
        let inst = |id: &str, size: Option<(f32, f32)>| MachineInstance { id: id.into(), machine: "wall_screen".into(), room: "g".into(), offset: (5.0, 1.2, 5.0), rotation: 90.0, zone: "home".into(), screen_source: None, screen_size_m: size };
        // Diagonal inches and an aspect to metres, the way the size presets are read.
        let by_diag = |inches: f32, a: f32, b: f32| {
            let d = inches * 0.0254 / (a * a + b * b).sqrt();
            (a * d, b * d)
        };
        let hundred = by_diag(100.0, 16.0, 9.0);
        assert!((hundred.0 - 2.214).abs() < 1e-3 && (hundred.1 - 1.245).abs() < 1e-3, "{hundred:?}");
        let home = MachineHome {
            ship_machines: None,
            ship_part: Default::default(),
            // The type rides in the file's overrides, so the saved text carries it back.
            overrides: catalog.clone(),
            catalog,
            instances: vec![inst("tv_100", Some(hundred)), inst("tv_200", Some(by_diag(200.0, 32.0, 9.0))), inst("plain", None)],
            arrays: Vec::new(),
            connections: Vec::new(),
            loops: Vec::new(),
            conduit_nodes: Vec::new(),
            conduit_edges: Vec::new(),
            screen_walls: Vec::new(),
            grown: Default::default(),
            paid: Default::default(),
        };
        // The editor's save writes pretty RON (`MachineHome::save`); read it back.
        let text = ron::ser::to_string_pretty(&home, ron::ser::PrettyConfig::default().struct_names(false)).expect("serialise");
        assert_eq!(text.matches("screen_size_m").count(), 2, "only the resized screens write a size:\n{text}");
        let back = MachineHome::parse(&text, &MachineCatalog::default()).expect("the saved home loads");
        assert_eq!(back.instances[0].screen_size_m, Some(hundred), "the size survives the save and load");
        assert_eq!(back.instances[2].screen_size_m, None);
        let placed = back.placements(&std::collections::HashMap::new(), Some(&one_zone(20.0, 20.0, 4.0)));
        let p = |id: &str| placed.iter().find(|p| p.id == id).expect("placed").clone();
        let tv = p("tv_100");
        let close = |a: (f32, f32, f32), b: (f32, f32, f32)| (a.0 - b.0).abs() < 1e-4 && (a.1 - b.1).abs() < 1e-4 && (a.2 - b.2).abs() < 1e-4;
        assert!(close(tv.size, (hundred.0 + 0.04, hundred.1 + 0.04, 0.05)), "the body follows the picture: {:?}", tv.size);
        assert!((tv.top_y - (1.2 + hundred.1 + 0.04)).abs() < 1e-4, "it grows up from its base");
        assert_eq!(tv.screen.as_ref().unwrap().px, (1280, 720), "a 16:9 picture keeps 1280 x 720");
        assert_eq!(display_size_of(tv.size, "front", 0.02), (hundred.0, hundred.1), "the picture reads back from the body");
        assert_eq!(p("tv_200").screen.as_ref().unwrap().px, (2560, 720), "a 32:9 picture is twice as wide in pixels");
        let plain = p("plain");
        assert_eq!(plain.size, (1.2, 0.7, 0.05), "an unresized screen keeps the def's size");
        assert_eq!(plain.screen.as_ref().unwrap().px, (1280, 720));
    }

    /// The surface's pixels for a shape: the def's height kept, the width from the aspect, and the
    /// caps (4096 wide, one 1920 x 1080 frame of pixels) scaling both sides together.
    ///
    /// Seen red 2026-11-06 with the pixel cap switched off: the 64:9 case gave (4096, 576), a
    /// 2.4-megapixel surface past the cap.
    #[test]
    fn a_screens_pixels_follow_its_shape_under_the_caps() {
        assert_eq!(screen_px_for_shape((1280, 720), (16.0, 9.0)), (1280, 720));
        assert_eq!(screen_px_for_shape((1280, 720), (21.0, 9.0)), (1680, 720));
        assert_eq!(screen_px_for_shape((1024, 600), (9.0, 16.0)), (338, 600), "a tall screen keeps the height");
        // 64:9 at 720 tall would be 5120 wide: the width cap scales it to 4096 x 576, still over the
        // pixel cap, which brings it to 3840 x 540.
        assert_eq!(screen_px_for_shape((1280, 720), (64.0, 9.0)), (3840, 540));
        // A 1440-tall def at 16:9 is 2560 x 1440 = 3.7 MP: the pixel cap brings it to 1920 x 1080.
        assert_eq!(screen_px_for_shape((2560, 1440), (16.0, 9.0)), (1920, 1080));
        // The body and the picture are each other's inverse on every face.
        for face in ["front", "back", "left", "right", "top"] {
            let body = body_size_for_display((1.2, 0.7, 0.05), face, 0.03, (2.0, 1.0));
            let back = display_size_of(body, face, 0.03);
            assert!((back.0 - 2.0).abs() < 1e-5 && (back.1 - 1.0).abs() < 1e-5, "{face}: {back:?}");
        }
    }
}
