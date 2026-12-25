//! THE ROOF'S FRAME FROM AFAR (ship generator rung 3h, 2026-12-22): which part of a pane its bars hide from
//! where you stand, and how much light a round bar shows you.
//!
//! WHY. The roof's bars are real near you and lines painted on the glass past that
//! (`ship_gen::shell`'s MEMBERS). The lines hid a fixed fifth of the glass from any angle. A real bar
//! stands off the glass and is as thick from every side, so the more slantwise you look along a row of
//! them the more of the glass they hide: a quarter at 45 degrees, half at 65, all of it past 80. So the
//! roof lost half its frame where the painted lines took over, along the edges of the patches, and
//! read as a roof that stops.
//!
//! WHAT. A bar and the seat under it hide one stretch of the glass, worked out here from the line of
//! sight; the painted line covers exactly that stretch (90-fragment-main.wgsl, `ship_bar_line`), so the
//! two lie on top of each other wherever both are drawn, and the real ones can fade out pixel by pixel
//! with nothing to see. A deep arch hides its own stretch the same way.
//!
//! Lengths are across the bars, along the glass; heights are off the glass toward the bars.

/// Round bars standing on a glass face, each over the seat that holds the panes' edges.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoundBars {
    /// Metres across.
    pub across_m: f64,
    /// Their middle's height over the glass, metres.
    pub off_m: f64,
}

impl RoundBars {
    /// The stretch of glass one bar and its seat (`seat_m` wide) hide along a line of sight that runs
    /// `slope` metres across the bars for each metre it climbs off the glass: from and to, metres from
    /// the seat's middle. (Bar and seat always overlap for the ship's sizes, or the glass between
    /// them is under a pixel, so it is one stretch.) LOCKSTEP with `ship_bar_line`.
    pub fn hides(&self, seat_m: f64, slope: f64) -> (f64, f64) {
        let half = self.across_m / 2.0 * (1.0 + slope * slope).sqrt();
        let mid = -self.off_m * slope;
        ((mid - half).min(-seat_m / 2.0), (mid + half).max(seat_m / 2.0))
    }

    /// Both lengths in whole millimetres as one number for the glass's material (its metalness, which
    /// glass has no use for): an f32 holds it exactly.
    pub fn packed(&self) -> f32 {
        let mm = |m: f64| (m * 1000.0).round().clamp(0.0, 999.0) as u32;
        (mm(self.across_m) * 1000 + mm(self.off_m)) as f32
    }
}

/// Box bars standing off a glass face: the deep arches.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoxBars {
    pub width_m: f64,
    pub depth_m: f64,
    /// Between the glass and their near face, metres.
    pub gap_m: f64,
}

impl BoxBars {
    /// The stretch of glass one hides, as `RoundBars::hides`. LOCKSTEP with `ship_arch_line`.
    pub fn hides(&self, slope: f64) -> (f64, f64) {
        let (near, far) = (-self.gap_m * slope, -(self.gap_m + self.depth_m) * slope);
        (near.min(far) - self.width_m / 2.0, near.max(far) + self.width_m / 2.0)
    }

    /// How much of what you see of one is its side, 0 to 1; the rest is its top or its underside. The ring's light
    /// comes from straight over it and never touches a side. LOCKSTEP with `ship_arch_side`.
    pub fn side(&self, slope: f64) -> f64 {
        let deep = self.depth_m * slope.abs();
        deep / (deep + self.width_m).max(1e-6)
    }
}

/// How much of a far light's full strength the half of a round bar turned to you shows, on average, when
/// the light comes square across the bar from `cos` round it (1: from behind you; -1: from behind the
/// bar): the mean of Lambert's cosine over the half you see. LOCKSTEP with `ship_bar_lit`.
pub fn round_bar_lit(cos: f64) -> f64 {
    let c = cos.clamp(-1.0, 1.0);
    let a = humanity_core::det_math::acos(c);
    ((1.0 - c * c).sqrt() + (std::f64::consts::PI - a) * c) / 4.0
}

#[cfg(test)]
mod tests {
    use super::*;

    const BARS: RoundBars = RoundBars { across_m: 0.38, off_m: 0.25 };
    const ARCH: BoxBars = BoxBars { width_m: 1.0, depth_m: 3.0, gap_m: 0.06 };
    const PITCH: f64 = 2.0;
    const SEAT: f64 = 0.4;

    /// The share of the glass a view hides, by casting 4,000 lines of sight through one pitch of it.
    fn cast(pitch: f64, hidden: impl Fn(f64) -> bool) -> f64 {
        let n = 4000;
        (0..n).filter(|i| hidden((*i as f64 + 0.5) / n as f64 * pitch)).count() as f64 / n as f64
    }

    /// Does the line from `u` on the glass, running `slope` across a metre up, meet a round bar or a seat?
    fn meets_round(u: f64, slope: f64) -> bool {
        (-12..=12).any(|k| {
            let at = k as f64 * PITCH;
            let seat = (u - at).abs() < SEAT / 2.0;
            // How far the bar's middle is from the line.
            let away = ((u + BARS.off_m * slope - at) / (1.0 + slope * slope).sqrt()).abs();
            seat || away < BARS.across_m / 2.0
        })
    }

    fn meets_box(u: f64, slope: f64, pitch: f64) -> bool {
        (-6..=6).any(|k| {
            let at = k as f64 * pitch;
            (0..=300).any(|h| (u + (ARCH.gap_m + ARCH.depth_m * h as f64 / 300.0) * slope - at).abs() < ARCH.width_m / 2.0)
        })
    }

    /// THE HANDOVER SHOWS NOTHING: at every angle up to 80 degrees off straight on, either way, the
    /// painted line hides what the bars and seats themselves do, within two hundredths of the glass. The
    /// fixed 400 mm line it replaces is out by a third of the glass at 65 degrees.
    #[test]
    fn roof_lines_hide_what_the_bars_do() {
        let (mut worst, mut worst_fixed) = (0.0f64, 0.0f64);
        for deg in (-80i32..=80).step_by(5) {
            let slope = (deg as f64).to_radians().tan();
            let real = cast(PITCH, |u| meets_round(u, slope));
            let (from, to) = BARS.hides(SEAT, slope);
            worst = worst.max((((to - from) / PITCH).min(1.0) - real).abs());
            if deg.abs() <= 65 {
                worst_fixed = worst_fixed.max((SEAT / PITCH - real).abs());
            }
            // And over the same glass: each end of the line is where the bars begin and end to hide it.
            if to - from < PITCH {
                assert!(meets_round(from + 0.004, slope) && meets_round(to - 0.004, slope), "at {deg} the line is where they are");
                assert!(!meets_round((to + from + PITCH) / 2.0, slope), "at {deg} the glass between is clear");
            }
        }
        assert!(worst < 0.02, "a painted line is out by {worst} of the glass");
        assert!(worst_fixed > 0.3, "the fixed line was out by {worst_fixed}");
    }

    /// The deep arches the same, 28 m apart.
    #[test]
    fn roof_lines_hide_what_the_deep_arches_do() {
        for deg in (-80..=80).step_by(10) {
            let slope = (deg as f64).to_radians().tan();
            let real = cast(28.0, |u| meets_box(u, slope, 28.0));
            let (from, to) = ARCH.hides(slope);
            assert!((((to - from) / 28.0).min(1.0) - real).abs() < 0.01, "at {deg}: {} against {real}", (to - from) / 28.0);
        }
    }

    /// How much of an arch you see is its side: none from straight over it, three quarters at 45 degrees, nearly all from
    /// far along the roof, where the arches are dark (BUG-NEW-18), by casting lines at the box.
    #[test]
    fn roof_lines_far_arches_show_you_their_sides() {
        for deg in (-85..=85).step_by(5) {
            let slope = (deg as f64).to_radians().tan();
            let (from, to) = ARCH.hides(slope);
            // A line meets the top if it is over the arch as it leaves the arch's upper face.
            let n = 20_000;
            let top = ARCH.gap_m + ARCH.depth_m;
            let on_top = (0..n).filter(|i| (from + (to - from) * (*i as f64 + 0.5) / n as f64 + top * slope).abs() < ARCH.width_m / 2.0).count();
            let side = 1.0 - on_top as f64 / n as f64;
            assert!((ARCH.side(slope) - side).abs() < 1e-3, "at {deg}: {} against {side}", ARCH.side(slope));
        }
        assert!((ARCH.side(1.0) - 0.75).abs() < 1e-9 && ARCH.side(0.0) == 0.0);
    }

    /// What `ship_pane_across` works out: the way `v` grows along a pane facing `n`, from a pixel's step right and down.
    /// None on a strip that stands square to the pane.
    fn across(n: glam::DVec3, dx: glam::DVec3, dy: glam::DVec3, dv: (f64, f64)) -> Option<glam::DVec3> {
        let square = dx.cross(dy);
        let turned = n.dot(square);
        let grows = (dy.cross(n) * dv.0 + n.cross(dx) * dv.1) * turned.signum();
        (turned.abs() > 0.5 * square.length() && grows.length_squared() > 0.0).then(|| grows.normalize())
    }

    /// THE PAINTED LINES LIE WHERE THE BARS DO (BUG-NEW-18): seen by a camera over the pane and by one under it, on either of the
    /// pane's two faces, the way across the bars is the way their coordinate grows. It came out backward on every face
    /// turned to the eye, so each painted arch lay in front of its real one. A strip square to the pane has no such way.
    #[test]
    fn roof_lines_the_way_across_is_the_way_it_grows() {
        use glam::DVec3;
        let grows = DVec3::new(0.6, 0.0, -0.8);
        for (eye, pitch) in [(DVec3::new(3.0, 100.0, 7.0), -0.35f64), (DVec3::new(3.0, -25.0, 7.0), 0.6)] {
            // Where the ray of pixel (px, py) of a 2560 x 1440 view meets the pane y = 0; py runs down the screen.
            let at = |px: f64, py: f64| {
                let (f, r) = (DVec3::new(0.0, pitch.sin(), -pitch.cos()), DVec3::X);
                let ray = f + r * ((px - 1280.0) / 720.0) - r.cross(f) * ((py - 720.0) / 720.0);
                eye - ray * (eye.y / ray.y)
            };
            for (px, py) in [(300.0, 700.0), (1310.0, 800.0), (2400.0, 650.0)] {
                let p = at(px, py);
                let (dx, dy) = (at(px + 1.0, py) - p, at(px, py + 1.0) - p);
                for n in [DVec3::Y, DVec3::NEG_Y] {
                    let way = across(n, dx, dy, (grows.dot(dx), grows.dot(dy))).expect("a pane has a way across");
                    assert!(way.dot(grows) > 0.999, "{way} is not {grows}, seen from {eye} on the face {n}");
                }
            }
        }
        assert_eq!(across(DVec3::Y, DVec3::X * 0.01, DVec3::Y * 0.01, (0.0, 0.0)), None, "a strip square to the pane");
    }

    /// A round bar's light is the mean over the half you see: over three quarters of the light's strength from
    /// behind you, a sliver from behind it, the same as adding it up piece by piece.
    #[test]
    fn roof_lines_a_round_bar_shows_the_light_it_gets() {
        for deg in (0..=180).step_by(15) {
            let a = (deg as f64).to_radians();
            let n = 20_000;
            let sum: f64 = (0..n)
                .map(|i| {
                    // Even steps across the bar as you see it.
                    let t = ((i as f64 + 0.5) / n as f64 * 2.0 - 1.0f64).asin();
                    (t - a).cos().max(0.0)
                })
                .sum();
            let got = round_bar_lit(a.cos());
            assert!((got - sum / n as f64).abs() < 1e-3, "{deg} degrees: {got} against {}", sum / n as f64);
        }
    }

    /// THE SHADER WORKS OUT THE SAME (2026-12-22): its three twins are pinned to the lines these functions
    /// were checked beside. Change one side and this fails: change the other, then these.
    #[test]
    fn roof_lines_the_shader_says_the_same() {
        let main = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/90-fragment-main.wgsl"));
        let shared = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/80-fragment-shared.wgsl"));
        let holds = |src: &str, name: &str, lines: &[&str]| {
            let start = src.find(&format!("fn {name}(")).unwrap_or_else(|| panic!("no {name} in the shader"));
            let body = src[start..].split("\n}").next().unwrap_or("").replace('\r', "");
            for line in lines {
                assert!(body.lines().any(|l| l.trim() == *line), "{name} no longer has: {line}");
            }
        };
        holds(main, "ship_bar_line", &[
            "let half_m = mm * 0.0005 * sqrt(1.0 + slope * slope);",
            "let mid = -(packed - mm * 1000.0) * 0.001 * slope;",
            "return vec2<f32>(min(mid - half_m, -0.5 * seat_m), max(mid + half_m, 0.5 * seat_m));",
        ]);
        holds(main, "ship_arch_line", &[
            "let near = -arch.z * slope;",
            "let far = -(arch.z + arch.y) * slope;",
            "return vec2<f32>(min(near, far) - 0.5 * arch.x, max(near, far) + 0.5 * arch.x);",
        ]);
        holds(main, "ship_arch_side", &["let deep = arch.y * abs(slope);", "return deep / max(deep + arch.x, 1.0e-6);"]);
        holds(main, "ship_pane_across", &[
            "let turned = dot(n, square);",
            "let grows = (cross(wp_dy, n) * dv.x + cross(n, wp_dx) * dv.y) * sign(turned);",
            "if (abs(turned) > 0.5 * length(square) && dot(grows, grows) > 0.0) {",
        ]);
        holds(shared, "ship_bar_lit", &["let diffuse = square * (sqrt(1.0 - c * c) + (PI - acos(c)) * c) * 0.25;"]);
    }

    /// The material's one number holds both sizes whole.
    #[test]
    fn roof_lines_pack_whole() {
        assert_eq!(BARS.packed(), 380_250.0);
        assert_eq!(RoundBars { across_m: 0.999, off_m: 0.999 }.packed(), 999_999.0);
    }
}
