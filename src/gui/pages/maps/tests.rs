//! The Maps page's unit tests (Phase 4d-quad, v0.248.0, and later): Track
//! and Focus, the sub-solar point, the geographic readout, and the shipped
//! star map. Moved out of `gui/pages/cosmos.rs` in Maps increment 0
//! (2026-10-20); the bodies are unchanged.

use humanity_core::cosmos::{body_world_position_3d_au, find_body};

use super::galaxy_view::parse_stars_map;
use super::sky_events::{format_geo, subpoint_lat_lon_deg};
use super::system_view::{focus_should_clear_tracking, toggle_tracked_body};


/// Clicking Track on a body that isn't currently tracked starts
/// tracking it.
#[test]
fn toggle_tracked_body_starts_tracking() {
    assert_eq!(toggle_tracked_body(None, "earth"), Some("earth".to_string()));
    assert_eq!(toggle_tracked_body(Some("mars"), "earth"), Some("earth".to_string()));
}

/// Clicking Track again on the body already being tracked stops
/// tracking (the "Stop Tracking" toggle-off case).
#[test]
fn toggle_tracked_body_stops_tracking_the_same_body() {
    assert_eq!(toggle_tracked_body(Some("earth"), "earth"), None);
}

/// A Focus request for a body OTHER than the tracked one cancels
/// tracking -- manually focusing elsewhere means the user wants to
/// look away from whatever they were following.
#[test]
fn focus_on_different_body_clears_tracking() {
    assert!(focus_should_clear_tracking(Some("earth"), "mars"));
    assert!(focus_should_clear_tracking(None, "mars"));
}

/// A Focus request for the SAME body currently being tracked does NOT
/// cancel tracking -- this is exactly the initial snap-to that
/// starting Track itself issues, and re-focusing on what's already
/// being followed shouldn't interrupt the follow.
#[test]
fn focus_on_tracked_body_itself_preserves_tracking() {
    assert!(!focus_should_clear_tracking(Some("earth"), "earth"));
}

/// The sub-SOLAR point's geographic latitude must oscillate between
/// roughly +23.44° (June solstice, Tropic of Cancer) and −23.44°
/// (December solstice, Tropic of Capricorn) over one year. This
/// pins down BOTH the obliquity magnitude AND the sign of the
/// celestial-pole derivation in `subpoint_lat_lon_deg` — if the
/// ecliptic→equatorial rotation were inverted the extremes would
/// flip sign or vanish. Tolerance is generous (±2°) because the
/// orbital model uses mean (not true-of-date) elements.
#[test]
fn subsolar_latitude_tracks_obliquity() {
    let earth = find_body("earth").expect("earth in embedded sol dataset");
    let sun = find_body("sun").expect("sun in embedded sol dataset");
    let mut min_lat = f64::INFINITY;
    let mut max_lat = f64::NEG_INFINITY;
    // Daily samples across ~13 months from J2000 so a full cycle is
    // guaranteed regardless of where the mean anomaly starts.
    for day in 0..400 {
        let t = day as f64 * 86_400.0;
        let earth_pos = body_world_position_3d_au(earth, t);
        let sun_pos = body_world_position_3d_au(sun, t); // ≈ origin
        let (lat, lon) = subpoint_lat_lon_deg(sun_pos, earth_pos, t);
        assert!(
            lon > -180.0001 && lon <= 180.0001,
            "longitude {lon} out of (-180,180]"
        );
        assert!(
            lat.is_finite() && lat.abs() <= 90.0,
            "latitude {lat} not a valid geographic latitude"
        );
        min_lat = min_lat.min(lat);
        max_lat = max_lat.max(lat);
    }
    assert!(
        (max_lat - 23.44).abs() < 2.0,
        "sub-solar max latitude {max_lat:.2}° should peak near +23.44° \
         (Tropic of Cancer), obliquity sign/magnitude wrong?"
    );
    assert!(
        (min_lat + 23.44).abs() < 2.0,
        "sub-solar min latitude {min_lat:.2}° should bottom near −23.44° \
         (Tropic of Capricorn), obliquity sign/magnitude wrong?"
    );
}

/// At the vernal equinox the Sun crosses the celestial equator, so
/// the sub-solar latitude passes through 0°. Verify the curve
/// actually crosses zero (it must, given the ±23° extremes, but this
/// guards against a degenerate constant-latitude bug).
#[test]
fn subsolar_latitude_crosses_equator() {
    let earth = find_body("earth").unwrap();
    let sun = find_body("sun").unwrap();
    let mut saw_pos = false;
    let mut saw_neg = false;
    for day in 0..400 {
        let t = day as f64 * 86_400.0;
        let (lat, _) = subpoint_lat_lon_deg(
            body_world_position_3d_au(sun, t),
            body_world_position_3d_au(earth, t),
            t,
        );
        if lat > 1.0 {
            saw_pos = true;
        }
        if lat < -1.0 {
            saw_neg = true;
        }
    }
    assert!(
        saw_pos && saw_neg,
        "sub-solar latitude never spanned both hemispheres"
    );
}

#[test]
fn format_geo_quadrants() {
    assert_eq!(format_geo(12.34, 56.78), "12.3°N 56.8°E");
    assert_eq!(format_geo(-12.34, -56.78), "12.3°S 56.8°W");
    assert_eq!(format_geo(0.0, 0.0), "0.0°N 0.0°E");
}

// `shipped_seattle_region_is_real` moved to
// `humanity_terrain::osm_region` (v0.1148) along with the parser it
// exercises. It is the same assertions on the same shipped file.

/// Independent check of the SHIPPED stars-map.bin against known
/// astronomy: the parser and the generator (scripts/build-stars-map-bin.
/// js) are locked together through the real file, and the file itself is
/// proven to carry real positions (Sirius at 8.6 ly, brightest-first
/// ordering), not just plausible bytes.
#[test]
fn shipped_stars_map_bin_is_real() {
    let bytes = std::fs::read(concat!(env!("HUMANITY_REPO_ROOT"), "/data/stars-map.bin"))
        .expect("data/stars-map.bin ships with the repo");
    let stars = parse_stars_map(&bytes).expect("parses");
    assert!(stars.len() > 100_000, "full HYG catalog, got {}", stars.len());
    // Brightest-first ordering is what makes the zoom cutoff a `break`.
    assert!(
        stars.windows(2).all(|w| w[0].mag <= w[1].mag),
        "records must be sorted by magnitude ascending"
    );
    // Sirius: brightest star in the night sky, 8.6 ly out.
    let sirius = stars
        .iter()
        .find(|s| s.name.as_deref() == Some("Sirius"))
        .expect("Sirius is named in the catalog");
    let dist = (sirius.x as f64 * sirius.x as f64
        + sirius.y as f64 * sirius.y as f64
        + sirius.z as f64 * sirius.z as f64)
        .sqrt();
    assert!((dist - 8.6).abs() < 0.3, "Sirius at {dist:.2} ly, expected ~8.6");
    assert!(sirius.mag < -1.0, "Sirius mag {}, expected ~-1.44", sirius.mag);
    // Vega: nearly on the Sun's magnitude-0 doorstep at 25 ly.
    let vega = stars
        .iter()
        .find(|s| s.name.as_deref() == Some("Vega"))
        .expect("Vega is named in the catalog");
    let vdist = (vega.x as f64 * vega.x as f64
        + vega.y as f64 * vega.y as f64
        + vega.z as f64 * vega.z as f64)
        .sqrt();
    assert!((vdist - 25.0).abs() < 1.0, "Vega at {vdist:.2} ly, expected ~25");
}

/// Every text a frame of the page drew, whole.
pub(crate) fn drawn_texts(out: &egui::FullOutput) -> Vec<String> {
    fn visit(shape: &egui::Shape, all: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(t) => all.push(t.galley.text().to_string()),
            egui::Shape::Vec(v) => v.iter().for_each(|s| visit(s, all)),
            _ => {}
        }
    }
    let mut all = Vec::new();
    for cs in &out.shapes {
        visit(&cs.shape, &mut all);
    }
    all
}

/// Track on a body's card survives the frame it is pressed: the card asks for
/// the flight (a focus request, consumed next frame), and the end-of-frame
/// tracker must not see "the camera is not on that body" and clear it. Found by
/// the critic review of Maps increment 1 (2026-10-21).
///
/// Seen red 2026-10-21 with the pending focus not considered: "Track reverted
/// the frame it was pressed".
#[test]
fn track_survives_the_frame_it_is_pressed() {
    let mut state = crate::gui::GuiState::default();
    state.tools.maps.tracked_body = Some("moon".into());
    state.tools.maps.focus_request = Some("moon".into());
    super::controls::advance(&mut state);
    assert_eq!(state.tools.maps.tracked_body.as_deref(), Some("moon"), "Track reverted the frame it was pressed");
    state.tools.maps.focus_request = None;
    super::controls::advance(&mut state);
    assert_eq!(state.tools.maps.tracked_body, None, "with no flight under way and the camera elsewhere, tracking ends");
}

/// The page with no feed opens on the overview LOOKING DOWN FROM ECLIPTIC
/// NORTH, and from there the planets go round the Sun counter-clockwise, as
/// they really do seen from the north (BUG-140 made the model's orbits turn
/// that way). Before Maps increment 1 the default camera sat about 56 AU BELOW
/// the ecliptic looking up (pitch -1.2 with `y = distance * sin(pitch)`), where
/// the same orbits look clockwise; found by BUG-140's fixer, 2026-10-21.
///
/// Seen red 2026-10-21 with the overview pitched up instead of down
/// (OVERVIEW_PITCH_RAD +70 degrees): "mercury goes round the Sun clockwise on
/// the overview (a x b = 15.3)"; with the eye check first, "the overview's eye
/// is 56.4 AU BELOW the ecliptic".
#[test]
fn the_overview_looks_down_from_ecliptic_north_and_orbits_turn_counter_clockwise() {
    use super::camera::{MapCamera, MapProjector, MapScene};
    let t0 = 843_782_400.0;
    let scene = MapScene::new(None, t0, false);
    let cam = MapCamera::default();
    let pose = cam.pose(&scene);
    let sun0 = scene.body_m("sun").expect("the Sun");
    let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1400.0, 900.0));
    let proj = MapProjector::new(pose, rect);
    let (sun_px, _) = proj.project(sun0).expect("the Sun is in view");
    for id in ["mercury", "venus", "earth", "mars", "jupiter"] {
        // Each body's place round the Sun at t0 and 10 days on, drawn from the
        // t0 camera (heliocentric, so Earth's own motion does not move the frame).
        let at = |t: f64| {
            let s = MapScene::new(None, t, false);
            let helio = s.body_m(id).unwrap() - s.body_m("sun").unwrap();
            let (p, _) = proj.project(sun0 + helio).expect("in view");
            p - sun_px
        };
        let (a, b) = (at(t0), at(t0 + 10.0 * 86_400.0));
        // Screen y points down, so counter-clockwise on screen is a NEGATIVE
        // a x b in screen coordinates.
        let cross = a.x * b.y - a.y * b.x;
        assert!(cross < 0.0, "{id} goes round the Sun clockwise on the overview (a x b = {cross:.1})");
    }
    let above = (pose.eye - sun0).y / humanity_core::cosmos::M_PER_AU;
    assert!(above > 0.0, "the overview's eye is {:.1} AU BELOW the ecliptic", -above);
}

/// Maps increment 2's overview, drawn as a person sees it (no feed, the
/// rig's overview camera 11 AU above the Sun): the belts' dust from the real
/// orbits, every planet's orbit trail, the bodies, and the names placed with
/// none dropped among the planets; the symbols' own count and time are in
/// the stats the rig reads.
///
/// Seen red 2026-10-21 with the belts left out of the view's draw: "the
/// overview drew 0 belt points".
#[test]
fn the_overview_draws_the_belts_the_trails_the_bodies_and_the_names() {
    super::set_clock_for_snapshot(Some(843_782_400.0));
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    let mut state = crate::gui::GuiState::default();
    state.tools.maps.camera = super::MapCamera::overview(11.0 * humanity_core::cosmos::M_PER_AU);
    let input = || egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 900.0))),
        ..Default::default()
    };
    // Two frames: the side panels settle their widths on the first.
    let _ = ctx.run_pass(input(), |ctx| super::draw(ctx, &theme, &mut state));
    let out = ctx.run_pass(input(), |ctx| super::draw(ctx, &theme, &mut state));
    super::set_clock_for_snapshot(None);
    let s = state.tools.maps.symbology.clone();
    assert!(s.belt_points > 12_000, "the overview drew {} belt points", s.belt_points);
    assert!(s.orbits >= 8, "only {} orbits drawn", s.orbits);
    assert!(s.bodies >= 12, "only {} bodies drawn", s.bodies);
    assert!(s.labels_placed >= 6, "only {} names placed", s.labels_placed);
    assert_eq!(s.band, "SolarSystem");
    let texts = drawn_texts(&out);
    for planet in ["Sun", "Mercury", "Venus", "Earth", "Mars", "Jupiter"] {
        assert!(texts.iter().any(|t| t == planet), "the overview does not name {planet}: {texts:?}");
    }
    assert!(texts.iter().any(|t| t.contains("Minor Planet Center")), "the belts are drawn without their credit");
}

/// The reference rings (LEO, GEO...) lie in the body's equatorial plane,
/// which leans with the body (Earth's since 2026-12-24), at their radius. Until Maps
/// increment 1 they were drawn in the XY plane, standing on edge to the orbits
/// they name; found again by BUG-140's fixer, 2026-10-21.
///
/// Seen red 2026-10-21 with the ring built in the XY plane as before:
/// "a reference ring leaves the equatorial plane by 42164.0 km".
#[test]
fn reference_rings_lie_in_the_equatorial_plane() {
    let centre = glam::DVec3::new(1.0e7, -3.0e6, 2.0e7);
    let r = 42_164_000.0;
    let turn = crate::engine::planet_build::body_world_rot("earth", 0.0, 843_782_400.0);
    let pole = turn * glam::DVec3::Y;
    assert!((pole.y.acos().to_degrees() - 23.44).abs() < 0.01, "Earth leans");
    let ring = super::overlays::reference_ring_points(centre, r, 96, turn);
    assert_eq!(ring.len(), 96);
    let off = ring.iter().map(|p| (*p - centre).dot(pole).abs()).fold(0.0, f64::max);
    assert!(off < 1e-6, "a reference ring leaves the equatorial plane by {:.1} km", off / 1000.0);
    for p in &ring {
        assert!(((*p - centre).length() / r - 1.0).abs() < 1e-12, "a ring point is off its radius");
    }
}

/// L4 leads the smaller body round its orbit by 60 degrees and L5 trails it,
/// on every date, and all five points are real numbers. The overlay used
/// "ecliptic up = +Z", which lies IN the ecliptic of the engine's frame (Y up):
/// its orbit normal came out as -sign(cos a) Y, so L4 and L5 swapped every half
/// orbit, and NaN when the body crossed the Z axis. Found by BUG-140's fixer,
/// 2026-10-21; the normal is now the child's own motion round its parent.
///
/// Seen red 2026-10-21 on the old normal: "sun-earth on day 0: L4 trails the
/// child (along its motion -0.874)".
#[test]
fn lagrange_l4_leads_and_l5_trails_on_every_date() {
    use humanity_core::cosmos::{body_world_position_3d_au, find_body};
    for (parent, child) in [("sun", "earth"), ("earth", "moon"), ("sun", "jupiter")] {
        let (p, c) = (find_body(parent).unwrap(), find_body(child).unwrap());
        for day in (0..360).step_by(15) {
            let t = 843_782_400.0 + day as f64 * 86_400.0;
            let pts = super::overlays::compute_lagrange_points(p, c, t).expect("five points");
            assert!(pts.iter().all(|q| q.is_finite()), "{parent}-{child} on day {day}: a point is not a number");
            let pp = body_world_position_3d_au(p, t);
            let sep = body_world_position_3d_au(c, t) - pp;
            let sep2 = body_world_position_3d_au(c, t + 3600.0) - body_world_position_3d_au(p, t + 3600.0);
            let motion = (sep2 - sep).normalize();
            let lead = |q: glam::DVec3| (q - pp).normalize().dot(motion);
            assert!(lead(pts[3]) > 0.5, "{parent}-{child} on day {day}: L4 trails the child (along its motion {:.3})", lead(pts[3]));
            assert!(lead(pts[4]) < -0.5, "{parent}-{child} on day {day}: L5 leads the child (along its motion {:.3})", lead(pts[4]));
        }
    }
}

/// The first point a frame drew that is not a real number (NaN or infinite), named, if any: a
/// mesh vertex, a circle, a line, a path, a rectangle or a text's place.
fn first_non_finite(out: &egui::FullOutput) -> Option<String> {
    fn bad(p: egui::Pos2) -> bool {
        !p.x.is_finite() || !p.y.is_finite()
    }
    fn visit(shape: &egui::Shape) -> Option<String> {
        use egui::Shape;
        match shape {
            Shape::Vec(v) => v.iter().find_map(visit),
            Shape::Circle(c) if bad(c.center) || !c.radius.is_finite() => Some(format!("a circle at {:?}, radius {}", c.center, c.radius)),
            Shape::Ellipse(e) if bad(e.center) || !e.radius.x.is_finite() || !e.radius.y.is_finite() => Some(format!("an ellipse at {:?}", e.center)),
            Shape::LineSegment { points, .. } if points.iter().any(|p| bad(*p)) => Some(format!("a line {points:?}")),
            Shape::Path(p) => p.points.iter().find(|q| bad(**q)).map(|q| format!("a path point {q:?}")),
            Shape::Rect(r) if bad(r.rect.min) || bad(r.rect.max) => Some(format!("a rectangle {:?}", r.rect)),
            Shape::Text(x) if bad(x.pos) => Some(format!("the text {:?} at {:?}", x.galley.text(), x.pos)),
            Shape::Mesh(m) => m.vertices.iter().find(|v| bad(v.pos)).map(|v| format!("a mesh vertex {:?}", v.pos)),
            Shape::QuadraticBezier(b) if b.points.iter().any(|p| bad(*p)) => Some(format!("a curve {:?}", b.points)),
            Shape::CubicBezier(b) if b.points.iter().any(|p| bad(*p)) => Some(format!("a curve {:?}", b.points)),
            _ => None,
        }
    }
    out.shapes.iter().find_map(|cs| visit(&cs.shape))
}

/// The page draws the whole zoom range cleanly: from the farthest view (1e14 m) in to the nearest
/// (10 m), a frame at every four wheel ticks (200 points of scroll, the page's own ZOOM_PER_PT),
/// on a full window and a short, wide one, with no panic and every point it draws a real number.
/// The website's map threw at "6 AU/px" on some window heights (BUG-589, GitHub #52: a canvas
/// gradient stop at 1.0000000000000002); the app draws the Sun's glare as a mesh with no stop to
/// refuse, and this is the check that its whole range draws as well.
///
/// Seen red 2026-12-20 with the glare's outer radius divided by zero in `bodies::add_sun_glare`:
/// "a frame drew a point that is not a number: ["1280x900 with the camera 1.000e14 m out: a mesh
/// vertex [inf NaN]", "900x240 with the camera 1.000e14 m out: a mesh vertex [inf NaN]"]".
#[test]
fn every_wheel_step_from_the_farthest_view_to_the_nearest_draws_real_numbers() {
    use super::camera::{MapScene, MAX_DISTANCE_M, MIN_DISTANCE_M};
    let t0 = 843_782_400.0;
    super::set_clock_for_snapshot(Some(t0));
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    let step = super::controls::ZOOM_PER_PT.powf(-200.0);
    let mut problems = Vec::new();
    let mut frames = 0;
    for (w, h) in [(1280.0_f32, 900.0_f32), (900.0, 240.0)] {
        let mut state = crate::gui::GuiState::default();
        let input = || egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(w, h))),
            ..Default::default()
        };
        // The side panels settle their widths on the first frame.
        let _ = ctx.run_pass(input(), |ctx| super::draw(ctx, &theme, &mut state));
        let scene = MapScene::new(None, t0, false);
        while state.tools.maps.camera.distance() < MAX_DISTANCE_M * (1.0 - 1e-9) {
            state.tools.maps.camera.zoom_by(2.0, &scene);
        }
        for _ in 0..1000 {
            let out = ctx.run_pass(input(), |ctx| super::draw(ctx, &theme, &mut state));
            frames += 1;
            let d = state.tools.maps.camera.distance();
            if let Some(what) = first_non_finite(&out) {
                problems.push(format!("{w}x{h} with the camera {d:.3e} m out: {what}"));
                break;
            }
            if d <= MIN_DISTANCE_M * (1.0 + 1e-9) {
                break;
            }
            state.tools.maps.camera.zoom_by(step, &scene);
        }
        assert!(state.tools.maps.camera.distance() <= MIN_DISTANCE_M * (1.0 + 1e-9) || !problems.is_empty(), "{w}x{h}: the steps never reached the nearest view");
    }
    super::set_clock_for_snapshot(None);
    assert!(problems.is_empty(), "a frame drew a point that is not a number: {problems:?}");
    assert!(frames > 100, "only {frames} frames drawn");
}
