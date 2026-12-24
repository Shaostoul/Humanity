//! The world's state mirrored each frame: one area of `GuiState`, the game's (docs/design/base-service.md, prep B).
//!
//! Carved VERBATIM out of `GuiState` (src/gui/mod.rs) on 2026-12-15: the fields, their doc comments
//! and their default values are exactly as they were there; code reaches them as
//! `state.world.<field>`. The area's fields, as the design's sort names them: The world's state mirrored each frame (vitals, inventory, time, weather, power).

#[allow(unused_imports)]
use crate::gui::*;

/// What the HUD says of an attack on the ship while one is on (alien invasions rung 2, 2026-12-22;
/// engine/attacks.rs `settle` writes it, pages/hud_attack.rs draws it).
#[derive(Debug, Clone, PartialEq)]
pub struct AttackView {
    pub stage: humanity_systems::attacks::Stage,
    /// Seconds this step can still last.
    pub left_s: f32,
    /// Words, as they are read: the door, what was noticed, what they are after, who they are.
    pub place: String,
    pub sign: String,
    pub wants: String,
    pub who: String,
    /// How many are about (in the warning: how many will come).
    pub about: usize,
    /// How much the door still stands, 0 to 1, and how many braces hold it besides.
    pub door: f32,
    pub braces: u32,
    /// Practice, with crew as the attackers.
    pub drill: bool,
    /// Peaceful play: nobody is hurt, and the blows the person has taken, as a share of what they can.
    pub peaceful: bool,
    pub taken: f32,
    /// How much longer the person is marked out of a drill or rests, seconds.
    pub out_s: f32,
    /// Where the hurt are, while any of them wait.
    pub hurt_place: Option<String>,
    /// How many of the ship's watch stand behind the door, and of how many; None where there is none, and in a drill.
    pub watch: Option<(u32, u32)>,
    /// The guard gun over the door.
    pub gun: Option<GunView>,
    /// What there is to drive them off with.
    pub scare: Option<ScareView>,
    /// What can be put out for them.
    pub gift: Option<GiftView>,
    /// Do they eat the door, and not strike it?
    pub eats: bool,
    /// How many of the four cells they run on are not empty, when they are machines and out.
    pub cells: Option<u32>,
    /// What is known of their kind.
    pub notes: Option<NotesView>,
    /// How the cabinet stands that something is in: an attack that has nobody in it.
    pub controls: Option<ControlsView>,
    /// The same where it opens the door for those who come.
    pub opened: Option<ControlsView>,
    /// How it stands that something grows there: an attack that has nobody in it either.
    pub growth: Option<GrowthView>,
    /// How a fire drill stands.
    pub fire: Option<FireView>,
    /// The Use key, as the person has it.
    pub key: String,
}

impl AttackView {
    /// Has it nobody in it? Then nobody can be hurt either.
    pub fn nobody(&self) -> bool {
        self.controls.is_some() || self.growth.is_some() || self.fire.is_some()
    }
}

/// A fire drill, as a person reads of it (engine/drill_fire.rs).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FireView {
    /// Words for where it is, for the door the smoke has shut, and for the meeting place.
    pub place: String,
    pub smoke: String,
    pub meet: String,
    /// Is it small enough for anybody to put out, and has it been put out?
    pub small: bool,
    pub out: bool,
    /// How many people were in there, and how many of them have been counted.
    pub inside: u32,
    pub counted: u32,
    /// How the person stands in it.
    pub mine: humanity_systems::drill_fire::Mine,
}

/// Something that grows, as a person reads of it (engine/attack_growth.rs).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GrowthView {
    /// Words for where it started, and for the part of the ship it has got into.
    pub place: String,
    pub got_in: Option<String>,
    pub patches: usize,
    /// How damp the air is, in 100, and whether that is enough for it.
    pub damp: u32,
    pub grows: bool,
    /// Does water still run there? Then the drier alone gets the air no drier than this, in 100 (Fighting on Realistic only).
    pub water: Option<u32>,
    /// Does the water spray make it damper?
    pub sprayed: bool,
    /// The drier, while it is on: for how many seconds more, and whether it has power.
    pub drier: Option<(f32, bool)>,
}

/// A cabinet that something is in, as a person reads of it (engine/attack_controls.rs): how far they are with it, and words for where
/// it stands.
#[derive(Debug, Clone, PartialEq)]
pub struct ControlsView {
    pub is: ControlsAre,
    pub cabinet: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ControlsAre {
    /// It is in there, and does what it likes.
    In,
    /// Its cable is out.
    Out,
    /// It is starting again from the clean copy, for so many seconds more.
    Starting(f32),
    /// The cable can go back in.
    Clean,
}

/// What is known of their kind, as a person reads of it (engine/attacks.rs): what can be done about them, one sentence each, how many
/// more things would help that nobody knows yet, whether they were here before, and what the kind is called once its call is known.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NotesView {
    pub known: Vec<String>,
    pub unknown: usize,
    pub again: bool,
    pub called: Option<String>,
}

/// What can be put out for them, as a person reads of it (engine/attack_gifts.rs): what there are marks for, how many are out,
/// and whether that draws any of them off; None while nobody can say.
#[derive(Debug, Clone, PartialEq)]
pub struct GiftView {
    pub names: String,
    pub out: u32,
    pub draws: Option<bool>,
}

/// What drives attackers off, as a person reads of it (engine/attack_scares.rs): the one that is on and for how much longer,
/// or all of those that can be switched on.
#[derive(Debug, Clone, PartialEq)]
pub struct ScareView {
    pub name: String,
    pub is: ScareIs,
    pub left_s: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScareIs {
    /// None is on.
    Free,
    /// On, and nobody can say yet what they make of it.
    Runs,
    /// On, and it drives them off.
    Drives,
    /// On, and it draws them to it, away from the door.
    Draws,
    /// On, and they take no notice of it.
    Nothing,
    NoPower,
}

/// The guard gun over a door under attack, as a person reads of it (engine/attack_guns.rs).
#[derive(Debug, Clone, PartialEq)]
pub struct GunView {
    pub name: String,
    pub is: humanity_systems::attack_guns::GunIs,
    /// The rounds left in it, while somebody has to load it.
    pub rounds: Option<u32>,
}

/// A part of the ship that is out of use, as its map says it (engine/attack_held.rs): corner to corner (x, z) in the
/// ship's own metres, and the height of its floor.
#[derive(Debug, Clone, PartialEq)]
pub struct OutOfUse {
    pub from: [f32; 2],
    pub to: [f32; 2],
    pub floor: f32,
    /// Are they still in it?
    pub theirs: bool,
    pub says: String,
}

/// A mark at the edge of the screen, towards where a hit came from (engine/hit_feel.rs writes it,
/// pages/hud_hit.rs draws it).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitMark {
    /// Round the edge from the top, turning right, radians.
    pub bearing: f32,
    /// 1 as it lands, down to 0.
    pub strength: f32,
    /// Were you hit, or is it something else to know of?
    pub hit: bool,
}

/// What a person can do at the door or the hurt they stand at (engine/attack_jobs.rs), in words as they
/// are read.
#[derive(Debug, Clone, PartialEq)]
pub struct JobView {
    pub at: humanity_systems::attack_jobs::Target,
    pub what: String,
    pub why: String,
    /// The Use key, as the person has it; empty when there is nothing to press.
    pub key: String,
    pub left_s: f32,
    /// How much of it is done, 0 to 1, while they are at it.
    pub done: Option<f32>,
    pub sparks: bool,
    /// They look through a gun's camera.
    pub aiming: bool,
}

/// Putting a thing down, picking one up and holding one out (engine/giving.rs).
#[derive(Debug, Clone, Default)]
pub struct GivingView {
    /// What the Use key does at one in reach or at a person, in words; empty when there is neither.
    pub prompt: String,
    /// What somebody holds out to this person, and what they can do about it; empty when nobody does.
    pub offer: String,
    /// The card of the person they turned to (gui/pages/person_card.rs).
    pub person: Option<PersonCard>,
    /// How far the key that puts down what is in the hand is, 0 to 1, while it is held.
    pub held: Option<f32>,
    /// From the backpack's page or a person's card: put this down, or hold it out.
    pub ask: Option<PutDownAsk>,
}

/// Where a thing that is put down is now.
#[derive(Debug, Clone, PartialEq)]
pub enum Source {
    /// In this hand, or in the first that holds anything (`humanity_systems::giving::HANDS`).
    Hand(Option<&'static str>),
    Pack(humanity_systems::giving::Goods),
}

#[derive(Debug, Clone, PartialEq)]
pub struct PutDownAsk {
    pub from: Source,
    /// The key and the name of whoever it is held out to. None: it is put down for anybody.
    pub to: Option<(String, String)>,
}

/// The card of a person one has turned to.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PersonCard {
    pub key: String,
    pub name: String,
    /// How many of the backpack's stack in this slot are to be given, where that is not all of them.
    pub amounts: std::collections::BTreeMap<usize, u32>,
}

/// The ship generator's ZONE VIEW (engine/zone_view.rs, docs/design/ship-generator.md section 6):
/// the world ship the home stands on, alone or with every size of ship beside it, whole or cut open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ZoneView {
    /// The world ship alone, whole.
    #[default]
    Ship,
    /// Every size beside it, whole.
    Whole,
    /// Cut in half along its spin axis, the cut facing +z.
    Half,
    /// Cut across where the first ring's floor is lowest.
    Across,
}

impl ZoneView {
    /// Every view, in the order the Z key steps through them.
    pub const ALL: [ZoneView; 4] = [ZoneView::Ship, ZoneView::Whole, ZoneView::Half, ZoneView::Across];

    /// Its id: the showcase verb's word, and its name's key (`graphics.zone_view_choice.<id>`).
    pub fn id(self) -> &'static str {
        match self {
            ZoneView::Ship => "ship",
            ZoneView::Whole => "whole",
            ZoneView::Half => "half",
            ZoneView::Across => "across",
        }
    }

    /// The view an id names, or None.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|v| v.id() == id.trim())
    }

    /// The next one round (the Z key).
    pub fn next(self) -> Self {
        let i = Self::ALL.iter().position(|v| *v == self).unwrap_or(0);
        Self::ALL[(i + 1) % Self::ALL.len()]
    }
}

/// How the zone view draws its ships (engine/zone_view.rs, goal 2 of 2026-12-18): each surface flat
/// in its zone kind's colour, or as what it is made of (data/ship/looks.ron: welded plates, glass
/// panes, grass and soil, water), lit and shadowed. The X key swaps them; the Maps page's layer is
/// always zone colours.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ZoneLook {
    Zones,
    #[default]
    Materials,
}

impl ZoneLook {
    /// Both, in the order the X key steps through them.
    pub const ALL: [ZoneLook; 2] = [ZoneLook::Zones, ZoneLook::Materials];

    /// Its id: the showcase verb's word, and its name's key (`graphics.zone_look_choice.<id>`).
    pub fn id(self) -> &'static str {
        match self {
            ZoneLook::Zones => "zones",
            ZoneLook::Materials => "materials",
        }
    }

    /// The look an id names, or None.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|v| v.id() == id.trim())
    }

    /// The other one (the X key).
    pub fn next(self) -> Self {
        let i = Self::ALL.iter().position(|v| *v == self).unwrap_or(0);
        Self::ALL[(i + 1) % Self::ALL.len()]
    }
}

pub struct WorldArea {
    pub show_hud: bool,
    /// What blocks sight for the HUD's labels and the walk-up target (v0.975; in three
    /// dimensions since the review of ship homes increment 7, `ship::sight`), in the same world
    /// frame the labels project in (station_off applied): the static sight spans (windows open)
    /// + live CLOSED doors, each standing between its own heights, + the SOLID floor slabs, + the
    /// solid pieces (placed boxes and stairs, 2026-10-22). Rebuilt per frame by lib.rs. Empty = no occlusion (legacy layout, build editor, or not
    /// near the home).
    pub sight_blockers: humanity_ship::sight::SightBlockers,
    /// Room volumes (v0.429), for room-based label occlusion: which room is the camera in.
    pub room_bounds: Vec<humanity_ship::room_types::RoomBounds>,
    /// What the room card says in a tram or on its platform, in the room's place (engine/trams.rs `card`).
    pub tram_card: Option<humanity_ship::room_types::RoomBounds>,
    /// The tram you are in, None on foot (engine/trams.rs `tick`).
    pub in_tram: Option<crate::gui::InTram>,
    /// Crew NPC nameplates (v0.667): name + live chore label floating over each
    /// relay-driven crew member. Rebuilt every frame from the RemoteNpc components
    /// (lib.rs, just before hud::draw), so it is always in sync with the amber figures.
    pub crew_labels: Vec<CrewLabel>,
    /// Tracked target markers (v0.885, operator design: select things on the
    /// map, see a ring + label in-world). v1 carries the orbital home
    /// station; planets/ships/enemies join as they become selectable.
    /// (name, render-space position, distance in meters).
    pub target_markers: Vec<(String, glam::Vec3, f64)>,
    /// The attack on the ship under way, if there is one and you are aboard: `AttackView`.
    pub attack: Option<AttackView>,
    /// The parts of the ship that attackers hold, or left their nests in.
    pub out_of_use: Vec<OutOfUse>,
    /// Which drills can be held now: aboard, in the person's own world, with nothing else on.
    pub drills_can: Vec<humanity_systems::attacks::Practice>,
    /// What can be done at the door or the hurt the person stands at, if anything.
    pub attack_job: Option<JobView>,
    pub giving: GivingView,
    /// Where the hits of this moment came from (2026-12-23).
    pub hit_marks: Vec<HitMark>,
    /// What the game guides you to now, if anything (Maps increment 4, rung 3): `Guide`.
    #[cfg(feature = "native")]
    pub guide: Option<crate::gui::Guide>,
    /// The character's OWN home, as their save holds it (2026-10-04,
    /// engine/own_home.rs): the home design and the household's machines as
    /// they built them with the build editor outside the Dev mode, kept in
    /// their save instead of the shared data files. None = the character
    /// lives in the default home (the data files). Loaded with the save's
    /// progress, replaced whenever the editor keeps an edit outside Dev, and
    /// written into every save that keeps progress; the Dev mode leaves it as
    /// it is (it authors the data files instead) unless it is the home standing.
    pub own_home: Option<humanity_systems::persistence::SavedHome>,
    /// The live home layout IS the character's own: it came from their save at world load, or
    /// they changed it with the editor outside the Dev mode this session, or moved house
    /// (engine/own_home.rs). It stays theirs when the play mode changes to Dev.
    /// While it is, every save that keeps progress records the home as it stands
    /// (`own_home::refresh_own_home`), so a backpack that paid for a machine is never saved
    /// beside a home without it.
    pub own_home_live: bool,
    /// Active confirmation toasts (v0.861), drawn + expired by `draw_toasts`.
    /// Altitude above the drawn planet ground, metres, while a surface is
    /// engaged (v0.867 surface HUD). None away from any surface.
    pub surface_altitude_m: Option<f32>,
    /// Gravity actually applied to the player this frame (m/s^2), captured
    /// at the walk-band integrator; None away from any surface band. Shown
    /// on the F2 overlay so gravity_curve tuning is visible live.
    pub surface_gravity_now: Option<f32>,
    /// The player's carried load, its limit where they stand and what it does
    /// to them (BUG-136): the Avatar page's Weight tile and the HUD's
    /// overload line. Published each frame by `engine::carry_load`.
    pub carry: humanity_systems::encumbrance::CarryState,
    /// Current mouse-wheel speed gear shown next to the altitude.
    pub surface_speed_mult: f32,
    /// Camera is below the sea surface (v0.903 diving): the GUI paints the
    /// underwater tint and the HUD can show depth.
    pub underwater: bool,
    /// World-space offset the scene pass applies to home content (the
    /// orbital station ride, v0.881). Labels/nameplates must project with
    /// the SAME offset or they float where the home used to be (v0.911,
    /// the ghost-markers half of the vanishing-home bug).
    pub station_off: glam::Vec3,
    /// The home's turn this frame (the engine's `home_rot`: the identity riding, the ship's
    /// attitude off its frame, world frames 2.2a rung 6); labels project at
    /// `home_rot * pos + station_off`, as the scene pass draws the home.
    pub home_rot: glam::Quat,
    /// The camera yaw at which true north lies, set each frame before the HUD
    /// draws (`station::compass_north_yaw`, 2026-10-21): 0 on a planet's
    /// ground, the hull's turn aboard, None in free space (no letters).
    pub compass_north_yaw: Option<f32>,
    /// Metres below the sea surface while underwater (drives the tint's
    /// depth grading + the HUD depth readout; 0 when surfaced).
    pub underwater_depth_m: f32,
    /// Whether the person has stood in a world this session (gui/world_entry.rs): until then the
    /// world loaded at startup is held still and says nothing.
    pub world_entered: bool,
    /// Whether the world ran this frame (gui/world_entry.rs `note_world_frame`): it runs once the
    /// person has entered it, except while the character picker is open.
    pub world_running: bool,
    /// Station types WHERE THE PLAYER IS (engine/built_uses.rs
    /// publish_stations): aboard the home's machines and its built stations,
    /// at a planet site that site's; the same set CraftingSystem gates on.
    pub stations_here: std::collections::HashSet<String>,
    pub stations_where: humanity_systems::construction::StationsWhere,
    /// Player vitals (satiation/hydration + active status effects), synced from the
    /// ECS each frame for the HUD / Avatar page to display.
    pub vitals: GuiVitals,
    /// The views a quest can ask the player to open (2026-10-04, the
    /// opening's "check your vitals"), as drawn this frame: a page adds one
    /// through `on_screen` while it shows it ("vitals": the Avatar page's
    /// Status section with the vitals synced). The frame glue
    /// (engine::quest_hooks) reports each view that came on screen since the
    /// frame before as a quest event, once, and keeps the frame before in
    /// `prev_views_on_screen`.
    pub views_on_screen: Vec<&'static str>,
    pub prev_views_on_screen: Vec<&'static str>,
    /// Player health fraction (0.0 to 1.0). Updated from ECS Health component.
    pub player_health: f32,
    /// Player max health. Updated from ECS Health component.
    pub player_health_max: f32,
    /// Inventory items from the player entity's Inventory component.
    pub inventory_items: Vec<Option<GuiItemSlot>>,
    /// Current game time snapshot.
    pub game_time: Option<GuiGameTime>,
    /// Current weather snapshot.
    pub weather: Option<GuiWeather>,
    /// Live home electrical readout (watts), mirrored from ElectricalSystem each frame.
    pub power_generation: f32,
    pub power_consumption: f32,
    pub power_balance: f32,
    /// Live battery state (v0.473): total charge, capacity (watt-hours), and hours of autonomy.
    pub power_battery_wh: f32,
    pub power_battery_capacity_wh: f32,
    pub power_autonomy_hours: f32,
    pub power_ship: humanity_systems::electrical::ShipFeedReading, // the ship's reactor feed (ship_power)
    /// The ship's reactors (data/ship_power.ron, counted from the ship's homes), for the Colony
    /// page: copied by engine/frame_cards.rs on the frames that draw it, None before.
    pub colony_plant: Option<humanity_systems::ship_power::ShipPlant>,
    /// The air of the ring your home is on, for the Colony page's card: copied with the plant, None
    /// before its first reading.
    pub ship_air: Option<humanity_systems::ship_air::ShipAirStatus>,
    /// How the yard stands (systems::yard), copied on the frames that draw the Colony page.
    pub yard: Option<humanity_systems::yard::Shown>,
    /// Live home WATER readout (v0.608), mirrored from PlumbingSystem each frame: production + demand
    /// (L/min), stored + capacity (litres), and days of autonomy at the current demand.
    pub water_production_lpm: f32,
    pub water_demand_lpm: f32,
    pub water_stored_l: f32,
    /// Tap-water items and litres per unit (data/containers/fluids.ron), so
    /// the Crafting page counts what the tanks can supply (2026-09-26). Set by
    /// every load and reload of the registries (engine/registry_reload.rs `mirror`).
    pub tap_litres: std::collections::HashMap<String, f32>,
    /// Electric station types with no powered machine right now (2026-09-26).
    pub unpowered_station_types: std::collections::HashSet<String>,
    pub water_capacity_l: f32,
    pub water_days_autonomy: f32,
    /// Live home AIR readout (v0.617), mirrored from AtmosphereSystem each frame: O2/CO2 percent, total
    /// pressure (atm), temperature (C), and whether the mix is breathable.
    pub air_o2_pct: f32,
    pub air_co2_pct: f32,
    pub air_pressure_atm: f32,
    pub air_temp_c: f32,
    pub air_breathable: bool,
    /// Construction mode (v0.453): show the home's roof/ceiling. Default OFF so the sky
    /// (stars + the real solar system) stays visible from inside; toggle on for atmosphere
    /// tests or a sealed look.
    pub show_roof: bool,
    /// The ship generator's zone view (engine/zone_view.rs): the world ship alone, or every size
    /// beside it, whole or cut open. The Z key steps it; never saved.
    pub zone_view: ZoneView,
    /// How the zone view draws: zone colours or materials (the X key); never saved.
    pub zone_look: ZoneLook,
    /// A showcase pin over drums.ron's world ship (`zone_view_ship`): a rig's vantage per size.
    pub zone_view_ship: Option<String>,
    /// F11 live weather panel (v0.1050). Permanent operator tooling: the
    /// ocean's character is wind-driven, so this is how the sea gets reviewed.
    pub show_weather_panel: bool,
    /// True while the panel is driving the weather (random rolls suspended).
    pub weather_manual: bool,
    pub weather_pick_condition: humanity_systems::weather::WeatherCondition,
    pub weather_pick_intensity: f32,
    pub weather_pick_wind: f32,
    /// The selected preset's "what to look for" line, shown under the grid.
    pub weather_pick_note: String,
    /// Set on a condition pick so the sim re-runs its 30 s transition.
    pub weather_retrigger: bool,
    /// Time-of-day scrubber (v0.1224). The clock lives inside TimeSystem's own
    /// accumulator (the DataStore copy is overwritten every tick), so the panel
    /// cannot just poke `game_time`: it drains these into the
    /// `time_set_hour_request` / `time::HOLD_SLOT` channels, the same
    /// pattern the screenshot hook has used since v0.871. Until now that hook
    /// was the ONLY way to move the clock - there was no in-app control at all,
    /// which the GUI-first rule does not allow for something this central to
    /// reviewing sky, sea and lighting.
    pub time_hour_request: Option<f32>,
    /// A hold on the clock's speed to send (`time::request_speed_hold`):
    /// Some(Some(0)) holds it still, Some(None) lets it go to the setting.
    pub time_scale_request: Option<Option<f32>>,
    /// Last hour the scrubber published, so the slider does not fight the
    /// running clock while the operator is dragging it.
    pub time_pick_hour: f32,
    /// Whether the clock is held still (speed 0), which is what makes a
    /// lighting or sky comparison repeatable. Its speed is settings.time_speed.
    pub time_frozen: bool,
    /// Home-station attitude, mirrored for the F11 panel (v0.1225).
    ///
    /// This is the operator's own proposal - "add a control to the mothership
    /// to actually change its orientation to also change that of the lighting"
    /// - and it is a LIGHTING control, which is why it lives beside the clock
    /// rather than in Settings. Nadir-pointing is how real stations fly and is
    /// what gives the homestead a day; Inertial is the old frozen behaviour,
    /// kept as a deliberate choice instead of an accident.
    pub station_nadir: bool,
    pub station_yaw_deg: f32,
    pub station_pitch_deg: f32,
    pub station_roll_deg: f32,
    /// reuse: a request: set when the panel changes attitude; the frame loop applies it.
    pub station_attitude_dirty: bool,
    /// One-line orbit summary published by the frame loop for the panel.
    pub station_readout: String,
    /// The placed in-world screen whose settings panel is open (its instance id), opened by the
    /// cog on its picture in the build editor (2026-11-06, `gui::pages::screen_settings`).
    pub screen_settings_open: Option<String>,
    /// Star catalog tier chooser (v0.800 rung 2; 2026-07-11 rung 4 adds the ultra tier). The
    /// Settings > Graphics card sets the request fields with the tier the user clicked; lib.rs
    /// consumes them (it owns data_dir + the download thread). One download at a time: the dl
    /// slot carries (tier, progress) where progress is (downloaded_bytes, total_bytes,
    /// stage); None = no download running.
    pub star_catalog_download: Option<crate::renderer::stars::StarCatalogTier>,
    pub star_catalog_remove: Option<crate::renderer::stars::StarCatalogTier>,
    pub star_catalog_dl: Option<(
        crate::renderer::stars::StarCatalogTier,
        std::sync::Arc<std::sync::Mutex<(u64, u64, SkyDownload)>>,
    )>,
    /// Installed size in bytes per DOWNLOADABLE tier, indexed by StarCatalogTier::index()
    /// (the standard catalog always ships with the app and is not tracked here). Refreshed by
    /// lib.rs at init and after download/remove, not polled per frame.
    pub star_catalog_installed: [Option<u64>; 2],
    /// Ultra Milky Way glow download (2026-07-11): same plumbing as the star catalog
    /// fields above but for the single downloadable galaxy_glow_ultra.png (16384x8192,
    /// ~99 MB). The Settings > Graphics glow chooser sets the request bools; lib.rs
    /// consumes them (it owns data_dir + the download thread). Progress =
    /// (downloaded_bytes, total_bytes, stage); None = no download running.
    pub galaxy_glow_download: bool,
    pub galaxy_glow_remove: bool,
    pub galaxy_glow_dl: Option<std::sync::Arc<std::sync::Mutex<(u64, u64, SkyDownload)>>>,
    /// Installed size in bytes of data/galaxy_glow_ultra.png; None = not downloaded.
    /// Refreshed by lib.rs at init and after download/remove, not polled per frame.
    pub galaxy_glow_installed: Option<u64>,
    /// Death & recovery (v0.745, loop-map rung 1): Some(cause) while the
    /// player is dead — the death screen overlay shows it ("starvation",
    /// "suffocation", an effect name...). Cleared by respawn.
    pub player_death_cause: Option<String>,
    /// What the death cost in the Death mode chosen, the pack prompt and the rules
    /// (2026-10-04, systems::death_pack; set by engine/death_pack.rs).
    pub death_pack: humanity_systems::death_pack::DeathPackHud,
}

/// Where a sky download is (a star catalogue, the sharper Milky Way glow): set by its thread
/// (engine/frame_tail.rs) and put into words by the page that draws it, so the words follow the
/// app's language and no code reads them back.
#[derive(Debug, Clone, PartialEq)]
pub enum SkyDownload {
    Connecting,
    Downloading,
    Verifying,
    Done,
    /// It stopped, and why.
    Failed(String),
}

impl SkyDownload {
    pub fn failed(&self) -> bool {
        matches!(self, Self::Failed(_))
    }

    pub fn words(&self) -> String {
        use humanity_core::i18n::{t, tf};
        match self {
            Self::Connecting => t("chat.left_panel.connecting").to_string(),
            Self::Downloading => t("graphics.sky_download.downloading").to_string(),
            Self::Verifying => t("graphics.sky_download.verifying").to_string(),
            Self::Done => t("tasks.status_done").to_string(),
            Self::Failed(why) => tf("graphics.sky_download.failed", &[("why", why)]),
        }
    }
}

impl Default for WorldArea {
    fn default() -> Self {
        Self {
            show_hud: true,
            sight_blockers: Default::default(),
            room_bounds: Vec::new(),
            tram_card: None,
            in_tram: None,
            crew_labels: Vec::new(),
            target_markers: Vec::new(),
            attack: None,
            out_of_use: Vec::new(),
            drills_can: Vec::new(),
            attack_job: None,
            giving: Default::default(),
            hit_marks: Vec::new(),
            #[cfg(feature = "native")]
            guide: None,
            own_home: None,
            own_home_live: false,
            underwater: false,
            underwater_depth_m: 0.0,
            station_off: glam::Vec3::ZERO,
            home_rot: glam::Quat::IDENTITY,
            compass_north_yaw: Some(0.0),
            world_entered: false,
            world_running: false,
            stations_here: std::collections::HashSet::new(),
            stations_where: Default::default(),
            surface_altitude_m: None,
            surface_gravity_now: None,
            carry: Default::default(),
            surface_speed_mult: 1.0,
            vitals: GuiVitals::default(),
            views_on_screen: Vec::new(),
            prev_views_on_screen: Vec::new(),
            player_health: 100.0,
            player_health_max: 100.0,
            inventory_items: Vec::new(),
            game_time: None,
            weather: None,
            power_generation: 0.0,
            power_battery_wh: 0.0,
            power_battery_capacity_wh: 0.0,
            power_autonomy_hours: 0.0,
            power_ship: Default::default(),
            colony_plant: None,
            ship_air: None,
            yard: None,
            power_consumption: 0.0,
            power_balance: 0.0,
            water_production_lpm: 0.0,
            water_demand_lpm: 0.0,
            water_stored_l: 0.0,
            tap_litres: Default::default(),
            unpowered_station_types: Default::default(),
            water_capacity_l: 0.0,
            water_days_autonomy: 0.0,
            air_o2_pct: 0.0,
            air_co2_pct: 0.0,
            air_pressure_atm: 0.0,
            air_temp_c: 0.0,
            air_breathable: false,
            show_roof: false,

            zone_view: ZoneView::Ship,
            zone_look: ZoneLook::Materials,
            zone_view_ship: None,
            show_weather_panel: false,
            weather_manual: false,
            weather_pick_condition: humanity_systems::weather::WeatherCondition::Clear,
            weather_pick_intensity: 0.0,
            weather_pick_wind: 8.0,
            weather_pick_note: String::new(),
            weather_retrigger: false,
            time_hour_request: None,
            time_scale_request: None,
            time_pick_hour: 8.0,
            time_frozen: false,
            station_nadir: true,
            station_yaw_deg: 0.0,
            station_pitch_deg: 0.0,
            station_roll_deg: 0.0,
            station_attitude_dirty: false,
            station_readout: String::new(),
            screen_settings_open: None,
            star_catalog_download: None,
            star_catalog_remove: None,
            star_catalog_dl: None,
            star_catalog_installed: [None; 2],
            galaxy_glow_download: false,
            galaxy_glow_remove: false,
            galaxy_glow_dl: None,
            galaxy_glow_installed: None,
            player_death_cause: None,
            death_pack: Default::default(),
        }
    }
}
