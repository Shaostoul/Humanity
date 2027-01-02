use super::super::{kept_lamps, local_shadows};
use super::*;

const SIZE: (u32, u32, f32) = (4096, 1024, 128.0);

fn fresh(under: Vec3) -> Mat4 {
    local_shadows::view_from_above(under, Vec3::Y, SIZE.2, SIZE.1, 40.0, 8.0)
}

/// Drawn for one picture in four, and looked up in all four from where things stood, while the ship goes on and turns under you.
/// Seen red 2027-01-01 with the kept view looked up as if the ship stood still.
#[test]
fn the_wide_view_is_drawn_every_fourth_picture_and_stays_on_the_ship() {
    let mut kept = WideKept::default();
    let bench = Vec3::new(31.0, 0.4, -77.0);
    let (mut drawn, mut first) = (0, None);
    for n in 0..40 {
        // The frame's space: you stand near its middle, and the home goes by as you walk; it turns a little too.
        let home = (Quat::from_rotation_y(0.0004 * n as f32), Vec3::new(-400.0 - 0.075 * n as f32, -2.0, 900.0));
        let out = Mat4::from_rotation_translation(home.0, home.1);
        let under = Vec3::new(0.3, -2.0, 0.1);
        let shown = kept.choose(fresh(under), Vec3::Y, under, SIZE, home, true);
        // Where the bench is on the picture, by the view that drew it and by the one it is looked up with.
        let place = out.transform_point3(bench + Vec3::new(400.0, 0.0, -900.0));
        let seen = shown.view.project_point3(place);
        assert!((shown.toward - Vec3::Y).length() < 1e-5);
        if shown.draw {
            (drawn, first) = (drawn + 1, Some(seen));
        }
        let off = (seen - first.expect("drawn first")).truncate().length() * SIZE.1 as f32 / 2.0;
        assert!(off < 0.05, "picture {n}: the bench is {off} texels from where it was drawn");
    }
    assert_eq!(drawn, 40 / EVERY as i32);
}

/// Set down elsewhere, lit from elsewhere, at another level, in a new atlas, with the pin or with reuse off: drawn at once.
/// Seen red 2027-01-01 with `AWAY_M` at 6 km.
#[test]
fn the_wide_view_is_drawn_at_once_when_it_would_be_wrong() {
    let home = (Quat::IDENTITY, Vec3::ZERO);
    let ask = |k: &mut WideKept, at: Vec3, toward: Vec3, size, reuse| k.choose(fresh(at), toward, at, size, home, reuse).draw;
    let mut kept = WideKept::default();
    let (here, up) = (Vec3::new(5.0, 0.0, 5.0), Vec3::Y);
    assert!(ask(&mut kept, here, up, SIZE, true), "nothing is there yet");
    assert!(!ask(&mut kept, here + Vec3::X * 1.5, up, SIZE, true), "a tram's way in one picture");
    assert!(ask(&mut kept, here + Vec3::X * 50.0, up, SIZE, true), "set down elsewhere");
    assert!(ask(&mut kept, here + Vec3::X * 50.0, Vec3::new(0.02, 1.0, 0.0).normalize(), SIZE, true), "the light comes from elsewhere");
    let here = here + Vec3::X * 50.0;
    assert!(ask(&mut kept, here, up, SIZE, true) && ask(&mut kept, here, up, (4096, 512, 128.0), true), "another level");
    kept.forget();
    assert!(ask(&mut kept, here, up, (4096, 512, 128.0), true), "a new atlas");
    assert!((0..5).all(|_| ask(&mut kept, here, up, SIZE, false)), "turn off all reuse");
    kept.off = true;
    assert!((0..5).all(|_| ask(&mut kept, here, up, SIZE, true)), "the red twin");
}

/// Its corner of the second layer holds no lamp's map, on every level that has a wide view.
/// Seen red 2027-01-01 with the lamps' slots in plain rows.
#[test]
fn no_lamps_map_lies_under_the_wide_view() {
    let mut looked = 0;
    for l in local_shadows::levels().iter().filter(|l| has_room(l.atlas, l.wide_tile) && l.kept_lights > 0) {
        looked += 1;
        let (x, y) = corner(l.atlas, l.wide_tile);
        for slot in 0..l.kept_lights as usize {
            for face in 0..6 {
                let (fx, fy, s) = kept_lamps::Fresh { slot, pos: Vec3::ZERO, reach: 1.0 }.tile(face, l.atlas);
                assert!(fx + s <= x || fy + s <= y, "{}: lamp {slot} face {face} at {fx}, {fy}", l.id);
            }
        }
    }
    assert!(looked > 0, "a level has both");
}
