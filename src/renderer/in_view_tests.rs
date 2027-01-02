//! What is in view (renderer/in_view.rs): nothing that can show in the picture is left out. No GPU.

use super::*;
use glam::Quat;

/// A small number source, so a failing case can be named by its number and comes back.
struct Dice(u64);

impl Dice {
    /// The next number, from `lo` to `hi`.
    fn between(&mut self, lo: f32, hi: f32) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        lo + (hi - lo) * ((self.0 >> 40) as f32 / (1u64 << 24) as f32)
    }
    fn point(&mut self, reach: f32) -> Vec3 {
        Vec3::new(self.between(-reach, reach), self.between(-reach, reach), self.between(-reach, reach))
    }
    fn turn(&mut self) -> Quat {
        Quat::from_xyzw(self.between(-1.0, 1.0), self.between(-1.0, 1.0), self.between(-1.0, 1.0), self.between(0.1, 1.0)).normalize()
    }
}

/// The wind as the vertex shader blows it (`wind_displace`, a plant with leaves): where the vertex of a
/// mesh goes, in the mesh's own space. `the_winds_numbers_are_the_shaders` holds its numbers to the shader's.
fn blown(p: Vec3, iscale: f32, toward: Vec3, speed: f32, t: f32, phase: f32, gust: f32) -> Vec3 {
    let h = p.y.max(0.0) * iscale;
    let lean_frac = (6.0e-4 * speed * speed).min(0.30);
    let hn = (h / 12.0).clamp(0.1, 1.0);
    let lean = h * hn * lean_frac;
    let sway = h * (0.020 + 0.55 * hn * lean_frac) * (t * (0.9 + 0.02 * speed) + phase).sin();
    let fl = (h * 0.35).clamp(0.10, 1.0);
    let fv = (speed / 6.0).clamp(0.35, 3.0);
    let f = (t * (5.1 + 0.15 * speed) + phase * 3.7 + h * 2.3).sin();
    let g = (t * (6.7 + 0.20 * speed) + phase * 2.1 + h * 1.7).cos();
    let across = Vec3::new(-toward.z, 0.0, toward.x);
    p + (toward * ((lean + sway) * gust + f * 0.055 * gust * fl * fv) + Vec3::Y * (g * 0.030 * gust * fl * fv) + across * (g * 0.040 * gust * fl * fv)) / iscale
}

fn object(position: Vec3, rotation: Quat, scale: Vec3) -> RenderObject {
    RenderObject { position, rotation, scale, mesh: 0, material: 0, fade: 0.0 }
}

/// A view of one of the kinds the game draws with: a lens (the player, a camera screen), the narrow
/// window of a mirror or a portal, seen from one side, or a plan from straight above (a map tile), near and
/// far swapped as the game has them.
fn view(d: &mut Dice) -> Mat4 {
    use glam::camera::rh::proj::directx::{orthographic, perspective};
    let from = Mat4::from_rotation_translation(d.turn(), d.point(5.0)).inverse();
    if d.between(0.0, 1.0) < 0.2 {
        let half = d.between(2.0, 30.0);
        return orthographic(-half, half, -half, half, 200.0, 0.05) * from;
    }
    let far = if d.between(0.0, 1.0) < 0.5 { 500.0 } else { 1.0e12 };
    if d.between(0.0, 1.0) < 0.3 {
        // The glass: how far to its left, right, bottom and top edge at the near distance (renderer/mirror.rs).
        let near = d.between(0.05, 2.0);
        let (left, bottom) = (d.between(-2.0, 1.0) * near, d.between(-2.0, 1.0) * near);
        let (right, top) = (left + d.between(0.2, 2.0) * near, bottom + d.between(0.2, 2.0) * near);
        return crate::renderer::mirror::off_axis_reverse_z(left, right, bottom, top, near, far) * from;
    }
    perspective(d.between(20.0, 110.0).to_radians(), d.between(0.5, 2.4), far, 0.05) * from
}

/// NOTHING THAT CAN SHOW IS LEFT OUT. Thousands of shapes, moved, turned, stretched and blown about by
/// winds up to a hurricane's, before thousands of views: whenever any vertex, as the shader puts it,
/// lands in the picture (moved by up to half a pixel, as temporal anti-aliasing moves it), the object is
/// kept; and more than half are left out, so the rule does something.
#[test]
fn nothing_that_can_show_in_the_picture_is_left_out() {
    let mut d = Dice(0x9E37_79B9_7F4A_7C15);
    let (mut shown, mut out) = (0, 0);
    for case in 0..60_000 {
        let view_proj = view(&mut d);
        let sides = sides(view_proj);
        let sways = d.between(0.0, 1.0) < 0.5;
        // A plant stands on its foot (y = 0 up); anything else lies anywhere about its own middle.
        let size = d.between(0.1, 3.0);
        let points: Vec<Vec3> = (0..8)
            .map(|_| {
                let p = d.point(size);
                if sways { Vec3::new(p.x * 0.3, p.y.abs(), p.z * 0.3) } else { p }
            })
            .collect();
        // A photographed plant is a metre tall and drawn thirty times its size (the shader's own words).
        let one = d.between(0.2, if sways { 20.0 } else { 6.0 });
        let scale = if sways { Vec3::splat(one) } else { Vec3::new(one, d.between(0.2, 6.0), d.between(-6.0, -0.2)) };
        let o = object(d.point(40.0), d.turn(), scale);
        let bounds = crate::renderer::mesh::bounding_sphere(
            &points.iter().map(|p| humanity_core::vertex::Vertex { position: p.to_array(), normal: [0.0, 1.0, 0.0], uv: [0.0, 0.0] }).collect::<Vec<_>>(),
        );
        let model = Mat4::from_scale_rotation_translation(o.scale, o.rotation, o.position);
        let toward = {
            let a = d.between(0.0, std::f32::consts::TAU);
            Vec3::new(a.cos(), 0.0, a.sin())
        };
        let (speed, t, phase, gust) = (d.between(0.0, 70.0), d.between(0.0, 5.0e3), d.between(-50.0, 50.0), d.between(0.30, 1.0));
        // Half a pixel of a picture 200 pixels wide, either way.
        let shift = [d.between(-0.005, 0.005), d.between(-0.005, 0.005)];
        let in_picture = points.iter().any(|&p| {
            let local = if sways { blown(p, one.max(1.0e-4), toward, speed, t, phase, gust) } else { p };
            let c = view_proj * model * local.extend(1.0);
            let (x, y) = (c.x + shift[0] * c.w, c.y + shift[1] * c.w);
            c.w > 0.0 && x.abs() <= c.w && y.abs() <= c.w && (0.0..=c.w).contains(&c.z)
        });
        let kept = may_show(&sides, bounds, sways, &o);
        assert!(kept || !in_picture, "case {case}: a shape that shows in the picture was left out (sways: {sways}, wind {speed:.1} m/s, scale {scale:?})");
        shown += in_picture as u32;
        out += !kept as u32;
    }
    assert!(shown > 5_000, "only {shown} shapes showed at all: the test looked at too little");
    assert!(out > 30_000, "only {out} of 60,000 were left out: the rule saves too little");
}

/// A TREE THE WIND BLOWS INTO THE PICTURE IS DRAWN. A 20 m tree in a storm stands below the slanted lower
/// edge of a tilted view, and only its bent top reaches over it. The sphere of the tree standing still
/// stays below the edge, so without the wind's reach the top would vanish.
#[test]
fn a_tree_the_wind_blows_into_the_picture_is_drawn() {
    let tall = 20.0;
    let bounds = [0.0, 0.5, 0.0, 0.5 * 1.1 + 0.05]; // a pole one unit high, as `bounding_sphere` holds it
    let tree = object(Vec3::ZERO, Quat::IDENTITY, Vec3::splat(tall));
    let top = blown(Vec3::Y, tall, Vec3::X, 60.0, 0.0, std::f32::consts::FRAC_PI_2, 1.0) * tall;
    // The picture's own "up" leans 45 degrees over the way the wind blows; its lower edge is 20 m up it.
    let up = Vec3::new(1.0, 1.0, 0.0).normalize();
    let eye = Mat4::from_rotation_translation(Quat::from_rotation_z(-std::f32::consts::FRAC_PI_4), up * 20.0 + Vec3::Z * 100.0);
    let view_proj = glam::camera::rh::proj::directx::orthographic(-30.0, 30.0, 0.0, 60.0, 200.0, 0.05) * eye.inverse();
    let seen = view_proj * top.extend(1.0);
    assert!(seen.x.abs() < 1.0 && seen.y.abs() < 1.0 && (0.0..1.0).contains(&seen.z), "the bent top shows in the picture: {seen:?}");
    let sides = sides(view_proj);
    assert!(!may_show(&sides, bounds, false, &tree), "standing still it would not show");
    assert!(may_show(&sides, bounds, true, &tree), "and with the wind it is drawn");
}

/// The wind's numbers in `SWAY`, `FLUTTER_M` and the test's own wind are the vertex shader's, and nothing
/// else in the vertex shader moves an object's vertices: the wind (`may_sway`) and the sea's waves
/// (`placed_by_shader`) are the only two. A third mover has to be let into renderer/in_view.rs, or what
/// it carries into the picture is not drawn.
#[test]
fn the_winds_numbers_are_the_shaders() {
    let pbr = crate::renderer::shader_loader::assembled_pbr_source();
    for line in [
        "min(6.0e-4 * v2, 0.30),",
        "let lean_m = h * hn * lean_frac;",
        "let sway_amp = h * (0.020 + 0.55 * hn * lean_frac);",
        "let hn = clamp(h / wind_ref_m, 0.1, 1.0);",
        "let gust = 0.65 + 0.35 * sin(travel);",
        "+ wind_dir * ((lean_m + sway) * gust * obj_per_m);",
        "let fl = clamp(h * select(0.35, 1.6, is_grass), 0.10, 1.0);",
        "let fv = clamp(wind_v / 6.0, 0.35, 3.0);",
        "+ wind_dir * (f * 0.055 * gust * fl * fv * obj_per_m)",
        "+ vec3<f32>(0.0, 1.0, 0.0) * (g * 0.030 * gust * fl * fv * obj_per_m)",
        "* (g * 0.040 * gust * fl * fv * obj_per_m);",
    ] {
        assert!(pbr.lines().any(|l| l.trim() == line), "the vertex shader's wind has `{line}`; if it changed, so must SWAY or FLUTTER_M (renderer/in_view.rs) and `blown` here");
    }
    let start = pbr.find("fn vs_main(").expect("vs_main");
    let end = start + pbr[start..].find("\n}").expect("the end of vs_main");
    let moves: Vec<&str> = pbr[start..end].lines().map(str::trim).filter(|l| l.starts_with("world_pos = ") || l.starts_with("world_pos.") || l.starts_with("world_pos +=")).collect();
    assert_eq!(moves.len(), 4, "vs_main moves its vertex in two places, the wind and the waves, each made whole again after: {moves:#?}");
}

/// WHAT IS LEFT OUT OF THE PICTURE STILL THROWS ITS SHADOW INTO IT, AND STANDS IN THE MIRROR (2026-12-25). Somebody two metres behind
/// the eye is not drawn. A lamp farther behind throws their shadow ahead of the eye, so the lamp's map has them, and so has the Sun's;
/// and a mirror on the wall ahead shows them. Then the wiring: the shadow pass and the mirror are given the frame's whole lists, and
/// one place alone asks what is in view.
#[test]
fn what_stands_behind_you_still_throws_its_shadow_and_stands_in_the_mirror() {
    use local_shadows::{cube_face_of, cube_face_view, face_keeps, frustum_planes, sun_keeps, view_from_above};
    // At the origin, looking along -z.
    let picture = glam::camera::rh::proj::directx::perspective(1.4, 1.6, 500.0, 0.05);
    let (at, tall) = (Vec3::new(0.0, 0.0, 2.0), 0.9);
    let somebody = object(at, Quat::IDENTITY, Vec3::ONE);
    assert!(!may_show(&sides(picture), [0.0, 0.0, 0.0, tall], false, &somebody), "behind the eye, so not drawn");

    let (lamp, reach, res) = (Vec3::new(0.0, 0.5, 5.0), 8.0, 256);
    let face = cube_face_of(at - lamp);
    let planes = frustum_planes(&cube_face_view(lamp, face, reach, res, 2.5));
    let camera = frustum_planes(&picture);
    assert!(face_keeps(&planes, &camera, lamp, reach, 2.0 / res as f32, 2.5, false, at, tall), "their shadow by the lamp behind them falls ahead");
    let sun = frustum_planes(&view_from_above(Vec3::ZERO, Vec3::new(0.3, 1.0, 0.2), 8.0, 1024, 20.0, 12.0));
    assert!(sun_keeps(&sun, 16.0 / 1024.0, at, tall), "and by the Sun, round the eye");

    // Two metres square, on the wall three metres ahead, its top left corner first.
    let (corner, right, down) = (Vec3::new(-1.0, 1.0, -3.0), Vec3::X * 2.0, Vec3::NEG_Y * 2.0);
    let glass = crate::renderer::mirror::reflected_view(corner, right, down, Vec3::Z, Vec3::ZERO, 40.0).expect("the eye is before it");
    let seen = sides(glass.proj * glass.view);
    assert!(may_show(&seen, [0.0, 0.0, 0.0, tall], false, &somebody), "in the mirror they stand");
    let hidden = object(Vec3::new(0.0, 0.0, -8.0), Quat::IDENTITY, Vec3::ONE);
    assert!(!may_show(&seen, [0.0, 0.0, 0.0, tall], false, &hidden), "what is behind the wall does not");

    let text = |file: &str| std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
    let passes = text("src/engine/frame_world_passes.rs");
    let (before, rest) = passes.split_once("render_shadow_atlas(").expect("the shadow pass is drawn there");
    let given = rest.split_once("],").expect("the shadow pass is given its lists there").0;
    for list in ["(solid, Vec3::ZERO, CasterList::Scene)", "(clear, Vec3::ZERO, CasterList::SeeThrough)", "(&f.people_render_space, Vec3::ZERO, CasterList::Scene)"] {
        assert!(given.contains(list), "the shadow pass is no longer given all of {list}");
    }
    // The whole lists, but under the deck, where nothing over it casts (engine/closed_rooms.rs, 2027-01-01).
    let whole = "let (solid, clear) = below.as_ref().map_or((&f.all_objects, &f.transparent_objects), |[solid, clear]| (solid, clear));";
    assert!(before.contains(whole), "the shadow pass is not given the frame's whole lists any more");
    let below = before.rsplit_once("let below = ").expect("what casts under the deck").1;
    assert!(below.contains("closed_rooms::nobody_sees_over(state)"), "something but the deck leaves casters out: {below}");
    assert!(text("src/engine/mirrors.rs").contains("reflection_list(lists.opaque,"), "a mirror no longer starts from the whole list");
    let folder = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("src/renderer");
    let asks: Vec<String> = std::fs::read_dir(folder).expect("the renderer's folder").flatten().map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|f| f.ends_with(".rs") && !f.contains("_tests") && text(&format!("src/renderer/{f}")).contains(".in_view(objects")).collect();
    assert_eq!(asks, ["scene_draw.rs"], "one place asks what is in view, for its own draws");
}

/// What the rule cannot be sure of is drawn, wherever it stands: a mesh of unknown bounds, a place or a
/// size that is no number; and of the materials, the ones the shader puts in their place itself.
#[test]
fn what_is_not_certain_is_drawn() {
    let ahead = glam::camera::rh::proj::directx::perspective(1.0, 1.6, 500.0, 0.05);
    let sides = sides(ahead);
    let still = |p: Vec3| object(p, Quat::IDENTITY, Vec3::ONE);
    let (behind, ball) = (Vec3::new(0.0, 0.0, 50.0), [0.0, 0.0, 0.0, 1.0]);
    assert!(may_show(&sides, ball, false, &still(-behind)), "ahead of the eye");
    assert!(!may_show(&sides, ball, false, &still(behind)), "behind the eye");
    assert!(may_show(&sides, crate::renderer::mesh::UNBOUNDED, false, &still(behind)), "unknown bounds");
    assert!(may_show(&sides, ball, false, &still(Vec3::splat(f32::NAN))), "a place that is no number");
    assert!(may_show(&sides, ball, false, &object(behind, Quat::IDENTITY, Vec3::splat(f32::INFINITY))), "a size without end");
    assert!(may_show(&sides, [0.0, 0.0, 0.0, 60.0], false, &still(behind)), "a room the eye stands in");
    for t in [12.0, 13.0, 14.0, 15.0, 16.0, 23.0] {
        assert!(placed_by_shader(t), "type {t}: the ground, the air, the clouds, the sea and the grass are always drawn");
    }
    for t in [0.0, 1.0, 11.0, 17.0, 19.0, 20.0, 21.0, 22.0, 24.0] {
        assert!(!placed_by_shader(t), "type {t} stands where its mesh says");
    }
    for t in [19.0, 20.0, 21.0, 22.0] {
        assert!(may_sway(t), "type {t} may sway");
    }
}

/// SOMEBODY BEHIND THE EYE IS NOT DRAWN, and somebody whose hand alone may reach into the picture is: whoever stands past the nearest is asked
/// by the ball their shadow is asked with (renderer/skinning.rs). Until 2027-01-01 a whole crowd behind the eye was worked out for nothing.
#[test]
fn a_person_behind_the_eye_is_not_drawn_and_one_at_the_edge_is() {
    let at = |x: f32, z: f32| Vec3::new(x, 0.9, z);
    let view = glam::camera::rh::proj::directx::perspective_infinite_reverse(1.0, 16.0 / 9.0, 0.05) * glam::camera::rh::view::look_at_mat4(Vec3::Y * 1.7, at(0.0, -10.0), Vec3::Y);
    let seen = InView(Some((Vec::new(), sides(view))));
    let r = local_shadows::BODY_RADIUS_M;
    assert!(seen.has_ball(at(0.0, -10.0), r) && seen.has_ball(at(0.0, 1.0), r), "before the eye, and a step behind it, whose arm may reach past it");
    assert!(!seen.has_ball(at(0.0, 10.0), r) && !seen.has_ball(at(60.0, -10.0), r), "behind the eye, and far to the side");
    // The picture's right edge, 10 m ahead: half its height is tan(0.5) of that, its width 16 to 9 as much.
    let edge = 0.5_f32.tan() * 10.0 * 16.0 / 9.0;
    assert!(seen.has_ball(at(edge + 1.5, -10.0), r), "a metre and a half past the edge");
    assert!(InView(None).has_ball(at(0.0, 10.0), r), "with the switch on, everybody");
}

/// The switch: with it on, every object of a list is drawn, in a list of any length.
#[test]
fn a_view_that_was_not_asked_about_draws_everything() {
    let all = InView(None);
    let some = InView(Some((vec![true, false], [Vec4::ZERO; 6])));
    assert!((0..5).all(|i| all.has(i)));
    assert_eq!([some.has(0), some.has(1), some.has(2)], [true, false, true], "past the end of its answers it draws");
}
