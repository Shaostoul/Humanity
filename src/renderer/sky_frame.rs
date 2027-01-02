//! Where the stars are, and how much of them a person can see (2026-10-04).
//!
//! Two pure functions the star pass needs every frame, kept apart from the
//! GPU code in `stars.rs` so the arithmetic is tested on its own:
//!
//! 1. [`equatorial_to_world`]: the turn that puts the star catalogue's sky
//!    (J2000 equatorial, x = the March equinox, z = the north celestial pole)
//!    into this engine's world frame (the ecliptic's plane flat, +X the same equinox).
//! 2. [`twilight_fades`]: how much of the Milky Way, the constellations' lines
//!    and the brightest stars' halos survive the sky brightening at dawn and
//!    dusk. The stars themselves have their own light (`stars::star_light`).
//!
//! WHY THE SKY NEEDED A TURN (BUG-139). The star pass drew the catalogue in
//! its raw axes, so the north celestial pole sat at world +Z while Earth spins
//! about world +Y. Polaris was on the sky's equator, rising and setting, and
//! from Silverdale before dawn the south-east showed the southern Milky Way
//! around Crux and Carina, which never rises at 47.6 degrees north. Every
//! night sky in the game was the wrong one.
//!
//! THE STARS STAND STILL AND EARTH LEANS (2026-12-24). The world's frame is the
//! ecliptic's of J2000 (`cosmos::world_from_ecliptic`), and Earth's axis leans in
//! it by 23.4 degrees (`cosmos::earth_equator`), so the catalogue's sky is one
//! fixed turn away, the same on every date. The time the stars rise follows from
//! Earth's own turn: its clock is the Sun's (`dev_travel::planet_spin_from_time`),
//! so at local solar time T the meridian carries right ascension
//! `ra_sun + (T - 12 h)`, which is the definition of apparent solar time.
//!
//! Until then Earth stood upright and the whole sky was turned each day to set
//! the Sun on its right ascension. The stars were right by night, but the Sun, the
//! Moon and the planets kept to the sky's equator: up to 23.4 degrees off, and a
//! noon as high in December as in June.

use glam::DQuat;

/// The turn from the star catalogue's equatorial axes (J2000) into the world frame.
///
/// The catalogue's x axis, the March equinox, is the world's +X. Its pole (+z)
/// leans from the ecliptic's (+Y) by the obliquity, so the turn is one about X: a
/// quarter turn takes z to +Y, and the obliquity leans it over.
pub fn equatorial_to_world() -> DQuat {
    DQuat::from_rotation_x(-(std::f64::consts::FRAC_PI_2 + humanity_core::cosmos::OBLIQUITY_J2000_DEG.to_radians()))
}

/// How much of each sky layer is drawn, 0..1: the star camera's fade slot
/// (see `StarRenderer::update_camera`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkyFades {
    /// The Milky Way glow.
    pub glow: f32,
    /// The constellations' lines.
    pub figures: f32,
    /// The halos on the brightest stars (magnitude 2 and brighter).
    pub halos: f32,
    /// The share of a planet's air that is overhead: 1 on the ground, 0 in space.
    pub air: f32,
}

impl SkyFades {
    /// Nothing faded: space.
    pub const FULL: SkyFades = SkyFades { glow: 1.0, figures: 1.0, halos: 1.0, air: 0.0 };

    /// The four floats the shaders read (`camera.sun_color` in the star
    /// camera's uniform): x = figures, y = halos, z = unused, w = glow.
    pub fn as_uniform(self) -> [f32; 4] {
        [self.figures, self.halos, 0.0, self.glow]
    }
}

fn smoothstep(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// What a person under the sky can still see of it with the sun at
/// `sun_elevation_deg` (negative below the horizon), standing `altitude_m`
/// over the ground.
///
/// What hides the stars is the sky getting brighter
/// than they are, which follows the sun's depression below the horizon, in
/// this order: the Milky Way first (it needs a fully dark sky), then the lines
/// drawn between the stars, and the halos of the brightest (magnitude 2 and
/// brighter) last. Each star goes when the sky outshines its own light.
///
/// The ramps are the naked-eye limits ([`NAKED_EYE`]) since 2026-12-22, when the drawn sky got its
/// real twilight (BUG-141). Before that it stayed black until the sun was about 5 degrees down, and
/// the stars had to stay later than they do in life so the frame was never empty.
///
/// Above the air there is no sky to hide them: the fades ease back to full
/// between 60 and 120 km, so nothing pops at the daylight gate's 120 km line.
pub fn twilight_fades(sun_elevation_deg: f64, altitude_m: f64) -> SkyFades {
    let up_in_the_air = 1.0 - smoothstep(60_000.0, 120_000.0, altitude_m);
    let fade = |[full_at, gone_at]: [f64; 2]| {
        let seen = 1.0 - smoothstep(full_at, gone_at, sun_elevation_deg);
        (1.0 - up_in_the_air * (1.0 - seen)) as f32
    };
    SkyFades { glow: fade(NAKED_EYE.glow), figures: fade(NAKED_EYE.figures), halos: fade(NAKED_EYE.halos), air: up_in_the_air as f32 }
}

/// How high the Sun would stand, in degrees, in a twilight whose sky gives level ground `lux`: 3.4 with the Sun
/// 6 degrees down and 0.008 with it 12 down, by a steady factor for each degree.
pub fn sky_as_twilight_deg(lux: f64) -> f64 {
    let per_degree = (3.4f64 / 0.008).log10() / 6.0;
    -6.0 + (lux.max(1.0e-9) / 3.4).log10() / per_degree
}

/// The same for a sky the Moon lights with `moon_lux` on level ground: the sky gives about a fifth as much light as
/// the Moon itself. So a high full Moon's sky is a twilight 10 to 11 degrees down: no Milky Way, and only the
/// brighter stars.
pub fn moonlit_as_twilight_deg(moon_lux: f32) -> f64 {
    const SKY_SHARE: f64 = 0.2;
    sky_as_twilight_deg(moon_lux as f64 * SKY_SHARE)
}

/// What is left of the sky's layers through the roof of a ring whose panes shine with `lux` on its deck
/// (data/ship/sunline.ron `sky`): the ship's own day hides the stars as Earth's does, and with clear panes there is only space.
pub fn under_panes(lux: f32) -> SkyFades {
    let deg = sky_as_twilight_deg(lux as f64);
    // A star's own light counts for as much as the first ramp has gone, so none pops as the panes clear.
    SkyFades { air: smoothstep(NAKED_EYE.glow[0], NAKED_EYE.glow[1], deg) as f32, ..twilight_fades(deg, 0.0) }
}

impl SkyFades {
    /// What an eye used to `nits` sees of these over no air at all: beside a sunlit hull, Earth or the Moon space is black, because the
    /// eye has closed down. Every star then shows no more than its own light, and the glow, the lines and the halos go in that
    /// order. `least` of it all stays (Settings > Graphics > Sky: 0 is a real eye, 1 a film's sky). Under air this changes nothing.
    pub fn beside_light(self, nits: f32, least: f32) -> SkyFades {
        let up = f64::from(nits.max(1.0e-9)).log10();
        let out = (1.0 - self.air) * (1.0 - least.clamp(0.0, 1.0));
        let gone = |[full_at, gone_at]: [f64; 2]| out * smoothstep(full_at.log10(), gone_at.log10(), up) as f32;
        SkyFades {
            glow: self.glow * (1.0 - gone(EYE_USED_TO.glow)),
            figures: self.figures * (1.0 - gone(EYE_USED_TO.figures)),
            halos: self.halos * (1.0 - gone(EYE_USED_TO.halos)),
            air: self.air + gone(EYE_USED_TO.glow),
        }
    }

    /// Whether nothing of the stars is left to see, and none need be drawn.
    pub fn gone(&self) -> bool {
        self.glow <= 0.0 && self.figures <= 0.0 && self.halos <= 0.0 && self.air >= 1.0
    }
}

/// Where each layer is fully seen and where it is gone, as sun elevations in
/// degrees: `[full, gone]` for the glow, the lines and the halos.
pub struct TwilightRamps {
    pub glow: [f64; 2],
    pub figures: [f64; 2],
    pub halos: [f64; 2],
}

/// The nits an eye is used to at which each layer is still seen in full and at which it is gone, with no bright air before it: the
/// Milky Way's glow gives about a thousandth of a nit, and a star of the first magnitude is still seen at dusk.
const EYE_USED_TO: TwilightRamps = TwilightRamps { glow: [0.02, 2.0], figures: [0.05, 10.0], halos: [1.0, 300.0] };

/// The naked-eye limits for a dark-adapted eye: the Milky Way is gone with the sun 12 degrees down,
/// the field is down to first-magnitude stars by 7 down, and the brightest go at sunrise.
pub const NAKED_EYE: TwilightRamps = TwilightRamps { glow: [-18.0, -12.0], figures: [-18.0, -7.0], halos: [-10.0, 0.0] };

#[cfg(test)]
mod tests {
    use super::*;
    use glam::DVec3;

    const SILVERDALE: (f64, f64) = (47.645, -122.695);

    /// By day a ring's roof is a bright sky with no star in it, and none is drawn; as the panes clear the stars come out one kind after
    /// another, the brightest first, and at night they are all there.
    /// Seen red 2026-12-25 with the air left as Earth's: "at night: SkyFades { glow: 1.0, figures: 1.0, halos: 1.0, air: 1.0 }".
    #[test]
    fn under_shining_panes_there_are_no_stars() {
        assert!(under_panes(3000.0).gone(), "at noon");
        let night = under_panes(0.0);
        assert!(night.glow >= 1.0 && night.figures >= 1.0 && night.halos >= 1.0 && night.air <= 0.0, "at night: {night:?}");
        let dusk: Vec<SkyFades> = (0..60).map(|k| under_panes(3000.0 * 0.7f32.powi(k))).collect();
        for w in dusk.windows(2) {
            assert!(w[1].glow >= w[0].glow && w[1].halos >= w[0].halos && w[1].air <= w[0].air, "darker, and fewer stars: {w:?}");
        }
        let out = |what: fn(&SkyFades) -> bool| dusk.iter().position(what).expect("it comes out before the panes are clear");
        assert!(out(|f| f.halos > 0.0) < out(|f| f.glow > 0.0), "the bright stars before the Milky Way");
    }

    /// Beside a sunlit hull an eye sees no star, in the dark every one, and the setting leaves as much as it says; from the ground
    /// nothing changes.
    /// Seen red 2026-12-26 with the eye's level ignored: "beside the hull: SkyFades { glow: 1.0, figures: 1.0, halos: 1.0, air: 0.0 }".
    #[test]
    fn beside_a_sunlit_hull_space_is_black() {
        let hull = SkyFades::FULL.beside_light(5000.0, 0.0);
        assert!(hull.gone(), "beside the hull: {hull:?}");
        assert_eq!(SkyFades::FULL.beside_light(0.001, 0.0), SkyFades::FULL, "in the dark");
        assert_eq!(SkyFades::FULL.beside_light(5000.0, 1.0), SkyFades::FULL, "a film's sky");
        let some = SkyFades::FULL.beside_light(5000.0, 0.25);
        assert!((some.glow - 0.25).abs() < 1.0e-6 && !some.gone(), "a quarter of it: {some:?}");
        let window = SkyFades::FULL.beside_light(5.0, 0.0);
        assert!(window.glow <= 0.0 && window.halos > 0.5, "from a lit room the brightest are left: {window:?}");
        let night = twilight_fades(-30.0, 100.0);
        assert_eq!(night.beside_light(5000.0, 0.0), night, "on the ground");
    }

    /// Days since J2000.0 of a UTC instant (the engine's own time base:
    /// `unix - 946_728_000`, over a day).
    fn days(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> f64 {
        // Days from 1970-01-01 to the civil date (Howard Hinnant's algorithm).
        let (y, mo) = if mo <= 2 { (y - 1, mo + 9) } else { (y, mo - 3) };
        let era = y.div_euclid(400);
        let yoe = (y - era * 400) as i64;
        let doy = (153 * mo as i64 + 2) / 5 + d as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        let unix_days = era as i64 * 146_097 + doe - 719_468;
        let unix = unix_days as f64 * 86_400.0 + (h * 3600 + mi * 60) as f64;
        (unix - 946_728_000.0) / 86_400.0
    }

    fn equatorial(ra_deg: f64, dec_deg: f64) -> DVec3 {
        let (ra, dec) = (ra_deg.to_radians(), dec_deg.to_radians());
        DVec3::new(dec.cos() * ra.cos(), dec.cos() * ra.sin(), dec.sin())
    }

    /// The real sun's apparent right ascension and declination, radians, both of the
    /// date, `n` days after J2000: the Astronomical Almanac's low-precision solar
    /// coordinates, good to about 0.01 degree between 1950 and 2050.
    fn real_sun(n: f64) -> (f64, f64) {
        let l = (280.460 + 0.985_647_4 * n).to_radians();
        let g = (357.528 + 0.985_600_3 * n).to_radians();
        let lambda = l + (1.915 * g.sin() + 0.020 * (2.0 * g).sin()).to_radians();
        let eps = (23.439 - 0.000_000_4 * n).to_radians();
        ((eps.cos() * lambda.sin()).atan2(lambda.cos()), (eps.sin() * lambda.sin()).asin())
    }

    /// The sun's world direction from Earth, by the orbits the sky is drawn from.
    fn game_sun(n: f64) -> DVec3 {
        -humanity_core::cosmos::body_world_position_3d_au(humanity_core::cosmos::find_body("earth").unwrap(), n * 86_400.0).normalize()
    }

    /// Altitude and compass azimuth (degrees) of a catalogue direction for an
    /// observer the game places at `lat, lon` with the game clock at `hour`
    /// (the global, longitude-0 hour), through the game's own placement:
    /// Earth's turn (`cosmos::earth_turn`), the ground from `latlon_to_dir_f64`
    /// turned by it, east and north from that up and Earth's axis.
    fn game_alt_az(star: DVec3, n: f64, lat: f64, lon: f64, hour: f64) -> (f64, f64) {
        alt_az(equatorial_to_world() * star, n, lat, lon, hour)
    }

    /// The same of a direction in the world.
    fn alt_az(w: DVec3, n: f64, lat: f64, lon: f64, hour: f64) -> (f64, f64) {
        let turn = humanity_core::cosmos::earth_turn(hour, n * 86_400.0);
        let up = turn * humanity_terrain::osm_region::latlon_to_dir_f64(lat, lon);
        let east = (turn * DVec3::Y).cross(up).normalize();
        let north = up.cross(east);
        (w.dot(up).asin().to_degrees(), w.dot(east).atan2(w.dot(north)).to_degrees().rem_euclid(360.0))
    }

    /// The real sky, from the IAU sidereal-time formula: altitude and azimuth
    /// of a star at a UTC moment (days since J2000) from `lat, lon`. The place
    /// is the catalogue's, of J2000; sidereal time counts from the equinox of the
    /// date, so the star is carried to the date first (the Almanac's rates:
    /// 3.075 and 1.336 seconds of time a year, and 20.04 arcseconds).
    fn real_alt_az(ra_deg: f64, dec_deg: f64, n: f64, lat: f64, lon: f64) -> (f64, f64) {
        let (years, ra0, dec0) = (n / 365.25, ra_deg.to_radians(), dec_deg.to_radians());
        let ra_deg = ra_deg + years * (3.074_96 + 1.336_21 * ra0.sin() * dec0.tan()) * 15.0 / 3600.0;
        let dec_deg = dec_deg + years * 20.043_1 * ra0.cos() / 3600.0;
        let gmst = (280.460_618_37 + 360.985_647_366_29 * n).rem_euclid(360.0);
        let ha = (gmst + lon - ra_deg).to_radians();
        let (d, la) = (dec_deg.to_radians(), lat.to_radians());
        let alt = (la.sin() * d.sin() + la.cos() * d.cos() * ha.cos()).asin();
        let az = (-d.cos() * ha.sin()).atan2(la.cos() * d.sin() - la.sin() * d.cos() * ha.cos());
        (alt.to_degrees(), az.to_degrees().rem_euclid(360.0))
    }

    /// The game clock that puts the sun where it really is at that moment:
    /// the sun's real hour angle at longitude 0, read as a 24-hour dial
    /// (the clock is longitude-0 apparent solar time by construction).
    fn game_hour_for(n: f64) -> f64 {
        let gmst = (280.460_618_37 + 360.985_647_366_29 * n).rem_euclid(360.0);
        let ha = (gmst - real_sun(n).0.to_degrees() + 540.0).rem_euclid(360.0) - 180.0;
        12.0 + ha / 15.0
    }

    fn close_angle(a: f64, b: f64) -> f64 {
        ((a - b + 540.0).rem_euclid(360.0) - 180.0).abs()
    }

    /// THE SUN STANDS WHERE IT DOES IN LIFE, ALL YEAR (2026-12-24): the drawn sun's
    /// right ascension and declination on Earth's leaning equator, against the
    /// Almanac's formula every ten days of ten years, and that formula against the
    /// equinoxes (2026-03-20 14:46 and 2026-09-23 00:05 UTC). Until Earth leaned the
    /// declination was 0 on every date.
    #[test]
    fn the_sun_has_the_right_height_on_every_date() {
        for (n, ra) in [(days(2026, 3, 20, 14, 46), 0.0), (days(2026, 9, 23, 0, 5), 180.0)] {
            let (r, d) = real_sun(n);
            assert!(close_angle(r.to_degrees(), ra) < 0.1 && d.to_degrees().abs() < 0.05, "the formula at an equinox: {r} {d}");
        }
        for k in 0..365 {
            let n = days(2022, 1, 1, 0, 0) + 10.0 * k as f64;
            let (ra, dec) = humanity_core::cosmos::on_earths_sky(game_sun(n), n * 86_400.0);
            let (real_ra, real_dec) = real_sun(n);
            assert!(
                close_angle(ra.to_degrees(), real_ra.to_degrees()) < 0.1 && (dec - real_dec).to_degrees().abs() < 0.05,
                "day {n}: the sun stands at {:.2}, {:.2}, really at {:.2}, {:.2}",
                ra.to_degrees(),
                dec.to_degrees(),
                real_ra.to_degrees(),
                real_dec.to_degrees()
            );
        }
    }

    /// A WORLD MADE ON 23 DECEMBER HAS A LOW NOON SUN OVER SILVERDALE: 19 degrees, and due south; on 21
    /// June it is 66 degrees up. South of the equator, over Sydney, it is the other way round and to the north.
    /// Seen red with `earth_equator` upright: 42 degrees on both dates.
    #[test]
    fn the_noon_sun_is_low_in_december_and_high_in_june() {
        for (place, lat, lon, date, high, way) in [
            ("Silverdale", 47.645, -122.695, (2026, 12, 23), 18.9, 180.0),
            ("Silverdale", 47.645, -122.695, (2026, 6, 21), 65.8, 180.0),
            ("Sydney", -33.87, 151.21, (2026, 12, 23), 79.6, 0.0),
            ("Sydney", -33.87, 151.21, (2026, 6, 21), 32.7, 0.0),
        ] {
            let n = days(date.0, date.1, date.2, 20, 0);
            let (alt, az) = alt_az(game_sun(n), n, lat, lon, 12.0 - lon / 15.0);
            assert!((alt - high).abs() < 0.2 && close_angle(az, way) < 0.5, "{place} on {date:?}: {alt:.1} up at {az:.1}, not {high} at {way}");
        }
    }

    /// THE WRONG SKY (BUG-139). Polaris is 0.74 degrees from the north
    /// celestial pole, so from Silverdale it stands due north at the height
    /// of the latitude, 47.6 degrees, at every hour of every night.
    ///
    /// Red check, run 2026-10-04 with `equatorial_to_world` returning the
    /// identity (the raw catalogue axes the star pass drew in): it failed at
    /// the first hour, "Polaris at hour 0: altitude 29.3, azimuth 127.1"
    /// (the pole sat on the sky's equator and swung round with the day).
    #[test]
    fn polaris_stands_due_north_at_the_latitude_all_night() {
        let polaris = equatorial(37.954_6, 89.264_1);
        let (lat, lon) = SILVERDALE;
        for n in [days(2026, 10, 4, 0, 0), days(2027, 1, 15, 0, 0), days(2027, 6, 21, 0, 0)] {
            for hour in [0.0, 3.0, 6.0, 9.0, 12.0, 15.0, 18.0, 21.0] {
                let (alt, az) = game_alt_az(polaris, n, lat, lon, hour);
                assert!(
                    (alt - lat).abs() < 0.9 && close_angle(az, 0.0) < 1.3,
                    "Polaris at hour {hour}: altitude {alt:.1}, azimuth {az:.1}"
                );
            }
        }
    }

    /// The sky the landing clip films, against the real one: Silverdale,
    /// 2026-10-04, 12:52 UTC (05:52 local, about an hour before dawn). Each
    /// star's altitude and azimuth through the game's placement match the
    /// IAU sidereal-time sky within 0.1 degree, and the southern stars that
    /// the raw axes put over the horizon are below it.
    ///
    /// Red check, run 2026-10-04 with the identity turn: "Sirius: game
    /// (alt 53.6, az 30.5), real (alt 23.7, az 161.4)".
    #[test]
    fn the_dawn_sky_over_silverdale_is_the_real_one() {
        let n = days(2026, 10, 4, 12, 52);
        let (lat, lon) = SILVERDALE;
        let hour = game_hour_for(n);
        for (name, ra, dec) in [
            ("Sirius", 101.287, -16.716),
            ("Procyon", 114.825, 5.225),
            ("Betelgeuse", 88.793, 7.407),
            ("Rigel", 78.634, -8.202),
            ("Capella", 79.172, 45.998),
            ("Regulus", 152.093, 11.967),
            ("Deneb", 310.358, 45.280),
        ] {
            let game = game_alt_az(equatorial(ra, dec), n, lat, lon, hour);
            let real = real_alt_az(ra, dec, n, lat, lon);
            assert!(
                (game.0 - real.0).abs() < 0.1 && close_angle(game.1, real.1) < 0.1,
                "{name}: game (alt {:.1}, az {:.1}), real (alt {:.1}, az {:.1})",
                game.0,
                game.1,
                real.0,
                real.1
            );
        }
        // Never up from 47.6 N (nothing south of -42.4 rises there): Acrux,
        // in the Southern Cross, and Canopus are below the horizon.
        for (name, ra, dec) in [("Acrux", 186.650, -63.099), ("Canopus", 95.988, -52.696)] {
            let (alt, _) = game_alt_az(equatorial(ra, dec), n, lat, lon, hour);
            assert!(alt < 0.0, "{name} is over the horizon at Silverdale: {alt:.1}");
        }
    }

    /// The turn is a rotation (never a mirror), the catalogue's pole is Earth's
    /// own axis at J2000, and the sun lands on its real place among the stars.
    #[test]
    fn the_turn_is_proper_and_carries_the_sun() {
        let q = equatorial_to_world();
        let (x, y, z) = (q * DVec3::X, q * DVec3::Y, q * DVec3::Z);
        assert!((x.cross(y) - z).length() < 1e-12, "the sky is mirrored");
        assert!((z - humanity_core::cosmos::earth_equator(0.0) * DVec3::Y).length() < 1e-4, "the pole is not Earth's axis: {z:?}");
        // Near J2000, where the catalogue's equinox is the date's.
        let n = days(2000, 10, 4, 12, 0);
        let (ra, dec) = real_sun(n);
        let on_sky = q * equatorial(ra.to_degrees(), dec.to_degrees());
        assert!((on_sky - game_sun(n)).length() < 2e-3, "the sun is not at its place among the stars");
    }

    /// THE STARS FADE AS THEY DO FOR AN EYE (naked-eye limits; the ramps are in [`NAKED_EYE`]): all of
    /// them in full night, no Milky Way once the sun is 12 degrees down, only the brightest stars by 7
    /// down, nothing at sunrise. The Milky Way goes first, the brightest last, and nothing comes back
    /// as the sun climbs.
    ///
    /// Red check, run 2026-10-04 with every fade held at 1: "no Milky Way 12 degrees down" failed
    /// (left 1.0, right 0.0).
    #[test]
    fn the_stars_fade_in_order_through_the_dawn() {
        let ground = 300.0;
        let night = SkyFades { air: 1.0, ..SkyFades::FULL };
        assert_eq!(twilight_fades(-25.0, ground), night, "night");
        assert_eq!(twilight_fades(-12.0, ground).glow, 0.0, "no Milky Way 12 degrees down");
        assert_eq!(twilight_fades(-7.0, ground).figures, 0.0, "the lines gone by 7 down");
        assert!(twilight_fades(-7.0, ground).halos > 0.5, "the brightest stars outlast it");
        assert_eq!(twilight_fades(0.0, ground).halos, 0.0, "nothing at sunrise");
        // A high full Moon hides the Milky Way and thins the field; a low crescent hardly touches them.
        let full = twilight_fades(moonlit_as_twilight_deg(0.25), ground);
        assert!(full.glow == 0.0 && (0.05..0.6).contains(&full.figures) && full.halos > 0.95, "under a full Moon: {full:?}");
        let crescent = twilight_fades(moonlit_as_twilight_deg(0.0005), ground);
        assert!(crescent.glow > 0.5 && crescent.figures > 0.8, "under a crescent: {crescent:?}");
        assert_eq!(twilight_fades(moonlit_as_twilight_deg(0.0), ground), night, "no Moon");
        let mut last = SkyFades::FULL;
        for tenth in -250..60 {
            let f = twilight_fades(tenth as f64 / 10.0, ground);
            assert!(f.glow <= last.glow && f.figures <= last.figures && f.halos <= last.halos);
            last = f;
        }
    }

    /// Space has no sky to hide the stars, and the climb out of the air
    /// brings them back smoothly.
    ///
    /// Red check, run 2026-10-04 with every fade held at 1: "halfway out of
    /// the air: SkyFades { glow: 1.0, figures: 1.0, halos: 1.0 }" (the ramp
    /// assertion; with no fade at all there is nothing to bring back).
    #[test]
    fn above_the_air_nothing_fades() {
        assert_eq!(twilight_fades(30.0, 150_000.0), SkyFades::FULL);
        assert_eq!(twilight_fades(30.0, 120_000.0), SkyFades::FULL);
        let mid = twilight_fades(30.0, 90_000.0);
        assert!(mid.figures > 0.4 && mid.figures < 0.6 && mid.air > 0.4 && mid.air < 0.6, "halfway out of the air: {mid:?}");
    }
}
