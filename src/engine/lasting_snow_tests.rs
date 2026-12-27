//! Snow caps: the shader's half of the rule run from its own text, and pictures of it.

use super::*;
use glam::DVec3;

const PART: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/84-lasting-snow.wgsl"));

fn data(file: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(file)
}

/// The shipped rule over the shipped air.
#[cfg(feature = "native")]
fn shipped() -> rule::LastingSnow {
    let read = |f: &str| std::fs::read_to_string(data(f)).unwrap_or_else(|e| panic!("{f}: {e}"));
    rule::LastingSnow::new(rule::Rule::from_ron(&read(rule::RULE_FILE)).unwrap(), &rule::Air::from_csv(&read(rule::EARTH_FILE)).unwrap())
}

/// The shader finds at a place the two heights the game does: the ground under your feet and the white you see are one.
/// Seen red (run 52094513651) with east and west changed over: "at 46.85, -121.76: the shader has [302.24106, 1555.67] and the game Lines { shows_m:
/// 523.599, covers_m: 1443.8403 }".
#[test]
#[cfg(feature = "native")]
fn the_shader_finds_the_same_two_heights() {
    use crate::renderer::shader_loader::wgsl_eval::{Evaluator, Value};
    use crate::renderer::test_pictures::cut;
    // A table made up on the spot, in place of the buffer's.
    let told = |k: u32| (4000 + (k * 7) % 977 * 3) | (9000 + (k * 5) % 1013 * 2) << 16;
    let read = "surface_marks[LASTING_SNOW_AT + 3u + k / 4u][k % 4u]";
    let part = cut(PART, "const LASTING_SNOW_AT", "// Where this pixel is").to_string() + cut(PART, "fn lasting_snow_cell(", "// How deep, metres");
    assert!(part.contains(read), "the shader reads its table with {read}");
    let src = part.replace(read, "told(k)") + "\nfn told(k: u32) -> u32 { return (4000u + (k * 7u) % 977u * 3u) | ((9000u + (k * 5u) % 1013u * 2u) << 16u); }\n";
    let module = Evaluator::parse(&src).expect("the two heights' part parses");
    let ev = Evaluator::new(&module);
    let high = |q: u32| q as f32 * 0.25 - 1000.0;
    let now: Vec<rule::Lines> = (0..(rule::ACROSS * rule::DOWN) as u32).map(|k| rule::Lines { shows_m: high(told(k) & 0xffff), covers_m: high(told(k) >> 16) }).collect();
    for (lat, lon) in [(46.85, -121.76), (-43.6, 170.1), (0.0, 0.0), (28.1, 86.7), (78.9, 179.6), (-89.0, -179.9), (89.9, 12.0)] {
        let up = humanity_terrain::planet_heightmap::latlon_to_dir(lat, lon);
        let seen = ev.call("lasting_snow_lines", vec![Value::vec(&up.to_array())]).expect("it runs").floats().unwrap();
        let ours = rule::lines_at(&now, f64::from(lat), f64::from(lon));
        assert!((seen[0] - ours.shows_m).abs() < 0.6 && (seen[1] - ours.covers_m).abs() < 0.6, "at {lat}, {lon}: the shader has {seen:?} and the game {ours:?}");
    }
    assert!(PART.contains(&format!("const LASTING_SNOW_AT: u32 = {}u;", crate::renderer::surface_marks::LASTING_SNOW_AT)));
    assert!(PART.contains(&format!("const LASTING_SNOW_ACROSS: i32 = {};", rule::ACROSS)) && PART.contains(&format!("const LASTING_SNOW_DOWN: i32 = {};", rule::DOWN)));
}

/// The table fits where it is put, and says what the shader reads out of it.
/// Seen red (run 52094513651) without its sign that it is there: "left: (6371000.0, 0) right: (6371000.0, 1)".
#[test]
#[cfg(feature = "native")]
fn the_table_fits_its_place() {
    let snow = shipped();
    let rows = rows(&snow.rule, &snow.now(0.0), 6_371_000.0);
    assert_eq!(rows.len(), crate::renderer::surface_marks::LASTING_SNOW_ROWS);
    assert_eq!((f32::from_bits(rows[0][0]), rows[0][1]), (6_371_000.0, 1));
    assert_eq!(f32::from_bits(rows[1][1]), snow.rule.deepest_m as f32);
}

/// Without a table nothing lies anywhere, and only the Earth has one.
#[test]
fn a_world_without_a_table_has_none() {
    let mut caps = Caps::default();
    assert_eq!(caps.depth_m("earth", DVec3::Y, 3000.0), 0.0);
    let whole = rule::Rule::from_ron(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/weather/lasting_snow.ron"))).unwrap();
    let covered_m = (whole.covers_mm - whole.shows_mm) / whole.settled_kg_m3;
    caps.snow = Some(rule::LastingSnow::new(whole, &rule::Air { cells: Vec::new() }));
    caps.now = vec![rule::Lines { shows_m: 1000.0, covers_m: 1200.0 }; rule::ACROSS * rule::DOWN];
    assert_eq!(caps.depth_m("mars", DVec3::Y, 3000.0), 0.0);
    assert_eq!(caps.depth_m("earth", DVec3::X, 900.0), 0.0);
    let (low, high) = (caps.depth_m("earth", DVec3::X, 1200.0), caps.depth_m("earth", DVec3::X, 1500.0));
    assert!((f64::from(low) - covered_m).abs() < 0.01 && high > 2.0 * low, "{low} {high}");
}

/// THE WORLD'S SNOW in four months, over the game's own picture and heights of the Earth.
#[test]
#[ignore = "draws pictures: just snapshot snow_world"]
#[cfg(feature = "native")]
fn snapshot_snow_world() {
    let snow = shipped();
    let earth = humanity_terrain::planet_heightmap::PlanetHeightmap::load(&data("planets/earth_heightmap.bin")).expect("the Earth's heights");
    let looks = humanity_terrain::planet_albedo::PlanetAlbedo::load(&data("planets/earth_albedo.bin")).expect("the Earth's picture");
    // (name, west, east, south, north, how wide)
    for (name, west, east, south, north, wide) in [("world", -180.0f32, 180.0f32, -90.0f32, 90.0f32, 1000u32), ("washington", -126.0, -116.0, 44.5, 50.0, 1000), ("alps", 3.0, 19.0, 42.0, 50.0, 1000), ("himalaya", 70.0, 100.0, 24.0, 40.0, 1000)] {
        let tall = (wide as f32 * (north - south) / (east - west)) as u32;
        let mut out = image::RgbImage::new(wide * 2, tall * 2);
        for (k, since) in [(0u32, 0.0), (1, 0.25), (2, 0.5), (3, 0.75)] {
            let now = snow.now(since);
            for y in 0..tall {
                for x in 0..wide {
                    let (lon, lat) = (west + (east - west) * (x as f32 + 0.5) / wide as f32, north - (north - south) * (y as f32 + 0.5) / tall as f32);
                    let high = earth.sample_meters_latlon(lat, lon);
                    let mut c = looks.sample_linear_latlon(lat, lon);
                    if high > 0.0 {
                        let lines = rule::lines_at(&now, f64::from(lat), f64::from(lon));
                        let deep = snow.rule.depth_m(f64::from(high - lines.shows_m), lines) as f32;
                        let white = ((deep - 0.015) / 0.02).clamp(0.0, 1.0);
                        c = std::array::from_fn(|i| c[i] + ([0.82, 0.86, 0.90][i] - c[i]) * white);
                    }
                    let px = c.map(|v| humanity_terrain::planet_albedo::linear_to_srgb_byte(v));
                    out.put_pixel(x + (k % 2) * wide, y + (k / 2) * tall, image::Rgb(px));
                }
            }
        }
        out.save(format!("tests/snapshots/snow_world_{name}.png")).expect("it is written");
    }
}

/// A MOUNTAIN IN FOUR MONTHS, of Mount Rainier's height and at its place, in the shader's own snow: from 26 km off on the left, from 300 km
/// straight up on the right. (Made-up ridges: the game's heights of it are 5 km apart.)
#[test]
#[ignore = "draws pictures: just snapshot snow_mountain"]
#[cfg(feature = "native")]
fn snapshot_snow_mountain() {
    use crate::renderer::{surface_marks, test_gpu, test_pictures};
    let Some(gpu) = test_gpu::open(test_gpu::Ask::new("snapshot_snow_mountain")) else { return };
    const SIZE: (u32, u32) = (1200, 432);
    let detail = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/20-surface-detail.wgsl"));
    let noise = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/10-lighting-patterns.wgsl"));
    let src = [
        "@group(0) @binding(14) var<storage, read> surface_marks: array<vec4<u32>>;
         @group(1) @binding(0) var<uniform> how: array<vec4<f32>, 4>;
         @group(1) @binding(1) var<storage, read_write> seen: array<vec4<f32>>;
         fn detail_octave_fade(l: f32, f: f32) -> f32 { return smoothstep(4.0, 12.0, l / f); }\n",
        test_pictures::cut(detail, "fn micro_hash(", "// ── Ground PBR"),
        test_pictures::cut(noise, "const LATTICE_HASH_KX", "// FBM (fractal"),
        test_pictures::cut(PART, "const LASTING_SNOW_AT", "// The same for what does not say"),
        test_pictures::cut(PART, "fn lasting_snow_in_wood(", "\n}"),
        "\n}
        // how: straight up at the mountain; toward the east there; toward the north there (w: the world's radius); the Sun (east, up, north).
        fn high(p: vec2<f32>) -> f32 {
            let bent = p + 900.0 * (vec2<f32>(value_noise(p / 2600.0), value_noise(p / 2600.0 + 40.0)) - 0.5);
            var f = 0.0; var a = 0.5; var q = bent / 3800.0;
            for (var i = 0; i < 7; i = i + 1) { let r = 1.0 - abs(2.0 * value_noise(q) - 1.0); f = f + a * r * r; a = a * 0.48; q = q * 2.07 + 11.0; }
            return 350.0 + 3500.0 * exp(-length(p) / 5600.0) + f * mix(1350.0, 700.0, exp(-length(p) / 3000.0));
        }
        fn shown(p: vec2<f32>, wide: f32) -> vec3<f32> {
            let e = max(wide, 12.0);
            let h = high(p);
            let n = normalize(vec3<f32>(high(p - vec2<f32>(e, 0.0)) - high(p + vec2<f32>(e, 0.0)), 2.0 * e, high(p - vec2<f32>(0.0, e)) - high(p + vec2<f32>(0.0, e))));
            let r = how[2].w;
            let up = normalize(how[0].xyz * r + how[1].xyz * p.x + how[2].xyz * p.y);
            let there = how[1].xyz * n.x + how[0].xyz * n.y + how[2].xyz * n.z;
            let trees = smoothstep(1950.0, 1700.0, h + 300.0 * (value_noise(p / 300.0) - 0.5)) * smoothstep(0.6, 0.75, n.y);
            var c = mix(vec3<f32>(0.15, 0.135, 0.125) * (0.7 + 0.6 * value_noise(p / 60.0)), vec3<f32>(0.03, 0.052, 0.022) * (0.7 + 0.6 * value_noise(p / 25.0)), trees);
            let deep = lasting_snow(up, r + h, there, wide);
            let white = smoothstep(0.0, 0.02, deep * smoothstep(0.55, 0.8, n.y) - 0.015) * lasting_snow_in_wood(c, wide);
            c = mix(c, vec3<f32>(0.82, 0.86, 0.90), white);
            var lit = max(dot(n, how[3].xyz), 0.0);
            var s = 1.0;
            for (var i = 1; i < 14; i = i + 1) { let t = 60.0 * pow(1.45, f32(i)); s = min(s, clamp((h + how[3].y * t - high(p + how[3].xz * t)) / (0.05 * t) + 0.5, 0.0, 1.0)); }
            return c * (vec3<f32>(3.0, 2.7, 2.3) * lit * s + vec3<f32>(0.32, 0.42, 0.62) * (0.5 + 0.5 * n.y)) / 3.14159;
        }
        @compute @workgroup_size(8, 8) fn look(@builtin(global_invocation_id) id: vec3<u32>) {
            if (id.x >= 1200u || id.y >= 432u) { return; }
            let k = id.y * 1200u + id.x;
            if (id.x >= 768u) {
                let wide = 100.0;
                seen[k] = vec4<f32>(shown(vec2<f32>(f32(id.x) - 984.0, 216.0 - f32(id.y)) * wide, wide), 1.0);
                return;
            }
            // From the south-east, 2,600 m high.
            let eye = vec3<f32>(17000.0, 2600.0, -20000.0);
            let ahead = normalize(vec3<f32>(0.0, 2100.0, 0.0) - eye);
            let right = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), ahead));
            let up = cross(ahead, right);
            let q = (vec2<f32>(f32(id.x), f32(id.y)) + 0.5 - vec2<f32>(384.0, 216.0)) / 384.0 * 0.42;
            let way = normalize(ahead + right * q.x - up * q.y);
            var t = 300.0;
            var c = mix(vec3<f32>(0.42, 0.55, 0.75), vec3<f32>(0.15, 0.27, 0.55), clamp(way.y * 4.0, 0.0, 1.0));
            for (var i = 0; i < 420; i = i + 1) {
                let p = eye + way * t;
                let over = p.y - high(p.xz);
                if (over < 0.0008 * t) { c = mix(vec3<f32>(0.42, 0.55, 0.75), shown(p.xz, t * 0.0011), exp(-t / 90000.0)); break; }
                t = t + max(over * 0.35, 0.001 * t);
                if (t > 70000.0) { break; }
            }
            seen[k] = vec4<f32>(c, 1.0);
        }",
    ].concat();
    let snow = shipped();
    let look = crate::renderer::exposure::curve::Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("the eye's file reads");
    let radius = 6_371_000.0f32;
    let up = humanity_terrain::planet_heightmap::latlon_to_dir(46.85, -121.76);
    let east = (humanity_terrain::planet_heightmap::latlon_to_dir(46.85, -121.0) - up).reject_from(up).normalize();
    let north = (humanity_terrain::planet_heightmap::latlon_to_dir(47.5, -121.76) - up).reject_from(up).normalize();
    for (name, since, high_deg) in [("december", 0.0f64, 20.0f32), ("march", 0.25, 40.0), ("june", 0.5, 55.0), ("september", 0.75, 40.0)] {
        let at = surface_marks::LASTING_SNOW_AT as usize;
        let mut buffer = vec![[0u32; 4]; at + surface_marks::LASTING_SNOW_ROWS];
        let table = rows(&snow.rule, &snow.now(since), radius);
        buffer[at..at + table.len()].copy_from_slice(&table);
        let (s, c) = high_deg.to_radians().sin_cos();
        let how = [up.extend(0.0).to_array(), east.extend(0.0).to_array(), north.extend(radius).to_array(), [c * 0.35, s, -c * 0.937, 0.0]];
        let seen = test_pictures::computed(&gpu, src.clone(), bytemuck::cast_slice(&buffer), &how, SIZE);
        test_pictures::save(&format!("snow_mountain_{name}"), &seen, &look, SIZE);
    }
}
