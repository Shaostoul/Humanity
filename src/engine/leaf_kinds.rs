//! THE LEAVES' PICTURES, FROM THEIR NUMBERS TO THE CARD (2026-12-25). Each row of `leaf_shapes` in data/plants_visual.ron is worked
//! out once into a small picture of how thick that leaf is and how its face rises (crates/humanity-terrain/src/leaf_shape.rs `picture`),
//! and all of them go to the materials that draw plants (renderer/leaf_pictures.rs), by which the light that comes through a leaf finds
//! its ribs. The pictures' order is that of the names, which is the number a leaf's corner says (`LeafSpot::kind`).
//!
//! They are worked out on a thread of their own, some tenths of a second for all; until they are there a leaf is lit as if it were as
//! thick everywhere.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use humanity_terrain::leaf_shape::{LeafDot, LeafShape};

use crate::engine::state::EngineState;
use crate::renderer::leaf_pictures::{Dot, Picture, PX};

/// How long after the last ones they are made again with reuse switched off.
const AGAIN: Duration = Duration::from_secs(2);

/// reuse: site: the leaves' pictures on the card: made again when a row of `leaf_shapes` changed or another material draws plants, and
/// every two seconds with the switch off.
#[derive(Default)]
struct Kinds {
    /// What the pictures there, or those being made, are of, and which materials have them.
    of: Option<(BTreeMap<String, LeafShape>, Vec<usize>)>,
    coming: Option<mpsc::Receiver<Vec<Picture>>>,
    given: Option<Instant>,
}

thread_local! {
    static KINDS: RefCell<Kinds> = RefCell::new(Kinds::default());
}

/// Every kind's picture, kind 1 first.
fn pictures(shapes: &BTreeMap<String, LeafShape>) -> Vec<Picture> {
    let dot = |d: LeafDot| Dot { thick: d.thick, high: d.high, inside: d.inside };
    shapes.values().map(|s| s.picture(PX).into_iter().map(dot).collect()).collect()
}

/// Hands over the pictures that are made and starts on those that are wanted.
pub(crate) fn prepare(state: &mut EngineState) {
    let Some((visuals, _)) = state.garden_draw.plants.picture_inputs() else { return };
    let mut materials: Vec<usize> = state.garden_draw.plants.materials().chain(crate::engine::lawns::materials()).collect();
    materials.sort_unstable();
    KINDS.with(|k| {
        let mut k = k.borrow_mut();
        if let Some(coming) = &k.coming {
            match coming.try_recv() {
                Ok(made) => {
                    let of = k.of.as_ref().map_or(&[][..], |o| &o.1[..]);
                    gpu!(state).renderer.give_leaf_pictures(of, &made);
                    k.given = Some(Instant::now());
                }
                Err(mpsc::TryRecvError::Empty) => return,
                Err(mpsc::TryRecvError::Disconnected) => log::warn!("the leaves' pictures were not made"),
            }
            k.coming = None;
        }
        let same = k.of.as_ref().is_some_and(|(shapes, on)| *shapes == visuals.leaf_shapes && *on == materials);
        let again = !humanity_core::reuse::enabled() && k.given.is_some_and(|t| t.elapsed() > AGAIN);
        if materials.is_empty() || (same && !again) {
            return;
        }
        let shapes = visuals.leaf_shapes.clone();
        k.of = Some((shapes.clone(), materials));
        let (tell, coming) = mpsc::channel();
        match std::thread::Builder::new().name("leaf-pictures".into()).spawn(move || tell.send(pictures(&shapes))) {
            Ok(_) => k.coming = Some(coming),
            Err(e) => log::warn!("the leaves' pictures wait: no thread for them ({e})"),
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_terrain::plant_mesh::PlantVisualRegistry;

    /// WHAT A CORNER SAYS IS WHAT ITS PICTURE IS OF: the number a plant's leaves have is the place of their shape's picture, from 1; and
    /// each picture has the size the renderer lays side by side.
    #[test]
    fn a_leaf_s_number_is_its_picture_s_place() {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/plants_visual.ron");
        let all = PlantVisualRegistry::from_ron(&std::fs::read_to_string(path).expect("data/plants_visual.ron")).expect("it parses");
        let made = pictures(&all.leaf_shapes);
        assert!(made.iter().all(|p| p.len() == PX * PX));
        for (id, crop) in &all.crops {
            for leaves in &crop.leaves {
                let Some(shaped) = &leaves.shaped else { continue };
                let shape = &all.leaf_shapes[leaves.shape.as_ref().expect("its name")];
                let (is, want) = (&made[shaped.kind as usize - 1], shape.picture(PX));
                assert!(is.iter().zip(&want).all(|(a, b)| (a.thick, a.high, a.inside) == (b.thick, b.high, b.inside)), "{id}'s leaves have another's picture");
            }
        }
        let s = crate::renderer::leaf_pictures::sheet(&made);
        assert_eq!(s.levels[0].len(), (s.width * s.height * 4) as usize);
    }
}
