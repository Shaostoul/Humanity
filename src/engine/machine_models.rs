//! THE HOME'S MODEL FILES, read for one build of its machines' bodies
//! (`home_meshes::build_machine_bodies`): each file once, several at a time.
//!
//! WHY SEVERAL AT A TIME (2026-12-22, docs/design/blender-models.md). A model now draws with its own
//! metal, gloss and relief, so a file is up to three pictures to decode, not one, and each gets its
//! smaller copies. On one thread that would hold the first moment aboard about half a second longer.
//! Nothing here touches the GPU: reading is plain work, and the pictures and meshes are uploaded one
//! after another where they always were.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use crate::assets::{AssetManager, GltfCpuMesh};
use crate::renderer::model_materials::{model_look, ModelLook, Picture};

/// One model file: its mesh as authored, and its pictures ready for the GPU (None when it has none,
/// or when they were not asked for).
pub(crate) struct ReadModel {
    pub mesh: GltfCpuMesh,
    pub look: Option<ModelLook>,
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
            let read = assets.parse_gltf_model(path, !kept.contains(path)).map(|(mesh, mut pictures)| {
                if pictures.surface.is_none() {
                    // A plain colour is shrunk as it always was (a palette's cells stay whole).
                    pictures.base = pictures.base.map(|p| {
                        let (rgba, w, h) = crate::gui::furniture_detail::shrink_rgba(p.rgba, p.w, p.h, divisor);
                        Picture { rgba, w, h }
                    });
                }
                ReadModel { mesh, look: model_look(pictures, divisor) }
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
        assert!(matches!(read[washer].as_ref().unwrap().look, Some(ModelLook::Surfaced { .. })));
        assert!(matches!(read[bed].as_ref().unwrap().look, Some(ModelLook::Plain(_))), "the pack's palette model stays as it was");
        let half = read_models(&assets(), &wanted, &HashSet::from([washer]), 2);
        assert!(half[washer].as_ref().unwrap().look.is_none(), "a kept material's pictures are not read again");
        let (Some(ModelLook::Plain(a)), Some(ModelLook::Plain(b))) = (&read[bed].as_ref().unwrap().look, &half[bed].as_ref().unwrap().look) else { panic!("plain at both") };
        assert_eq!((a.w / 2, a.h / 2), (b.w, b.h), "Simple halves a plain colour");
    }
}
