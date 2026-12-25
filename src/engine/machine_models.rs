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
}
