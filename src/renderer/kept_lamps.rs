//! A SMALL SHADOW MAP KEPT FOR EVERY NEAR LAMP (2026-12-23, docs/design/local-light-shadows.md rung 2): a lamp's
//! light stops at walls, shut doors and furniture, however many lamps there are.
//!
//! Until then only the few lamps that matter most where you look had shadows (renderer/local_shadows.rs), and every
//! other one shone through the wall into the next room. Now the lamps nearest you, up to the level's `kept_lights`,
//! have a map too: a cube of six faces, 128 texels a side, in a slot of its own in the atlas's second layer.
//!
//! WHAT IS KEPT, AND HOW IT STAYS TRUE. The maps outlive the frame. Nothing watches for changes: every frame draws a
//! few of them again, first those that were never drawn, then those drawn longest ago (`kept_redraw`), so a door
//! that shuts is in every lamp's map within a fraction of a second. "Turn off all reuse" draws them all every frame.
//! People and other bodies are not in them: their shadow would step along a few times a second. They have theirs from
//! the lamps that matter most. Glass is not in them either: it lets the light through.
//!
//! The shader's side is `kept_light_visibility` (assets/shaders/pbr/00-bindings-vertex.wgsl), which works the face
//! and the depth out itself: two rows of the table a lamp, where a view takes seven.

use std::collections::HashMap;

use glam::{Mat4, Quat, Vec3};

use super::light::RoomLight;
use super::local_shadows::{cube_face_view, face_tan_half, shadow_reach, ShadowLevel, KIND_STRIDE, NEAR_M};

/// The code a kept map has in the table's lookup (`KIND_CUBE` and `KIND_SPOT` are the others).
pub const KIND_KEPT: u32 = 3;
/// A face's side, texels.
pub const FACE: u32 = 128;
/// The table's rows a lamp.
pub const LAMP_ROWS: usize = 2;
/// How many texels round a face its filter may read.
const MARGIN: f32 = 2.5;
/// A strip of light no longer than this is taken for its middle, metres. A longer one lights round a corner that its
/// middle does not see, so it has no map.
const STRIP_M: f32 = 3.0;
/// A lamp that has a map keeps it until another is this much nearer, metres.
const KEEP_M: f32 = 2.0;
/// Nothing past this has a map: how far the eye may stand outside a lamp's light, metres.
const FAR_M: f32 = 200.0;
/// New lamps drawn a frame, for each one drawn again.
const NEW_FOR_OLD: usize = 3;

/// A place to the centimetre.
type Key = (i32, i32, i32);

fn key(at: Vec3) -> Key {
    let q = |v: f32| (v * 100.0).round() as i32;
    (q(at.x), q(at.y), q(at.z))
}

/// How many lamps the second layer of an atlas this wide has room for: each three faces by two.
pub fn slots_in(atlas: u32) -> u32 {
    (atlas / (3 * FACE)) * (atlas / (2 * FACE))
}

/// Where a slot's first face lies in an atlas this wide, texels.
fn corner(slot: usize, atlas: u32) -> (u32, u32) {
    let across = (atlas / (3 * FACE)).max(1);
    (slot as u32 % across * 3 * FACE, slot as u32 / across * 2 * FACE)
}

/// Where a lamp's map is taken from: a strip's middle, None for one too long.
fn place(l: &RoomLight) -> Option<Vec3> {
    if l.intensity <= 0.0 || l.range <= 0.0 {
        return None;
    }
    if l.cos_outer < -1.5 {
        return (l.pos.distance(l.dir) <= STRIP_M).then(|| (l.pos + l.dir) * 0.5);
    }
    Some(l.pos)
}

/// A lamp whose map is drawn this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fresh {
    pub slot: usize,
    pub pos: Vec3,
    pub reach: f32,
}

impl Fresh {
    pub fn view(&self, face: usize) -> Mat4 {
        cube_face_view(self.pos, face, self.reach, FACE, MARGIN)
    }

    /// The face's place in the second layer: texel corner and side.
    pub fn tile(&self, face: usize, atlas: u32) -> (u32, u32, u32) {
        let (x, y) = corner(self.slot, atlas);
        (x + face as u32 % 3 * FACE, y + face as u32 / 3 * FACE, FACE)
    }

    /// The world's size of a texel for each metre from the lamp.
    pub fn texel_m() -> f32 {
        2.0 * face_tan_half(FACE, MARGIN) / FACE as f32
    }
}

#[derive(Debug, Clone, Copy)]
struct Kept {
    /// Where the lamp stands in the home: what it is known by.
    at: Vec3,
    /// Where that is in this frame's space, which may have moved since the map was drawn; the map moves along.
    pos: Vec3,
    /// How far its shadows went when it was drawn.
    reach: f32,
    /// The frame it was drawn in, 0 for never.
    drawn: u64,
}

/// A place that should have a map: one lamp, or some in the same place.
struct Place {
    at: Vec3,
    pos: Vec3,
    slot: Option<usize>,
}

#[derive(Default)]
pub struct KeptLamps {
    /// Showcase `kept_lamps` "0": no lamp keeps a map (the red twin: lamps shine through walls).
    pub off: bool,
    /// The home's turn and place in this frame's space (engine/frame_world_passes.rs sets it with the lamps). Off the
    /// ship that space moves with you, and a home that has not changed must not be drawn again for it.
    pub home: (Quat, Vec3),
    /// The turn the maps were drawn at: their faces look along the axes of the frame's space.
    turn: Quat,
    /// reuse: site: a map drawn in an earlier frame; each is drawn again in turn, and with reuse off all of them
    /// every frame.
    slots: Vec<Option<Kept>>,
    /// Each lamp of this frame that has a slot, and which.
    of_lamp: Vec<(usize, usize)>,
    frame: u64,
    clear: Option<wgpu::RenderPipeline>,
}

impl KeptLamps {
    /// The atlas is another: every map in it is gone.
    pub fn forget(&mut self) {
        self.slots.clear();
    }

    /// Which lamps have a map this frame, and which of them are drawn now.
    pub fn choose(&mut self, lights: &[RoomLight], eye: Vec3, level: &ShadowLevel, reuse: bool) -> Vec<Fresh> {
        let room = if self.off { 0 } else { level.kept_lights.min(slots_in(level.atlas)) as usize };
        let (turn, home) = self.home;
        if [Vec3::X, Vec3::Y].iter().any(|&v| (turn * v).distance(self.turn * v) > 2.0e-3) {
            self.forget();
            self.turn = turn;
        }
        self.slots.resize(room, None);
        self.of_lamp.clear();
        self.frame += 1;
        if room == 0 {
            return Vec::new();
        }

        // The nearest lamps, by how far the eye stands outside each one's light.
        let had: HashMap<Key, usize> = self.slots.iter().enumerate().filter_map(|(s, k)| Some((key(k.as_ref()?.at), s))).collect();
        let mut near: Vec<(f32, usize, Place)> = Vec::new();
        for (i, l) in lights.iter().enumerate() {
            let Some(pos) = place(l) else { continue };
            let gap = pos.distance(eye) - l.range;
            if gap > FAR_M {
                continue;
            }
            // The same lamp to the centimetre; a place on the edge between two is looked for.
            let at = turn.conjugate() * (pos - home);
            let slot = had.get(&key(at)).copied().or_else(|| self.slots.iter().position(|k| k.is_some_and(|k| k.at.distance_squared(at) < 1.0e-4)));
            near.push((if slot.is_some() { gap - KEEP_M } else { gap }, i, Place { at, pos, slot }));
        }
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut places: Vec<Place> = Vec::with_capacity(room);
        let mut taken: HashMap<Key, usize> = HashMap::with_capacity(room);
        for (_, lamp, p) in near {
            let k = key(p.slot.and_then(|s| self.slots[s]).map_or(p.at, |k| k.at));
            let n = match taken.get(&k) {
                Some(&n) => n,
                None if places.len() < room => {
                    taken.insert(k, places.len());
                    places.push(p);
                    places.len() - 1
                }
                None => continue,
            };
            self.of_lamp.push((lamp, n));
        }

        // Slots nobody wants any more go to the lamps without one.
        let mut wanted = vec![false; room];
        places.iter().filter_map(|p| p.slot).for_each(|s| wanted[s] = true);
        let mut free: Vec<usize> = (0..room).rev().filter(|&s| !wanted[s]).collect();
        free.iter().for_each(|&s| self.slots[s] = None);
        let mut turns: Vec<(u64, usize, usize)> = Vec::with_capacity(places.len());
        for (n, p) in places.iter_mut().enumerate() {
            let Some(s) = p.slot.or_else(|| free.pop()) else { continue };
            p.slot = Some(s);
            let k = self.slots[s].get_or_insert(Kept { at: p.at, pos: p.pos, reach: 0.0, drawn: 0 });
            k.pos = p.pos;
            turns.push((k.drawn, n, s));
        }
        for (_, n) in &mut self.of_lamp {
            *n = places[*n].slot.unwrap_or(0);
        }

        // Drawn now: the new ones, nearest first, then the ones drawn longest ago.
        turns.sort_unstable();
        let new = turns.iter().take_while(|t| t.0 == 0).count();
        let (mut new, mut old) = turns.split_at(new);
        if reuse {
            let again = level.kept_redraw as usize;
            new = &new[..new.len().min(again * NEW_FOR_OLD)];
            old = &old[..old.len().min(again)];
        }
        let mut fresh = Vec::with_capacity(new.len() + old.len());
        for &(_, _, slot) in new.iter().chain(old) {
            let reach = self.of_lamp.iter().filter(|(_, s)| *s == slot).map(|&(i, _)| shadow_reach(&lights[i], level.kept_least_lux)).fold(4.0 * NEAR_M, f32::max);
            if let Some(k) = &mut self.slots[slot] {
                (k.reach, k.drawn) = (reach, self.frame);
                fresh.push(Fresh { slot, pos: k.pos, reach });
            }
        }
        fresh
    }

    /// Each lamp of this frame that has a map to look itself up in: its number among the lights and its code.
    pub fn lookups(&self) -> impl Iterator<Item = (usize, u32)> + '_ {
        let drawn = |s: usize| self.slots[s].is_some_and(|k| k.drawn > 0);
        self.of_lamp.iter().filter(move |&&(_, s)| drawn(s)).map(|&(i, s)| (i, KIND_KEPT * KIND_STRIDE + s as u32 + 1))
    }

    /// The table's rows, the last slot first: the shader counts back from the first view's row, so slot 0 is the pair
    /// right before it. A lamp's two are (its place, how far its shadows go) and (its corner in the atlas, a face's
    /// side, as shares of the atlas; a texel's size for each metre from the lamp).
    pub fn rows(&self, atlas: u32) -> Vec<[f32; 4]> {
        let share = 1.0 / atlas.max(1) as f32;
        let used = self.slots.iter().rposition(|k| k.is_some_and(|k| k.drawn > 0)).map_or(0, |s| s + 1);
        let mut rows = Vec::with_capacity(used * LAMP_ROWS);
        for (slot, k) in self.slots[..used].iter().enumerate().rev() {
            let k = k.unwrap_or(Kept { at: Vec3::ZERO, pos: Vec3::ZERO, reach: 0.0, drawn: 0 });
            let (x, y) = corner(slot, atlas);
            rows.push([k.pos.x, k.pos.y, k.pos.z, k.reach]);
            rows.push([x as f32 * share, y as f32 * share, FACE as f32 * share, Fresh::texel_m()]);
        }
        rows
    }

    /// Makes what empties a face before it is drawn again (a pass can only empty a whole layer).
    pub fn ready(&mut self, device: &wgpu::Device) {
        self.clear.get_or_insert_with(|| clear_pipeline(device));
    }

    /// Empties the face the pass's viewport stands on. `ready` was called before the pass.
    pub fn empty_face(&self, pass: &mut wgpu::RenderPass<'_>) {
        if let Some(p) = &self.clear {
            pass.set_pipeline(p);
            pass.draw(0..3, 0..1);
        }
    }
}

/// A face with nothing in it: as far as can be, everywhere.
pub(super) const EMPTY_WGSL: &str = "@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 1.0, 1.0);
}
";

fn clear_pipeline(device: &wgpu::Device) -> wgpu::RenderPipeline {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("Empty Shadow Face"),
        source: wgpu::ShaderSource::Wgsl(EMPTY_WGSL.into()),
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("Empty Shadow Face"),
        layout: None,
        vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
        primitive: Default::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Always),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        fragment: None,
        multiview_mask: None,
        cache: None,
    })
}

#[cfg(all(test, feature = "native"))]
#[path = "kept_lamps_tests.rs"]
mod tests;
