//! Crewed stations: the player's homestead as a real orbiting, pointed object.
//!
//! See [`orbit`] for the mechanics and for why attitude, not position, is what
//! makes the homestead's lighting follow the clock.
//!
//! Infinite-of-X: a station is a data file, never a constant in code. Before
//! this module the home's orbit was four hardcoded numbers inside the frame loop
//! in `lib.rs`, which meant there could only ever be exactly one station and its
//! orbit could not be changed without a recompile.

pub mod orbit;
pub mod ride;
pub mod station_keeping;

pub use orbit::{AttitudeMode, OrbitDef, PeriodSpec, PointsAt, StationDef};

use std::path::Path;

/// The rotation that takes a WORLD direction into the render frame.
///
/// While riding the station the render frame IS the hull's body frame, so the
/// world has to be counter-rotated into it; off the station it is world-aligned
/// and this is the identity. Rotating the WORLD rather than the hull is what
/// keeps this change small: home-local coordinates, colliders and the whole
/// `station_off` translation path are untouched, and every external thing (sun,
/// Earth, planets) passes through one transform.
///
/// Every consumer must use this, not its own inverse: a site that forgets it
/// leaves the sun sweeping the deck while Earth sits frozen in the window.
pub fn hull_frame_rot(riding: bool, station_rot: glam::DQuat) -> glam::DQuat {
    if riding {
        station_rot.inverse()
    } else {
        glam::DQuat::IDENTITY
    }
}

/// The rotation taking a RENDER-frame direction back out into world axes -
/// the inverse of [`hull_frame_rot`].
///
/// Needed by anything drawn in WORLD/celestial coordinates that is handed a
/// render-frame direction. The star field is the case that motivated it: its
/// sky rotation is built from the camera's forward/up, which while riding are
/// hull-frame vectors, so without this the whole sky is pinned to the deck and
/// turns with the station instead of standing still.
pub fn render_to_world_rot(riding: bool, station_rot: glam::DQuat) -> glam::DQuat {
    if riding {
        station_rot
    } else {
        glam::DQuat::IDENTITY
    }
}

/// The rotation taking the HOME's axes into the render frame: the turn half of where the home is
/// drawn (its translation is the engine's `station_off`). Everything the home holds (its draw
/// lists, its lights and labels, the generated ship's patches) is in home metres, hull axes.
/// Riding the station the render frame is the hull's, so this is the identity, exactly; off the
/// ship's frame the render frame is world-aligned and the home turns by the ship's attitude, so
/// the distant ship is drawn as it stands, not squared to world axes until the hand-over
/// (world-frames-and-coordinates.md section 2.2a, rung 6). It equals
/// `hull_frame_rot(riding, station_rot) * station_rot`, written out so riding gives the identity
/// bit for bit.
pub fn home_render_rot(riding: bool, station_rot: glam::DQuat) -> glam::DQuat {
    if riding {
        glam::DQuat::IDENTITY
    } else {
        station_rot
    }
}

/// Convenience: apply [`hull_frame_rot`] to a direction or offset.
pub fn to_hull(riding: bool, station_rot: glam::DQuat, v: glam::DVec3) -> glam::DVec3 {
    if riding {
        station_rot.inverse() * v
    } else {
        v
    }
}

/// What the compass at the top of the screen shows where the player stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Compass {
    /// On a planet's ground: north, east, south, west. The camera's yaw there is measured from true north
    /// (`camera_angles::tangent_basis`), so N is at yaw 0.
    #[default]
    Planet,
    /// Aboard: the bow and the stern. The camera's yaw aboard turns about hull +Y from hull -Z, and the hull
    /// lies along its own X with the stern at +X, whichever plate of a ring's floor you stand on.
    Ship,
    /// Free in space nothing lies level, so there is nothing to show.
    None,
}

impl Compass {
    /// ABOARD IT IS THE SHIP'S OWN DIRECTIONS (2026-12-25). It was Earth's north, which lay along the deck while the
    /// floor pointed at Earth. With the disc at the star north is straight up at the first homes, across the street a
    /// quarter of the way round the ring, and nowhere on the floor's map; fore and aft are the same for everybody.
    pub fn of(on_ground: bool, riding: bool) -> Self {
        match (on_ground, riding) {
            (true, _) => Compass::Planet,
            (false, true) => Compass::Ship,
            (false, false) => Compass::None,
        }
    }

    /// Its marks: the camera's yaw toward each (forward = (sin yaw, 0, -cos yaw)) and its letters' or word's key.
    /// The first is the one drawn in red.
    pub fn marks(self) -> &'static [(f32, &'static str)] {
        use std::f32::consts::{FRAC_PI_2, PI};
        match self {
            Compass::Planet => &[(0.0, "hud.compass.n"), (FRAC_PI_2, "hud.compass.e"), (PI, "hud.compass.s"), (-FRAC_PI_2, "hud.compass.w")],
            Compass::Ship => &[(-FRAC_PI_2, "hud.compass.bow"), (FRAC_PI_2, "hud.compass.stern")],
            Compass::None => &[],
        }
    }
}

/// Load every `data/stations/*.ron`.
///
/// A missing or unreadable directory is not fatal: the caller falls back to the
/// built-in default so a broken data edit cannot make the world unenterable.
pub fn load_all(data_dir: &Path) -> Vec<StationDef> {
    let dir = data_dir.join("stations");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        log::warn!("stations: no {} directory, using the default", dir.display());
        return Vec::new();
    };
    let mut out = Vec::new();
    for e in entries.flatten() {
        let p = e.path();
        if p.extension().and_then(|s| s.to_str()) != Some("ron") {
            continue;
        }
        match std::fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|t| {
            ron::from_str::<StationDef>(&t).map_err(|e| e.to_string())
        }) {
            Ok(def) => {
                log::info!("stations: loaded {} ({})", def.id, p.display());
                out.push(def);
            }
            Err(err) => log::warn!("stations: {} failed to parse: {err}", p.display()),
        }
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

/// The home station, either from data or the built-in fallback.
pub fn home(defs: &[StationDef]) -> StationDef {
    defs.iter()
        .find(|d| d.id == "home")
        .cloned()
        .unwrap_or_else(default_home)
}

/// Built-in fallback so a missing data file degrades to a sensible station
/// rather than to no station.
pub fn default_home() -> StationDef {
    StationDef {
        id: "home".to_string(),
        name: "The mothership".to_string(),
        parent: "earth".to_string(),
        orbit: OrbitDef {
            period: PeriodSpec::Synchronous,
            eccentricity: 0.0,
            inclination_deg: 0.0,
            raan_deg: 0.0,
            arg_periapsis_deg: 0.0,
            mean_anomaly_at_epoch_deg: -122.3,
            epoch_game_seconds: 0.0,
        },
        attitude: AttitudeMode::new(PointsAt::SternAtStar, [0.0; 3]),
        local_frame: ride::LocalFrameDef::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THE HOME'S TURN (world frames 2.2a, rung 6): a home direction reaches the render frame the
    /// way the hull's own turn and then the world's into the render frame take it, riding and off
    /// the station alike; riding, the turn is the identity exactly, so nothing aboard moves by a
    /// rounding.
    #[test]
    fn the_home_turns_into_the_render_frame_by_the_ships_attitude_off_its_frame() {
        let q = glam::DQuat::from_euler(glam::EulerRot::YXZ, 0.7, -0.3, 1.1);
        assert_eq!(home_render_rot(true, q), glam::DQuat::IDENTITY);
        let v = glam::DVec3::new(0.3, -1.2, 2.5);
        for riding in [true, false] {
            let a = home_render_rot(riding, q) * v;
            let b = hull_frame_rot(riding, q) * (q * v);
            assert!((a - b).length() < 1e-12, "riding {riding}: {a} against {b}");
        }
        assert!((home_render_rot(false, q) * v - v).length() > 0.1, "off the station the home turns");
    }

    /// The shipped data file must parse, and must be the synchronous orbit the
    /// engine assumes when it says the home hangs over one spot on Earth. A
    /// silent parse failure would fall back to the default and look identical,
    /// so this asserts the FILE parses rather than that some station exists.
    /// It also holds the ship to its one name: the website's copy is the file's.
    #[test]
    fn shipped_home_station_parses_and_is_synchronous() {
        let p = Path::new(env!("HUMANITY_REPO_ROOT"))
            .join("data")
            .join("stations")
            .join("home.ron");
        let text = std::fs::read_to_string(&p)
            .unwrap_or_else(|e| panic!("data/stations/home.ron must ship: {e}"));
        let def: StationDef = ron::from_str(&text)
            .unwrap_or_else(|e| panic!("data/stations/home.ron must parse: {e}"));
        assert_eq!(def.id, "home");
        let fleet = std::fs::read_to_string(Path::new(env!("HUMANITY_REPO_ROOT")).join("data/fleet.json")).expect("data/fleet.json ships");
        let fleet: serde_json::Value = serde_json::from_str(&fleet).expect("data/fleet.json parses");
        let web = fleet.as_array().into_iter().flatten().find(|s| s["id"] == "home").expect("the ship is in data/fleet.json");
        assert_eq!(web["name"], def.name.as_str(), "data/fleet.json is the website's copy of the ship's name in data/stations/home.ron: write it there too");
        assert_eq!(def.parent, "earth");
        assert_eq!(def.orbit.period, PeriodSpec::Synchronous);
        assert_eq!(def.attitude, default_home().attitude, "the fallback points the same way");
        assert_eq!(def.attitude.points_at(), PointsAt::SternAtStar, "the disc faces the star (the operator, 2026-12-24)");
        // The ship's own frame is written out in the file (2026-12-18), so it is the file's rule
        // and a modder's to change, and it is the one the fallback carries.
        assert!(text.contains("local_frame"), "home.ron writes its local_frame out");
        assert_eq!(def.local_frame, default_home().local_frame, "the fallback reaches as far as the shipped ship");
        assert!(
            def.local_frame.reach_radii > 1.0 && def.local_frame.release_factor > 1.0,
            "the frame reaches past the hull and lets go past where it joins"
        );
    }

    /// ABOARD, THE COMPASS NAMES THE BOW AND THE STERN, and looking where it says, the camera looks along the hull that
    /// way, whatever the ship points at; at the star, the stern's mark is the star's own bearing. On a planet it is
    /// N, E, S and W with N at yaw 0, as it always was, and free in space there is none.
    #[test]
    fn aboard_the_compass_names_the_bow_and_the_stern() {
        let look = |yaw: f32| humanity_core::dev_travel::look_dir(yaw, 0.0);
        let ship = Compass::of(false, true).marks();
        assert_eq!(ship.iter().map(|m| m.1).collect::<Vec<_>>(), ["hud.compass.bow", "hud.compass.stern"]);
        assert!((look(ship[0].0) - glam::DVec3::NEG_X).length() < 1e-6, "the bow is at -X: {:?}", look(ship[0].0));
        assert!((look(ship[1].0) - glam::DVec3::X).length() < 1e-6, "and the disc at the stern at +X");
        let sky = 8.4e8;
        let rot = orbit::attitude_round_earth(&default_home().attitude, glam::DVec3::new(4.2e7, 0.0, 0.0), glam::DVec3::ZERO, sky);
        assert!((render_to_world_rot(true, rot) * look(ship[1].0)).dot(humanity_core::cosmos::sun_from_earth(sky)) > 0.999_999, "as the mothership flies, aft is the star's way");
        let planet = Compass::of(true, true).marks();
        assert_eq!(planet.iter().map(|m| m.1).collect::<Vec<_>>(), ["hud.compass.n", "hud.compass.e", "hud.compass.s", "hud.compass.w"]);
        assert_eq!(planet[0].0, 0.0);
        assert!(Compass::of(false, false).marks().is_empty());
    }
}
