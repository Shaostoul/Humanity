//! LAMPS TO TRY (2026-12-25, docs/design/lighting.md "Trying a lamp"): lamps set in a running game by the rigs, to see what one would
//! look like and cost before anybody builds it. The dev verb `{"try_lamps":"x,y,z,lumens,reach,r,g,b;..."}` puts them at places of the ship, in
//! metres, the colour linear; with `,down` after the colour one is shaded, all its light below it, as a garden's low lights are. One that is
//! put where a lamp hangs takes its place. `"0"` takes them all away.

use glam::Vec3;

use crate::renderer::light::RoomLight;

/// A lamp this near a tried one is the one it takes the place of, metres.
const SAME_PLACE_M: f32 = 0.3;
/// How far to the side a shaded lamp's light goes, degrees from straight down: in full, and at all.
const DOWN_DEG: (f32, f32) = (60.0, 85.0);

/// The lamps `text` says, or what is wrong with it.
pub(crate) fn read(text: &str) -> Result<Vec<RoomLight>, String> {
    let rows = text.split(';').map(str::trim).filter(|r| !r.is_empty() && *r != "0");
    rows.map(|row| {
        let wrong = || format!("\"{row}\" is not x,y,z,lumens,reach,r,g,b, or that and ,down");
        let (numbers, down) = row.strip_suffix(",down").map_or((row, false), |n| (n, true));
        let numbers: Vec<f32> = numbers.split(',').map(|n| n.trim().parse().ok().filter(|n: &f32| n.is_finite())).collect::<Option<_>>().ok_or_else(wrong)?;
        let &[x, y, z, lumens, reach, r, g, b] = numbers.as_slice() else { return Err(wrong()) };
        if lumens < 0.0 || reach <= 0.0 || [r, g, b].iter().any(|c| !(0.0..=1.0).contains(c)) {
            return Err(wrong());
        }
        let (at, color) = (Vec3::new(x, y, z), [r, g, b]);
        Ok(if down {
            let candela = lumens / crate::renderer::light::beam_solid_angle(DOWN_DEG.0, DOWN_DEG.1);
            RoomLight::spot(at, color, crate::renderer::light::units(candela, color), reach, Vec3::NEG_Y, DOWN_DEG.0, DOWN_DEG.1)
        } else {
            RoomLight::lamp(at, color, lumens, reach)
        })
    })
    .collect()
}

/// Put `tried` among the ship's own lamps.
pub(crate) fn put_among(lights: &mut Vec<RoomLight>, tried: &[RoomLight]) {
    if !tried.is_empty() {
        lights.retain(|l| tried.iter().all(|t| t.pos.distance(l.pos) > SAME_PLACE_M));
        lights.extend_from_slice(tried);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::renderer::light::LUX_PER_UNIT;

    /// A tried lamp is where the text says and as bright, and takes the place of the one that hangs there alone.
    #[test]
    fn a_tried_lamp_takes_a_lamps_place() {
        let hangs = |x: f32| RoomLight::lamp(Vec3::new(x, 2.4, 29.0), [1.0, 0.85, 0.6], 900.0, 4.0);
        let mut lights = vec![hangs(3.0), hangs(24.0)];
        let tried = read("3,2.4,29,900,10,1,0.415,0.099; 6,0.7,30,300,7,1,0.415,0.099,down").expect("two lamps");
        put_among(&mut lights, &tried);
        let at: Vec<(f32, f32)> = lights.iter().map(|l| (l.pos.x, l.range)).collect();
        assert_eq!(at, [(24.0, 4.0), (3.0, 10.0), (6.0, 7.0)]);
        // Shaded, it sends its lumens into less than half of all the ways there are.
        let candela = |l: &RoomLight| l.intensity * LUX_PER_UNIT * crate::renderer::light::luminance(l.color);
        assert!((candela(&lights[1]) - 900.0 / (4.0 * std::f32::consts::PI)).abs() < 0.1, "{}", candela(&lights[1]));
        assert!((50.0..100.0).contains(&candela(&lights[2])), "{}", candela(&lights[2]));
        assert_eq!(lights[2].dir, Vec3::NEG_Y);
        put_among(&mut lights, &read("0").expect("none"));
        assert_eq!(lights.len(), 3, "none to try changes nothing");
    }

    /// What is not a lamp says which one is wrong, and nothing is changed.
    #[test]
    fn what_is_no_lamp_is_said() {
        for wrong in ["3,2.4,29", "3,2.4,29,900,0,1,1,1", "3,2.4,29,900,10,1,1,2", "a,2.4,29,900,10,1,1,1", "1,1,1,900,10,1,1,1; 2"] {
            let said = read(wrong).expect_err(wrong);
            assert!(said.contains("is not x,y,z"), "{said}");
        }
    }
}
