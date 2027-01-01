//! A SMALL SHADOW MAP KEPT FOR EVERY NEAR LAMP (2026-12-23, docs/design/local-light-shadows.md rung 2): a lamp's
//! light stops at walls, shut doors and furniture, however many lamps there are.
//!
//! Until then only the few lamps that matter most where you look had shadows (renderer/local_shadows.rs), and every
//! other one shone through the wall into the next room. Now the lamps nearest you, up to the level's `kept_lights`,
//! have a map too: a cube of six faces, 128 texels a side, in a slot of its own in the atlas's second layer.
//!
//! WHAT IS KEPT, AND HOW IT STAYS TRUE. The maps outlive the frame. Nothing has to say that it moved: every frame looks
//! at what stands round some of the lamps (four times `kept_redraw`) and draws again those maps whose surroundings are no
//! longer what they were when they were drawn ([`Round`]), so a door that shuts is in every lamp's map within ten frames. The one
//! drawn longest ago is drawn again whatever its surroundings say. "Turn off all reuse" draws them all every frame. (Until
//! 2026-12-25 four were drawn again each frame in turn, changed or not: 2.0 to 2.7 ms of the card's time in every view measured, and
//! 40 frames for a door.)
//! People and other bodies are not in them: their shadow would step along a few times a second. They have theirs from
//! the lamps that matter most. Glass is not in them either: it lets the light through.
//!
//! The shader's side is `kept_light_visibility` (assets/shaders/pbr/00-bindings-vertex.wgsl), which works the face
//! and the depth out itself: two rows of the table a lamp, where a view takes seven.

use std::collections::HashMap;

use glam::{Mat4, Quat, Vec3};

use super::light::RoomLight;
use super::local_shadows::{big_enough, cube_face_view, face_tan_half, shadow_reach, ShadowLevel, KIND_STRIDE, NEAR_M};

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
/// Lamps whose surroundings are looked at a frame, for each one that may be drawn again.
const LOOKS: usize = 4;
/// Surroundings that differ by less than this are the same ones, metres: numbers off the ship, whose space moves with you, are
/// that rough.
const SAME_M: f64 = 0.02;
/// A point of every thing's own, off its middle and off its axes, so that it is elsewhere when the thing has turned.
pub const ODD: Vec3 = Vec3::new(0.31, 0.23, 0.17);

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

/// How many of them stay clear of the layer's last corner, a quarter of it either way, where the Sun's wide view may lie
/// (renderer/wide_kept.rs): the first so many.
pub fn slots_beside_the_wide_view(atlas: u32) -> u32 {
    let (w, h) = (3 * FACE, 2 * FACE);
    let free = atlas - atlas / 4;
    free / h * (atlas / w) + (atlas / h - free / h) * (free / w)
}

/// Where a slot's first face lies in an atlas this wide, texels: the rows over that corner, then what is beside it, then the corner.
fn corner(slot: usize, atlas: u32) -> (u32, u32) {
    let (w, h) = (3 * FACE, 2 * FACE);
    let (slot, across, free) = (slot as u32, (atlas / w).max(1), atlas - atlas / 4);
    let (over, beside) = (free / h, free / w);
    if slot < over * across {
        return (slot % across * w, slot / across * h);
    }
    let k = slot - over * across;
    let down = atlas / h - over;
    if k < down * beside {
        return (k % beside * w, (over + k / beside) * h);
    }
    let (k, left) = (k - down * beside, (across - beside).max(1));
    ((beside + k % left) * w, (over + k / left) * h)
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

/// Something that could cast into a kept map.
#[derive(Debug, Clone, Copy)]
pub struct Thing {
    /// Its mesh's serial: another number for another shape, also under the same id.
    pub shape: u64,
    pub centre: Vec3,
    pub radius: f32,
    pub turn: Quat,
    pub scale: Vec3,
}

/// WHAT STANDS ROUND A LAMP, as far as its map can tell: which shapes, and where they stand from the lamp. Four sums, so the
/// order they come in does not matter: of their places, each weighed by its shape, and of how far off they are squared, which
/// tells when two like doors slide apart.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Round {
    shapes: u64,
    places: [f64; 4],
}

impl Round {
    fn add(&mut self, shape: u64, from_lamp: Vec3, reach: f32) {
        // Splitmix64's last steps: numbers that follow each other become unlike.
        let mut h = shape.wrapping_add(0x9e37_79b9_7f4a_7c15);
        h = (h ^ (h >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        h = (h ^ (h >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        h ^= h >> 31;
        self.shapes = self.shapes.wrapping_add(h);
        let (weight, p) = (1.0 + (h & 0xffff) as f64 / 65536.0, from_lamp.as_dvec3());
        for (sum, v) in self.places.iter_mut().zip([p.x, p.y, p.z, p.length_squared() / f64::from(reach.max(1.0))]) {
            *sum += weight * v;
        }
    }

    fn same(&self, other: &Self) -> bool {
        self.shapes == other.shapes && self.places.iter().zip(other.places).all(|(a, b)| (a - b).abs() < SAME_M)
    }
}

/// What stands round each lamp asked about (its place and how far its shadows go), by the rules a map of it is drawn by: within
/// its reach, and at least a texel large from there.
pub fn rounds(asked: &[(Vec3, f32)], things: impl Iterator<Item = Thing>) -> Vec<Round> {
    let (mut out, texel) = (vec![Round::default(); asked.len()], Fresh::texel_m());
    for t in things {
        let place = t.centre + t.turn * (t.scale * ODD);
        for (round, &(lamp, reach)) in out.iter_mut().zip(asked) {
            if (!t.radius.is_finite() || t.centre.distance_squared(lamp) < (reach + t.radius) * (reach + t.radius)) && big_enough(t.centre, t.radius, lamp, texel, false) {
                round.add(t.shape, place - lamp, reach);
            }
        }
    }
    out
}

#[derive(Debug, Clone, Copy, Default)]
struct Kept {
    /// Where the lamp stands in the home: what it is known by.
    at: Vec3,
    /// Where that is in this frame's space, which may have moved since the map was drawn; the map moves along.
    pos: Vec3,
    /// How far its shadows went when it was drawn.
    reach: f32,
    /// The frame it was drawn in, 0 for never.
    drawn: u64,
    /// What stood round it then, None where nobody looked.
    round: Option<Round>,
    /// The frame its surroundings were last looked at in, and whether they were others than those.
    looked: u64,
    changed: bool,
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
    /// Showcase `kept_lamps` "turn": maps are drawn again in turn, changed or not, as until 2026-12-25.
    pub in_turn: bool,
    /// The home's turn and place in this frame's space (engine/frame_world_passes.rs sets it with the lamps). Off the
    /// ship that space moves with you, and a home that has not changed must not be drawn again for it.
    pub home: (Quat, Vec3),
    /// The turn the maps were drawn at: their faces look along the axes of the frame's space.
    turn: Quat,
    /// reuse: site: a map drawn in an earlier frame; it is drawn again when what stands round its lamp is no longer what it was,
    /// and each in turn besides; with reuse off all of them every frame.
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

    /// Which lamps have a map this frame, and which of them are drawn now. `look` says what stands round some places ([`rounds`]).
    pub fn choose(&mut self, lights: &[RoomLight], eye: Vec3, level: &ShadowLevel, reuse: bool, look: impl FnOnce(&[(Vec3, f32)]) -> Vec<Round>) -> Vec<Fresh> {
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
            let k = self.slots[s].get_or_insert(Kept { at: p.at, pos: p.pos, ..Default::default() });
            k.pos = p.pos;
            turns.push((k.drawn, n, s));
        }
        for (_, n) in &mut self.of_lamp {
            *n = places[*n].slot.unwrap_or(0);
        }

        // Drawn now: the new ones, nearest first, then the one drawn longest ago and those whose surroundings changed.
        turns.sort_unstable();
        let new = turns.iter().take_while(|t| t.0 == 0).count();
        let order: Vec<usize> = turns.iter().map(|t| t.2).collect();
        let (new, old) = order.split_at(new);
        let again = level.kept_redraw as usize;
        let mut draw = new[..if reuse { new.len().min(again * NEW_FOR_OLD) } else { new.len() }].to_vec();
        let fresh_ones = draw.len();
        // Whose surroundings are looked at: those known to have changed and not drawn since, then those not looked at for longest.
        let kept = |s: usize| self.slots[s].unwrap_or_default();
        let mut looks: Vec<usize> = Vec::new();
        if !reuse || self.in_turn {
            draw.extend(&old[..if reuse { old.len().min(again) } else { old.len() }]);
        } else {
            looks = old.to_vec();
            looks.sort_by_key(|&s| (!kept(s).changed, kept(s).looked));
            looks.truncate(again * LOOKS);
            draw.extend(old.first());
        }
        let reach_of = |slot: usize| self.of_lamp.iter().filter(|(_, s)| *s == slot).map(|&(i, _)| shadow_reach(&lights[i], level.kept_least_lux)).fold(4.0 * NEAR_M, f32::max);
        // Each lamp that is looked at or drawn: how far its shadows go and what stands round it. With nothing reused nobody asks.
        let asked: Vec<usize> = looks.iter().chain(draw.iter().filter(|s| !looks.contains(*s))).copied().collect();
        let stand: Vec<(Vec3, f32)> = asked.iter().map(|&s| (kept(s).pos, reach_of(s))).collect();
        let seen = if reuse && !stand.is_empty() { look(&stand) } else { Vec::new() };
        let now: HashMap<usize, (f32, Option<Round>)> = asked.iter().enumerate().map(|(n, &s)| (s, (stand[n].1, seen.get(n).copied()))).collect();
        for &s in &looks {
            let Some(k) = &mut self.slots[s] else { continue };
            let (reach, round) = now[&s];
            let same = k.round.zip(round).is_some_and(|(then, now)| then.same(&now)) && (reach - k.reach).abs() <= 0.02 * k.reach;
            (k.looked, k.changed) = (self.frame, !same);
        }
        if !looks.is_empty() {
            // Those changed longest ago first, which is the order they were drawn in.
            draw.extend(old.iter().skip(1).filter(|&&s| looks.contains(&s) && self.slots[s].is_some_and(|k| k.changed)));
            draw.truncate(fresh_ones + again.max(2));
        }
        let mut fresh = Vec::with_capacity(draw.len());
        for slot in draw {
            if let Some(k) = &mut self.slots[slot] {
                let (reach, round) = now[&slot];
                *k = Kept { reach, drawn: self.frame, round, looked: self.frame, changed: false, ..*k };
                fresh.push(Fresh { slot, pos: k.pos, reach: k.reach });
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
            let k = k.unwrap_or_default();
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
