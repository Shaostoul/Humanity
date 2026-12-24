//! THE SKINS OF GROWN BODIES (alien invasions rung 6b, step 5, 2026-12-23; docs/design/alien-invasions.md, section 10).
//!
//! What covers a body is one of its species' parts, and one can tell which from across a street, because it says what to strike
//! it with. Each is a file (`data/species/skins/`): patterns laid over each other, painted onto a picture of that body's own
//! (`laid`, `paint`), and for some of them shapes that stand off it, plates of horn and tufts of fur (`shapes`).
//!
//! It is done once for a species, beside the game, when its body has been grown.

pub mod cover;
pub mod laid;
pub mod look;
pub mod noise;
pub mod paint;
pub mod shapes;
pub mod shell;

use glam::Vec3;
use humanity_core::skin_data::SkinnedPrimitiveData;

use super::Grown;
use cover::Cover;
use look::SkinPlan;
use paint::Painted;

/// How wide and high the picture of a skin is for one seen from near, and for one further off; and how much larger the cells of that
/// one's mesh are (`grown::grow_with`).
pub const NEAR_PX: u32 = 1024;
pub const FAR_PX: u32 = 256;
pub const FAR: f32 = 2.0;

/// The pictures a dressed body is drawn with.
#[derive(Debug, Clone, Default)]
pub struct Dressed {
    pub skin: Painted,
    pub plate: Option<Painted>,
    pub shell: Option<Painted>,
}

/// The colour a part of a dressed body is drawn in, on one whose species has the colour `own`: its pictures say where it is lighter and
/// darker. None for what no skin says anything of.
pub fn colour_of(skin: &SkinPlan, part: &str, own: [f32; 3]) -> Option<[f32; 3]> {
    if part == "skin" {
        // The frame of a machine is the same whatever its plating is painted.
        return Some(if skin.shell.is_some() { [paint::BRIGHT; 3] } else { own.map(|c| c * paint::BRIGHT) });
    }
    if part == "plate" {
        return skin.plates.as_ref().map(|p| shapes::plate_colour(p, own));
    }
    if part == "shell" {
        return skin.shell.as_ref().map(|s| own.map(|c| c * s.light * paint::BRIGHT));
    }
    let (fur, (_, top)) = (skin.fur.as_ref()?, shapes::TUFTS.iter().find(|t| t.0 == part)?);
    Some((paint::between(skin, *top) * Vec3::from(own) * fur.light).to_array())
}

/// Give a grown body its skin: `body.model` gets its shapes and lies on the pictures that come back. `px`: how wide and high the skin's
/// picture is, a power of two. `one_in`: draw one tuft of so many, larger, for one seen from further off.
pub fn dress(body: &mut Grown, skin: &SkinPlan, code: u64, px: u32, one_in: u32) -> Dressed {
    let Some(i) = body.model.primitives.iter().position(|p| p.material == "skin") else { return Dressed::default() };
    let bare = &body.model.primitives[i];
    let triangles: Vec<[u32; 3]> = bare.indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect();
    let cover = Cover::of(body, &bare.vertices, &triangles);
    let points: Vec<Vec3> = bare.vertices.iter().map(|v| Vec3::from(v.position)).collect();
    let laid = laid::lay(&points, &triangles, px);
    let painted = paint::paint(skin, &cover, &laid, body.size_m, px, code);

    let mut more = Vec::new();
    if let Some(f) = &skin.fur {
        more.extend(shapes::tufts(f, body, &cover, &bare.vertices, one_in.max(1), code));
    }
    let plate = skin.plates.as_ref().filter(|_| !body.rows.is_empty()).map(|p| {
        more.push(shapes::plates(body));
        shapes::plate_picture(p, (px / 2).max(64), code)
    });
    let shell = skin.shell.as_ref().map(|s| shell::picture(s, (px / 2).max(128), code));
    let vertices = laid.of.iter().zip(&laid.at).map(|(i, at)| {
        let mut v = bare.vertices[*i as usize];
        v.uv = (*at / px as f32).to_array();
        v
    });
    let covered = SkinnedPrimitiveData { material: "skin".into(), vertices: vertices.collect(), indices: laid.triangles.into_iter().flatten().collect(), morphs: Vec::new() };
    body.model.primitives[i] = covered;
    body.model.primitives.extend(more);
    Dressed { skin: painted, plate, shell }
}

#[cfg(test)]
mod tests;
