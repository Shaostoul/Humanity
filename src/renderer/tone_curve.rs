//! THE ONE TONE CURVE (2026-12-22; docs/design/hdr-scene-target.md increments 5 and 6).
//!
//! The scene target holds light. The present pass (assets/shaders/present.wgsl) puts the finished
//! frame through one curve on its way to the display, and nothing else does. The curve, its inverse
//! and the guard every scene shader writes through live in ONE file,
//! `assets/shaders/pbr/07-tone-curve.wgsl`: the megashader compiles it as a part, and every other
//! module that needs it is built from it plus its own text ([`with_curve`]), because WGSL has no
//! include. `tests/tone_curve_lint.rs` refuses a second copy.
//!
//! This is the CPU twin, for the tests and for the CPU's own twins of the sky and the clouds. Until
//! this increment eleven shaders carried their own copy, and every blend in the scene added colours
//! already squeezed for the screen.

/// The shared WGSL: `tone_curve`, `tone_curve_inverse`, `light_out` and `LIGHT_MAX`.
pub const WGSL: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/07-tone-curve.wgsl"));

/// The brightest light a scene shader may write (the shared WGSL's `LIGHT_MAX`).
pub const LIGHT_MAX: f32 = 60000.0;

/// `body` compiled behind the shared curve: the source of every module outside the megashader that
/// writes into the scene target or reads it.
pub fn with_curve(body: &str) -> String {
    [WGSL, body].concat()
}

/// What the display shows (0 to 1, linear) for a light `x`. Twin of the WGSL `tone_curve`.
pub fn tone_curve(x: f32) -> f32 {
    ((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14)).clamp(0.0, 1.0)
}

/// [`tone_curve`] of a colour, channel by channel.
pub fn tone_curve_rgb(c: [f32; 3]) -> [f32; 3] {
    c.map(tone_curve)
}

/// The light the curve shows as `y`. Twin of the WGSL `tone_curve_inverse`: display white, which has
/// no single answer, gives 7.1.
pub fn tone_curve_inverse(y: f32) -> f32 {
    let y = y.clamp(0.0, 0.9995);
    let (qa, qb, qc) = (2.43 * y - 2.51, 0.59 * y - 0.03, 0.14 * y);
    let disc = (qb * qb - 4.0 * qa * qc).max(0.0);
    ((-qb - disc.sqrt()) / (2.0 * qa)).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The inverse undoes the curve to a tenth of an 8-bit display step at every code, and the
    /// curve's fixed points are what 07-tone-curve.wgsl says they are.
    #[test]
    fn the_inverse_undoes_the_curve_at_every_code() {
        for code in 0..=254u32 {
            let y = code as f32 / 255.0;
            let back = tone_curve(tone_curve_inverse(y));
            assert!((back - y).abs() < 0.1 / 255.0, "code {code}: {y} came back as {back}");
        }
        assert_eq!(tone_curve(0.0), 0.0);
        assert_eq!(tone_curve_inverse(0.0), 0.0);
        assert!(tone_curve(7.24) > 0.9999, "display white starts at 7.24");
        assert!((tone_curve(0.8) - 0.75).abs() < 0.02, "white paper in the noon Sun shows {}", tone_curve(0.8));
        assert!((7.0..7.24).contains(&tone_curve_inverse(1.0)));
    }

    /// The curve never turns round, so a brighter light never shows darker.
    #[test]
    fn the_curve_only_rises() {
        let mut last = 0.0;
        for i in 0..4000 {
            let y = tone_curve(i as f32 * 0.002);
            assert!(y >= last, "the curve fell at {}", i as f32 * 0.002);
            last = y;
        }
    }

    /// The Rust numbers are the shader's.
    #[test]
    fn the_shader_carries_the_same_numbers() {
        for want in ["(x * (2.51 * x + vec3<f32>(0.03))) / (x * (2.43 * x + vec3<f32>(0.59)) + vec3<f32>(0.14))", "vec3<f32>(0.9995)", "const LIGHT_MAX: f32 = 60000.0;"] {
            assert!(WGSL.contains(want), "07-tone-curve.wgsl lost {want}");
        }
        assert_eq!(LIGHT_MAX, 60000.0);
    }

    /// Every module built behind the shared curve parses and validates, so a slip in one of them is
    /// a failed test and not a world that never opens.
    #[test]
    fn every_module_behind_the_curve_validates() {
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("assets/shaders");
        let shaders = ["present", "cloud_composite", "godrays", "plant_impostor", "stars", "star_halo", "galaxy_glow", "particle_sprites", "effect_surface", "effect_strip", "ghost", "taa", "cloud_resolve", "exposure_meter", "../../src/gui/model_view/model_view"];
        for f in shaders {
            let src = std::fs::read_to_string(dir.join(format!("{f}.wgsl"))).unwrap_or_else(|e| panic!("{f}: {e}"));
            // The two that need the Sun's glare are built behind its text too.
            let src = with_curve(&if src.contains("sun_glare_at(") { crate::renderer::sun_glare::with_glare(&src) } else { src });
            let module = wgpu::naga::front::wgsl::parse_str(&src).unwrap_or_else(|e| panic!("{f} parses: {}", e.emit_to_string(&src)));
            wgpu::naga::valid::Validator::new(wgpu::naga::valid::ValidationFlags::all(), wgpu::naga::valid::Capabilities::all())
                .validate(&module)
                .unwrap_or_else(|e| panic!("{f} validates: {e:?}"));
        }
    }
}
