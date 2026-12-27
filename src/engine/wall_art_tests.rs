//! Tests of wall_art.rs: the shipped paintings are painted, cut out and lit, and hang on the town's walls.

use super::*;
use humanity_ship::ring_plots::SharedPlaces;

fn data_dir() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// THE SHIPPED PAINTINGS: eight, each with a sheet that lies within its picture and faces who stands before it, all of it painted, and the
/// smaller copies as bright as the picture (nothing dark comes in from past the edge); 25 MB of video memory in all.
/// Seen red (2026-12-26) with the sheet wound the other way: "0: a face looks into the wall"
#[test]
fn the_shipped_paintings_are_painted_and_cut_out() {
    let all = painted(&data_dir()).expect("the shipped paintings read");
    assert_eq!(all.len(), 8);
    let mut bytes = 0;
    for (n, o) in all.iter().enumerate() {
        let (w, h) = o.size_m;
        assert!(o.vertices.iter().all(|v| v.position[0].abs() <= 0.5 * w && v.position[1].abs() <= 0.5 * h), "{n}: it lies past its picture");
        let at = |k: u32| Vec3::from(o.vertices[k as usize].position);
        let mut area = 0.0;
        for t in o.corners.chunks_exact(3) {
            let face = (at(t[1]) - at(t[0])).cross(at(t[2]) - at(t[0]));
            assert!(face.z > 0.0, "{n}: a face looks into the wall");
            area += 0.5 * face.z;
        }
        assert!(area > 0.65 * w * h, "{n}: {area} m2 of {} are painted", w * h);
        let ModelLook::Surfaced { base, relief, .. } = &o.look else { panic!("{n}: it has no surface") };
        assert!(*relief, "{n}: it is flat");
        let linear = humanity_core::run_materials::srgb_to_linear;
        let mean = |l: &[u8]| l.chunks_exact(4).map(|t| linear(t[0]) + linear(t[1]) + linear(t[2])).sum::<f32>() / (0.75 * l.len() as f32);
        let (whole, small) = (mean(&base.levels[0]), mean(&base.levels[4]));
        assert!((whole - small).abs() < 0.03 * whole, "{n}: its small copy is {small} bright, and it {whole}");
        bytes += o.look.bytes();
    }
    assert!(bytes < 27_000_000, "they take {bytes} bytes");
}

/// The bare walls of Main Street's halls, in the town's own metres.
fn town() -> Vec<BareWall> {
    let places = SharedPlaces::load(&data_dir()).expect("the shipped places read").places;
    places.iter().enumerate().flat_map(|(n, p)| p.zone.body.bare_walls().into_iter().map(move |w| BareWall { at: w.at + Vec3::X * (100.0 * n as f32), ..w })).collect()
}

/// A HOME HAS WHAT ITS PERSON CHOSE, on any week: the painting they picked by its name in the file, or none; one the file does not have hangs
/// nowhere; and a home whose person never chose is dealt one as before.
/// Seen red (run 52050443850) with "no painting" taken for no answer: a home that chose none was dealt "Hung { which: 6, ... }"
#[test]
fn a_home_has_what_its_person_chose() {
    let ids = ids(&data_dir());
    assert!(ids.len() >= 8 && ids.iter().any(|i| i == "koi"), "{ids:?}");
    let mut art = WallArt { sizes: vec![(4.0, 3.0); ids.len()], ids: ids.clone(), ..Default::default() };
    let walls = [BareWall { at: Vec3::new(1.0, 2.0, 3.0), right: Vec3::X, out: Vec3::Z, wide: 6.0, high: 2.4 }];
    let cell = (0, 32, 5);
    art.pick("r0-32-5", Some(&ids[3]));
    art.pick("r0-32-6", None);
    art.pick("r0-32-7", Some("nobody painted this"));
    for days in [0.0, 40.0, 400.0] {
        let hung = at_home(&walls, &art.sizes, cell, days, art.picked("r0-32-5")).expect("the one they chose");
        assert_eq!((hung.which, hung.at), (3, walls[0].at));
        assert_eq!(at_home(&walls, &art.sizes, cell, days, art.picked("r0-32-6")), None);
        assert_eq!(at_home(&walls, &art.sizes, cell, days, art.picked("r0-32-7")), None);
    }
    assert_eq!(art.picked("r0-1-1"), None);
    let dealt = (0..200).filter(|n| at_home(&walls, &art.sizes, (0, 1, *n), 0.0, None).is_some()).count();
    assert!((40..160).contains(&dealt), "{dealt} of 200 homes are dealt one");
}

/// AS LARGE AND WHERE IT WAS DEALT, whichever way its wall looks and its house is turned: a sheet's corner comes out in the wall's plane, a
/// little before it, the picture's right to the right of who looks at it and its top up; and from behind the wall it is not drawn.
/// Seen red (2026-12-26) with no look at which side the eye is on: "[1, 0, 0]: seen through its wall"
#[test]
fn a_painting_hangs_upright_before_its_wall() {
    let sizes = [(4.0, 3.0)];
    let turn = Quat::from_rotation_y(0.7);
    for out in [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z] {
        let h = Hung { which: 0, at: Vec3::new(3.0, 2.0, 5.0), right: Vec3::Y.cross(out), out, size: 0.8 };
        let at = Vec3::new(10.0, 1.0, -4.0);
        let drawn = |eye: Vec3| {
            let mut groups = vec![Vec::new()];
            let seen = Seen { home: &HomeFrame::at(Vec3::ZERO), eye, in_view: &|_, _| true, days: 0.0, ship_rev: 0 };
            put(&mut groups, &sizes, &h, (at, turn), &seen);
            groups.remove(0)
        };
        let all = drawn(at + turn * out * 6.0);
        assert_eq!(all.len(), 1);
        let c = &all[0];
        let turned = Quat::from_array(c.turn);
        let middle = Vec3::from_slice(&c.pos_fade[..3]);
        assert!((middle - at - turn * out * BEFORE_M).length() < 1.0e-4);
        for (own, there) in [(Vec3::X, turn * h.right), (Vec3::Y, Vec3::Y), (Vec3::Z, turn * out)] {
            assert!((turned * own - there).length() < 1.0e-3, "{out}: its {own} points {}", turned * own);
        }
        assert!(drawn(at - turn * out * 6.0).is_empty(), "{out}: seen through its wall");
        assert!(drawn(at + turn * out * (FAR_M as f32 + 1.0)).is_empty(), "{out}: drawn however far");
    }
}

/// THE PICTURE: the town's longest walls with their paintings, as somebody sees them who stands before them at noon, the light from high up at
/// the left. The wall is only its color here.
#[test]
#[ignore = "draws a picture: just snapshot wall_paintings"]
fn snapshot_wall_paintings() {
    let all = painted(&data_dir()).expect("the shipped paintings read");
    let sizes: Vec<(f32, f32)> = all.iter().map(|o| o.size_m).collect();
    let mut walls = town();
    walls.sort_by(|a, b| b.wide.total_cmp(&a.wide));
    let hung = hang(&walls, &sizes, 5);
    let look = crate::renderer::exposure::curve::Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("the eye's file reads");
    let light = crate::renderer::light::units(14_000.0, [1.0; 3]) / std::f32::consts::PI;
    let sun = Vec3::new(-0.45, 0.7, 0.55).normalize();
    let linear = humanity_core::run_materials::srgb_to_linear;
    let picture = |name: &str, size: (u32, u32), a_dot: f32, middle: Vec3, w: &BareWall, hung: &[Hung]| {
        let mut seen = vec![[0.0f32; 4]; (size.0 * size.1) as usize];
        for (i, s) in seen.iter_mut().enumerate() {
            let (x, y) = ((i as u32 % size.0) as f32 - 0.5 * size.0 as f32, 0.5 * size.1 as f32 - (i as u32 / size.0) as f32);
            let p = middle + w.right * (x * a_dot) + Vec3::Y * (y * a_dot);
            let mut color = if p.y < 0.0 { Vec3::splat(0.23) } else { Vec3::new(0.62, 0.30, 0.20) };
            let mut normal = Vec3::Z;
            for h in hung {
                let (u, v) = ((p - h.at).dot(h.right) / h.size, (p.y - h.at.y) / h.size);
                let o = &all[h.which];
                let (wide, high) = o.size_m;
                // Inside its edge: the triangle of the fan it is in.
                let turn = (v.atan2(u) / std::f32::consts::TAU).rem_euclid(1.0) * SIDES as f32;
                let (a, b) = (Vec3::from(o.vertices[1 + turn as usize % SIDES].position), Vec3::from(o.vertices[1 + (turn as usize + 1) % SIDES].position));
                if (b - a).cross(Vec3::new(u, v, 0.0) - a).z <= 0.0 {
                    continue;
                }
                let ModelLook::Surfaced { base, surface, .. } = &o.look else { continue };
                let texel = |l: &model_materials::Levels| {
                    let (x, y) = (((u / wide + 0.5) * l.w as f32) as u32, ((0.5 - v / high) * l.h as f32) as u32);
                    let k = 4 * (y.min(l.h - 1) * l.w + x.min(l.w - 1)) as usize;
                    <[u8; 4]>::try_from(&l.levels[0][k..k + 4]).expect("four bytes")
                };
                let (c, s) = (texel(base), texel(surface));
                color = Vec3::new(linear(c[0]), linear(c[1]), linear(c[2]));
                let lean = (f32::from(s[0]) - 128.0, f32::from(s[1]) - 128.0);
                normal = Vec3::new(lean.0 / 127.0, lean.1 / 127.0, 1.0).normalize();
            }
            *s = (color * light * (0.35 + 1.0 * normal.dot(sun).max(0.0))).extend(1.0).to_array();
        }
        crate::renderer::test_pictures::save(name, &seen, &look, size);
    };
    for (n, w) in walls.iter().take(2).enumerate() {
        let here: Vec<Hung> = hung.iter().filter(|h| h.out == w.out && (h.at - w.at).dot(w.out).abs() < 0.01 && (h.at - w.at).length() < 0.5 * w.wide).copied().collect();
        let wide = (w.wide + 2.0) / 1800.0;
        picture(&format!("wall_paintings_{n}"), (1800, ((w.high + 2.2) / wide) as u32), wide, Vec3::new(w.at.x, 0.5 * w.high + 0.7, w.at.z), w, &here);
    }
    // Each by itself, and one from an arm's length.
    let w = BareWall { at: Vec3::Y * 2.0, right: Vec3::X, out: Vec3::Z, wide: 6.0, high: 3.0 };
    for (which, s) in sizes.iter().enumerate() {
        let h = [Hung { which, at: w.at, right: w.right, out: w.out, size: 1.0 }];
        picture(&format!("wall_painting_{which}"), ((s.0 * 220.0) as u32, (s.1 * 220.0) as u32), 1.0 / 215.0, w.at, &w, &h);
    }
    picture("wall_painting_close", (1100, 700), 0.0012, w.at + Vec3::new(-0.75, 0.2, 0.0), &w, &[Hung { which: 0, at: w.at, right: w.right, out: w.out, size: 0.8 }]);
}
