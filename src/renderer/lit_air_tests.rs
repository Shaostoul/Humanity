//! renderer/lit_air.rs: the sums the shaders do, their data and that they compile.

use super::*;
use std::f32::consts::PI;

#[test]
fn the_levels_read_and_a_bad_one_is_refused() {
    let shipped = humanity_core::embedded_data::AIR_LEVELS_RON;
    let l = parse_levels(shipped).unwrap();
    assert_eq!(l.iter().filter(|l| !l.on()).count(), 1, "one Off");
    assert_eq!(l.iter().find(|l| !l.on()).unwrap().bytes(), 0, "Off holds nothing");
    assert!(parse_levels(&shipped.replace("\"full\"", "\"best\"")).unwrap_err().contains("full"));
    assert!(parse_levels(&shipped.replace("(160, 90, 64)", "(1600, 90, 64)")).unwrap_err().contains("cells"));
}

/// Full's three pictures: 1280 x 720 twice and 160 x 90 x 64, 8 bytes a cell.
#[test]
fn full_holds_what_settings_says() {
    let full = level(DEFAULT_LEVEL);
    assert_eq!(full.flat(), (1280, 720));
    assert_eq!(full.bytes(), 3 * 8 * 160 * 90 * 64);
}

/// Every bit of light turned aside goes somewhere: over all ways it adds up to one, however it leans.
#[test]
fn no_light_is_made_or_lost_in_turning() {
    for g in [0.0, 0.4, 0.8] {
        let n = 20_000;
        let sum: f32 = (0..n)
            .map(|i| {
                let c = -1.0 + 2.0 * (i as f32 + 0.5) / n as f32;
                phase(c, g) * 2.0 * PI * 2.0 / n as f32
            })
            .sum();
        assert!((sum - 1.0).abs() < 2.0e-3, "g {g}: {sum}");
    }
    assert!(phase(1.0, 0.8) > 50.0 * phase(-1.0, 0.8), "fog throws it on, not back");
}

/// Air as deep as you like shows its own light and no more, and cutting it finer changes nothing.
#[test]
fn deep_air_shows_its_own_light_and_no_more() {
    let (light, takes) = (0.3, 0.2);
    let (one, left) = through(&[(light, takes, 200.0)]);
    let many: Vec<_> = (0..64).map(|_| (light, takes, 200.0 / 64.0)).collect();
    let (cut, _) = through(&many);
    assert!((one - light / takes).abs() < 1.0e-3 && left < 1.0e-6);
    assert!((one - cut).abs() < 1.0e-3, "{one} and {cut}");
    assert_eq!(through(&[(0.0, 0.0, 50.0)]), (0.0, 1.0), "clear air is not there");
}

/// The layers begin near the eye, end at the level's reach and never fold back.
#[test]
fn the_layers_run_from_the_eye_to_the_reach() {
    let l = level(DEFAULT_LEVEL);
    let ends: Vec<f32> = (0..=l.cells.2).map(|k| ahead_at(k as f32, l.cells.2, l.reach_m)).collect();
    assert!((ends[0] - NEAR_M).abs() < 1.0e-6 && (ends[ends.len() - 1] - l.reach_m).abs() < 1.0e-2);
    assert!(ends.windows(2).all(|w| w[1] > w[0]));
}

/// The smoke crossing every height is the same: what it loses in thickness it gains in width.
#[test]
fn a_plume_thins_as_it_widens() {
    let p = Plume {
        base: Vec3::ZERO,
        up: Vec3::Y,
        radius_m: 0.25,
        widens: 0.2,
        height_m: 20.0,
        lean: Vec3::new(0.3, 0.0, 0.0),
        rises_m_s: 1.0,
        billow_m: 0.3,
        haze: Haze { scatters: Vec3::ONE, takes: 1.0, forward: 0.5 },
    };
    let across = |h: f32| {
        let (step, n) = (p.radius_m + p.widens * h, 80);
        let d = 4.0 * step / n as f32;
        (0..n * n)
            .map(|i| {
                let (x, z) = (((i % n) as f32 + 0.5) * d - 2.0 * step, ((i / n) as f32 + 0.5) * d - 2.0 * step);
                plume_at(&p, Vec3::new(x + p.lean.x * h, h, z)) * d * d
            })
            .sum::<f32>()
    };
    let (low, high) = (across(1.0), across(12.0));
    assert!(low > 0.0 && (high / low - 1.0).abs() < 0.02, "{low} at 1 m, {high} at 12 m");
    assert_eq!(plume_at(&p, Vec3::new(0.0, -0.1, 0.0)), 0.0, "none under the fire");
}

/// The structs the shaders read are the structs written, field for field.
#[test]
fn the_blocks_are_the_shaders() {
    let fields = |src: &str, name: &str| {
        let at = src.find(&format!("struct {name} {{")).unwrap_or_else(|| panic!("{name}"));
        src[at..at + src[at..].find('}').unwrap()].matches(": vec4<f32>,").count()
    };
    assert_eq!(size_of::<PlumeRow>(), 16 * fields(CELLS_WGSL, "Plume"));
    assert_eq!(size_of::<AirUniforms>(), 16 * fields(CELLS_WGSL, "Air") + PLUMES * size_of::<PlumeRow>());
    assert_eq!(size_of::<ThroughUniforms>(), 16 * fields(THROUGH_WGSL, "Through"));
    assert!(CELLS_WGSL.contains(&format!("plumes: array<Plume, {PLUMES}>,")));
}

/// Both modules read as the game puts them together, and the constants they share agree.
#[test]
fn the_shaders_validate() {
    for (name, src) in [("lit_air", source(shader_loader::assembled_pbr_source())), ("lit_air_through", super::super::tone_curve::with_curve(THROUGH_WGSL))] {
        let module = wgpu::naga::front::wgsl::parse_str(&src).unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(&src)));
        wgpu::naga::valid::Validator::new(wgpu::naga::valid::ValidationFlags::all(), wgpu::naga::valid::Capabilities::all())
            .validate(&module)
            .unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(&src)));
    }
    let scale = "const AIR_SCALE: f32 = 4096.0;";
    assert!(CELLS_WGSL.contains(scale) && THROUGH_WGSL.contains(scale));
}
