//! LANDMARKS, DRAWN (2026-12-26, docs/design/landmarks.md): each of `data/landmarks` stands on its planet from `SHOW_M` on, made on a
//! worker the first time you come that near. The map's own roads there are left out of their district (`clear`).

use std::collections::BTreeMap;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::Arc;

use glam::DVec3;
use humanity_ship::ship_looks::ShipLooks;
use humanity_terrain::house_mesh::HouseMesh;
use humanity_terrain::landmarks::{self, Bridge, Of, LANDMARKS_DIR};
use humanity_terrain::osm_region::OsmRegion;

use crate::engine::map_houses::{painted, stand, View};
use crate::renderer::mesh::Mesh;
use crate::renderer::{RenderObject, Renderer};

/// How near you come before one is made and drawn, and how far you go before it is given back, metres.
const SHOW_M: f64 = 30_000.0;
const KEEP_M: f64 = 45_000.0;
/// How near its line you are when its rails, joints and bollards are drawn, metres: farther off they are finer than a pixel.
const FINE_M: f64 = 700.0;

/// One that stands: which, the point its meshes are offsets from, and (mesh, material).
struct Standing {
    which: usize,
    anchor: DVec3,
    meshes: Vec<(usize, usize)>,
    /// Which of them is drawn only near by.
    fine: Option<usize>,
}

type Made = (DVec3, BTreeMap<Of, HouseMesh>);

/// The landmarks' state (`MapMeshState::landmarks`).
#[derive(Default)]
pub(crate) struct Landmarks {
    /// reuse: site: the files, read when the first district is made and again when one is saved.
    all: Option<Arc<Vec<Bridge>>>,
    looks: Option<ShipLooks>,
    /// A material for each look and colour. They stay: the renderer only appends.
    materials: BTreeMap<(String, (u8, u8, u8)), usize>,
    /// reuse: site: those that stand; with the switch off each is made again in turn.
    standing: Vec<Standing>,
    coming: Option<(usize, Receiver<Made>)>,
    stale: bool,
}

impl Landmarks {
    pub(crate) fn all(&mut self) -> Arc<Vec<Bridge>> {
        self.all.get_or_insert_with(|| Arc::new(landmarks::load(&humanity_core::storage::data_dir()))).clone()
    }

    /// A file of `data/landmarks` changed: all are read and made again.
    pub(crate) fn reread(&mut self) {
        let (standing, materials) = (std::mem::take(&mut self.standing), std::mem::take(&mut self.materials));
        *self = Landmarks { standing, materials, stale: true, ..Default::default() };
    }

    /// Whether `file`, a changed data file, is one of theirs.
    pub(crate) fn reads(file: &str) -> bool {
        file.replace('\\', "/").contains(&format!("{LANDMARKS_DIR}/"))
    }
}

/// Take what the landmarks stand in place of out of a district.
pub(crate) fn clear(all: &[Bridge], region: &mut OsmRegion) {
    all.iter().for_each(|b| b.clear(region));
}

/// Once a frame. `sea_r`: how far the planet's water lies from its centre.
pub(crate) fn tick(l: &mut Landmarks, free: &mut Vec<usize>, sea_r: f64, r: &mut Renderer, out: &mut Vec<RenderObject>, v: &View) {
    let all = l.all();
    let off = |i: usize| all.get(i).map_or(f64::MAX, |b| (b.middle() * sea_r - v.cam_local).length());
    match l.coming.as_ref().map(|c| c.1.try_recv()) {
        Some(Ok((anchor, made))) => {
            let which = l.coming.take().map_or(0, |c| c.0);
            take_down(l, free, r, |s| s.which == which);
            if l.looks.is_none() {
                l.looks = ShipLooks::load(&humanity_core::storage::data_dir()).map_err(|e| log::warn!("[Landmarks] {e}")).ok();
            }
            if let (Some(b), Some(looks)) = (all.get(which), &l.looks) {
                let (mut meshes, mut fine) = (Vec::new(), None);
                for (of, m) in &made {
                    let s = b.surfaces.of(*of);
                    let mesh = stand(r, free, m);
                    let material = *l.materials.entry((s.look.clone(), s.colour)).or_insert_with(|| painted(r, looks, &s.look, s.colour));
                    if *of == Of::Fittings {
                        fine = Some(meshes.len());
                    }
                    meshes.push((mesh, material));
                }
                log::info!("[Landmarks] {} stands", b.name);
                l.standing.push(Standing { which, anchor, meshes, fine });
            }
        }
        Some(Err(TryRecvError::Disconnected)) => l.coming = None,
        _ => {}
    }
    let stale = std::mem::take(&mut l.stale);
    take_down(l, free, r, |s| stale || off(s.which) > KEEP_M);
    if l.coming.is_none() {
        let near = (0..all.len()).find(|i| off(*i) < SHOW_M && !l.standing.iter().any(|s| s.which == *i));
        let again = || l.standing.first().filter(|_| !humanity_core::reuse::enabled()).map(|s| s.which);
        if let Some(which) = near.or_else(again) {
            let (tx, rx) = std::sync::mpsc::channel();
            let all = all.clone();
            std::thread::spawn(move || {
                let _ = tx.send(all[which].mesh(sea_r));
            });
            l.coming = Some((which, rx));
        }
    }
    for s in &l.standing {
        let position = (v.render_off + v.rot * s.anchor).as_vec3();
        let object = |&(mesh, material): &(usize, usize)| RenderObject { position, rotation: v.rotation, scale: glam::Vec3::ONE, mesh, material, fade: 0.0 };
        let near = all.get(s.which).is_some_and(|b| b.line(sea_r).off(v.cam_local) < FINE_M);
        out.extend(s.meshes.iter().enumerate().filter(|m| near || s.fine != Some(m.0)).map(|m| object(m.1)));
    }
}

fn take_down(l: &mut Landmarks, free: &mut Vec<usize>, r: &mut Renderer, which: impl Fn(&Standing) -> bool) {
    let (gone, stay): (Vec<Standing>, Vec<Standing>) = std::mem::take(&mut l.standing).into_iter().partition(|s| which(s));
    l.standing = stay;
    for (mesh, _) in gone.into_iter().flat_map(|s| s.meshes) {
        r.replace_mesh(mesh, Mesh::placeholder(&r.device));
        free.push(mesh);
    }
}

#[cfg(test)]
#[path = "landmarks_tests.rs"]
mod tests;
