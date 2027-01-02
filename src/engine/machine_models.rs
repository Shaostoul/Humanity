//! THE HOME'S MODEL FILES, read for one build of its machines' bodies
//! (`home_meshes::build_machine_bodies`): each file once, several at a time.
//!
//! WHY SEVERAL AT A TIME (2026-12-22, docs/design/blender-models.md). A model now draws with its own
//! metal, gloss and relief, so a file is up to three pictures to decode, not one, and each gets its
//! smaller copies. On one thread that would hold the first moment aboard about half a second longer.
//! Nothing here touches the GPU: reading is plain work, and the pictures and meshes are uploaded one
//! after another where they always were.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use crate::assets::{AssetManager, GltfCpuMesh};
use crate::engine::state::EngineState;
use crate::renderer::mesh::Mesh;
use crate::renderer::model_materials::{model_look, ModelLook};
use humanity_ship::machines::PlacedMachine;

/// One model file: its mesh as authored, and its materials, solid ones first, each with the run of
/// the mesh's index list it covers.
pub(crate) struct ReadModel {
    pub mesh: GltfCpuMesh,
    pub parts: Vec<ReadPart>,
}

/// One of a model's materials, its pictures ready for the GPU (None when it has none, or when they
/// were not asked for).
pub(crate) struct ReadPart {
    pub indices: Range<usize>,
    pub look: Option<ModelLook>,
    pub clear: bool,
}

/// Each of `placements` whose row names a finer model that is on this computer draws that one (`MachineDef::finer_model`, out of a
/// download of data/models/packs.ron). `types`: each one's row, by its id.
pub(crate) fn take_finer(state: &EngineState, types: &HashMap<String, String>, placements: &mut [PlacedMachine]) {
    let Some(rows) = state.gui_state.homes.home_machines.as_ref().map(|h| &h.catalog) else { return };
    for p in placements {
        let Some(row) = types.get(&p.id).and_then(|ty| rows.get(ty)) else { continue };
        if let Some(m) = row.finer_model.as_ref().filter(|m| state.asset_manager.resolve_model_path(m).is_file()) {
            p.model = Some(m.clone());
            p.model_yaw = row.finer_yaw;
        }
    }
}

/// What a model's `part`th material is kept under (`EngineState::machine_model_materials`): the
/// model's own path for the first, which nearly every model has alone.
pub(crate) fn part_key(path: &str, part: usize) -> String {
    if part == 0 { path.to_string() } else { format!("{path}#{part}") }
}

/// Give each model read its shared materials, made once: every instance of a model draws with the same. The one time a material's
/// pictures change is a change of Furniture detail level, and then they are REPLACED in place (`Renderer::set_model_material`): the
/// old size's textures are freed with their bind group, so Simple really gives the memory back.
pub(crate) fn keep_materials(state: &mut EngineState, read: &HashMap<String, Result<ReadModel, String>>, divisor: u32) {
    for (path, model) in read {
        for (i, part) in model.iter().flat_map(|m| m.parts.iter().enumerate()) {
            let Some(look) = &part.look else { continue };
            let key = part_key(path, i);
            let had = state.machine_model_materials.get(&key).map(|k| k.slot);
            let slot = gpu!(state).renderer.set_model_material(had, look);
            state.machine_model_materials.insert(key, ModelMaterial { slot, drawn_at: divisor, bytes: look.bytes() });
        }
    }
}

/// The triangles of one part of `cpu` as a mesh of their own; clear glass in panes, to be drawn in order
/// (renderer/see_through.rs).
pub(crate) fn part_mesh(device: &wgpu::Device, cpu: &GltfCpuMesh, part: &ReadPart) -> Mesh {
    let build = if part.clear { Mesh::see_through } else { Mesh::from_vertices };
    let part = &part.indices;
    if part.len() == cpu.indices.len() {
        return build(device, &cpu.vertices, &cpu.indices);
    }
    // Each part was appended whole (`parse_gltf_model`), so its vertices are one run too.
    let run = &cpu.indices[part.clone()];
    let (first, last) = run.iter().fold((u32::MAX, 0), |(lo, hi), &i| (lo.min(i), hi.max(i)));
    let own: Vec<u32> = run.iter().map(|i| i - first).collect();
    build(device, &cpu.vertices[first as usize..=last as usize], &own)
}

/// What two bodies have alike when one upload does for both. A length is its bits, so no two that differ at all count as one.
#[derive(PartialEq, Eq, Hash)]
enum BodyKey<'a> {
    /// A model file, fitted to a height and a turn.
    Model(&'a str, [u32; 2]),
    /// A body made here for a machine of this type: its shape and its size.
    Made(&'a str, &'a str, [u32; 3]),
}

/// THE BODIES ONE BUILD UPLOADS (2026-12-24): a body that stands in many places is uploaded once, and each machine gets a mesh on
/// the same buffers (`Mesh::clone`) in the slot of its own, which it may replace without touching the others. Eight town centres
/// hold the same eight hundred pieces, and uploading each of them eight times kept the whole ring from opening for minutes and
/// took 400 MB of video memory a centre. Made for one build and dropped with it.
#[derive(Default)]
pub(crate) struct Bodies<'a> {
    made: HashMap<BodyKey<'a>, Vec<Mesh>>,
    /// What the models' meshes take on the card.
    pub model_bytes: u64,
}

impl<'a> Bodies<'a> {
    /// The meshes of `model`, the file `path`, one a part, fitted to `height` metres after a turn of `yaw_deg`.
    pub fn of_model(&mut self, device: &wgpu::Device, path: &'a str, model: &ReadModel, height: f32, yaw_deg: f32) -> &[Mesh] {
        let bytes = &mut self.model_bytes;
        self.made.entry(BodyKey::Model(path, [height, yaw_deg].map(f32::to_bits))).or_insert_with(|| {
            let mut cpu = model.mesh.clone();
            cpu.fit_for_machine(height, yaw_deg);
            let parts: Vec<Mesh> = model.parts.iter().map(|part| part_mesh(device, &cpu, part)).collect();
            *bytes += parts.iter().map(|m| m.vertex_buffer.size() + m.index_buffer.size()).sum::<u64>();
            parts
        })
    }

    /// The body `make` makes for a machine of type `ty`, of this shape and size.
    pub fn of_shape(&mut self, ty: &'a str, shape: &'a str, size: (f32, f32, f32), make: impl FnOnce() -> Mesh) -> Mesh {
        let key = BodyKey::Made(ty, shape, [size.0, size.1, size.2].map(f32::to_bits));
        self.made.entry(key).or_insert_with(|| vec![make()])[0].clone()
    }
}

/// The material a model's instances share: its slot, the Furniture detail divisor it was drawn at and
/// what its pictures take in video memory.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ModelMaterial {
    pub slot: usize,
    pub drawn_at: u32,
    pub bytes: u64,
}

/// Read every model of `wanted` at the Furniture detail level's `divisor`. `kept`: the models whose
/// material stands from an earlier build, so their pictures are not read again.
pub(crate) fn read_models(
    assets: &AssetManager,
    wanted: &HashSet<&str>,
    kept: &HashSet<&str>,
    divisor: u32,
) -> HashMap<String, Result<ReadModel, String>> {
    let list: Vec<&str> = wanted.iter().copied().collect();
    let out = Mutex::new(HashMap::with_capacity(list.len()));
    let next = AtomicUsize::new(0);
    let work = || {
        while let Some(&path) = list.get(next.fetch_add(1, Ordering::Relaxed)) {
            let read = assets.parse_gltf_model(path, !kept.contains(path)).map(|(mesh, parts)| ReadModel {
                mesh,
                parts: parts.into_iter().map(|p| ReadPart { indices: p.indices, look: model_look(p.pictures, divisor), clear: p.clear }).collect(),
            });
            out.lock().unwrap_or_else(|e| e.into_inner()).insert(path.to_string(), read);
        }
    };
    // Up to six readers: past that the disk and the memory are the limit, and the person's other
    // programs keep their share.
    let readers = std::thread::available_parallelism().map_or(2, |n| n.get() / 2).clamp(1, 6).min(list.len().max(1));
    std::thread::scope(|s| {
        for _ in 1..readers {
            s.spawn(work);
        }
        work();
    });
    out.into_inner().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assets() -> AssetManager {
        AssetManager::new(std::path::PathBuf::from(env!("HUMANITY_REPO_ROOT")).join("data"))
    }

    /// Every model asked for comes back, a missing one as its error; the washer with its own surface,
    /// a palette model plain, and a kept one without its pictures.
    #[test]
    fn every_model_is_read_once_with_the_pictures_it_carries() {
        let washer = "assets/models/machines/washer/washer.glb";
        let bed = "assets/models/furniture/kitchenfridge/kitchenfridge.gltf";
        let gone = "assets/models/machines/none/none.glb";
        let wanted = HashSet::from([washer, bed, gone]);
        let read = read_models(&assets(), &wanted, &HashSet::new(), 1);
        assert_eq!(read.len(), 3);
        assert!(read[gone].is_err());
        let look = |r: &HashMap<String, Result<ReadModel, String>>, m: &str| r[m].as_ref().unwrap().parts[0].look.clone();
        let Some(ModelLook::Surfaced { base: whole, .. }) = look(&read, washer) else { panic!("the washer has a surface of its own") };
        assert!(matches!(look(&read, bed), Some(ModelLook::Plain(_))), "the pack's palette model stays plain");
        let half = read_models(&assets(), &wanted, &HashSet::from([bed]), 2);
        assert!(look(&half, bed).is_none(), "a kept material's pictures are not read again");
        let Some(ModelLook::Surfaced { base: simple, .. }) = look(&half, washer) else { panic!("still its own") };
        assert_eq!((whole.w / 2, whole.h / 2), (simple.w, simple.h), "Simple halves a model's pictures");
        assert_eq!((part_key(bed, 0), part_key(bed, 2)), (bed.to_string(), format!("{bed}#2")));
    }

    /// A BODY THAT STANDS IN MANY PLACES IS ON THE CARD ONCE: the same model at the same height and turn, and the same shape
    /// at the same size, are the same buffers and count once; another height, turn, size or type of machine is a body of its own.
    #[test]
    fn a_body_that_stands_in_many_places_is_uploaded_once() {
        let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("machine bodies test")) else { return };
        let washer = "assets/models/machines/washer/washer.glb";
        let read = read_models(&assets(), &HashSet::from([washer]), &HashSet::new(), 0);
        let model = read[washer].as_ref().expect("the washer reads");
        let mut bodies = Bodies::default();
        let one = bodies.of_model(&gpu.device, washer, model, 0.85, 0.0).to_vec();
        let once = bodies.model_bytes;
        assert!(once > 0 && one.len() == model.parts.len());
        for _ in 0..7 {
            let next = bodies.of_model(&gpu.device, washer, model, 0.85, 0.0);
            assert!(next.iter().zip(&one).all(|(a, b)| a.vertex_buffer == b.vertex_buffer && a.index_buffer == b.index_buffer));
        }
        assert_eq!(bodies.model_bytes, once, "eight washers are uploaded once");
        for (height, yaw) in [(0.9, 0.0), (0.85, 90.0)] {
            assert!(bodies.of_model(&gpu.device, washer, model, height, yaw)[0].vertex_buffer != one[0].vertex_buffer);
        }
        let made = std::cell::Cell::new(0);
        let mut of = |ty: &'static str, size| {
            bodies.of_shape(ty, "box", size, || {
                made.set(made.get() + 1);
                Mesh::cylinder(&gpu.device, 0.5, 1.0, 8)
            })
        };
        let (a, b) = (of("chest", (1.0, 1.0, 1.0)), of("chest", (1.0, 1.0, 1.0)));
        assert!(a.vertex_buffer == b.vertex_buffer && made.get() == 1);
        of("chest", (1.0, 1.0, 1.5));
        of("rack", (1.0, 1.0, 1.0));
        assert_eq!(made.get(), 3, "another size and another type of machine are bodies of their own");
    }
}
