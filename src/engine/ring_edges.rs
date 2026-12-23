//! THE EDGES OF THE FLAT PLACES ON THE RING'S DECK, drawn (ship generator rung 3, 2026-12-22,
//! docs/design/ship-generator.md section 9): the walls that hold plots, streets and halls up over the
//! curved deck, and the lawn of the verges between them. The geometry is `humanity_ship::edge_walls`;
//! this keeps its two meshes and puts them in the home's draw list, where the places themselves are.
//!
//! COST: two draws, a few thousand triangles; made again only when a place moves (compared once a
//! second, beside the zone view's own check).

use glam::{DVec3, Quat, Vec3};
use humanity_ship::edge_walls::{flats, walls, Deck, Flat};
use humanity_ship::ship_structure::ShipStructure;

use crate::renderer::mesh::Mesh;
use crate::renderer::{RenderObject, Renderer};

/// The looks of the walls and of the verge (data/ship/looks.ron): the streets' concrete, and a lawn.
pub(crate) const LOOKS: [&str; 2] = ["paving", "mown_lawn"];

/// The meshes, and what they were made from (`ZoneViewState::edges`).
#[derive(Default)]
pub(crate) struct RingEdges {
    // reuse: site: the walls under the flat places' edges, tagged with every place and the deck they
    // were made for; with the switch off they are made again on every check (once a second).
    made: Option<(Vec<Flat>, Deck)>,
    /// Slots of the two meshes, kept for the next ones, and whether each has anything to draw.
    slots: [Option<(usize, bool)>; 2],
    anchor: DVec3,
    pub bytes: u64,
}

impl RingEdges {
    /// Make the walls for the places of `ship` on `deck`, unless they are those of last time.
    pub fn check(&mut self, renderer: &mut Renderer, ship: &ShipStructure, deck: Deck) {
        let want = (flats(ship), deck);
        if self.made.as_ref() == Some(&want) && humanity_core::reuse::enabled() {
            return;
        }
        self.anchor = want.0.first().map_or(DVec3::ZERO, |f| DVec3::new(f.x[0], f.y, f.z[0]));
        let (wall, lawn) = walls(&want.0, deck, self.anchor);
        self.bytes = 0;
        for (slot, (v, i)) in self.slots.iter_mut().zip([wall, lawn]) {
            if i.is_empty() {
                *slot = slot.map(|(m, _)| (m, false));
                continue;
            }
            self.bytes += (std::mem::size_of_val(&v[..]) + std::mem::size_of_val(&i[..])) as u64;
            let mesh = Mesh::from_vertices(&renderer.device, &v, &i);
            *slot = Some(match *slot {
                Some((m, _)) => {
                    renderer.replace_mesh(m, mesh);
                    (m, true)
                }
                None => (renderer.add_mesh(mesh), true),
            });
        }
        self.made = Some(want);
    }

    /// Put them in `objects` (the home's draw list, ship frame), in `materials`, one for each of `LOOKS`.
    pub fn push(&self, objects: &mut Vec<RenderObject>, materials: [usize; 2]) {
        let at = self.anchor;
        for (slot, material) in self.slots.iter().zip(materials) {
            if let Some((mesh, true)) = *slot {
                objects.push(RenderObject { fade: 0.0, position: Vec3::new(at.x as f32, at.y as f32, at.z as f32), rotation: Quat::IDENTITY, scale: Vec3::ONE, mesh, material });
            }
        }
    }
}
