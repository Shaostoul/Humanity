//! THE MAIN SCENE, HANDED TO THE GRAPHICS CARD FROM EVERY CORE (2026-12-25, docs/design/concurrency-roadmap.md).
//!
//! WHY. Every solid thing of the picture was handed over one after another by the main thread: 15.3 ms of each
//! picture from the garden balcony (measured 2026-12-25), while the processor's other cores had nothing to do. In wgpu 30 a pass
//! costs the processor twice: writing its calls down, and `CommandEncoder::finish`, which checks every one of them and
//! writes the Direct3D list. Both need only what the pass itself uses, and an encoder may be used and finished on any thread.
//!
//! WHAT THIS DOES. The things a view draws are put in the order they are drawn (`things_in_order`), and that row is cut into
//! pieces one after the other (`parts`). Each piece is a pass of its own, on the same targets, written down and finished by whichever
//! core takes it (humanity_core::cores). All go to the card in one submit, in the row's order.
//!
//! WHY THE PICTURE IS THE SAME, TO THE BYTE. The card is given the same draws in the same order with the same numbers; only
//! the first piece clears what the one pass cleared, and the others go on where the last one stopped. `just same-picture` proves
//! it in the game (src/engine/same_picture.rs). Nothing is kept from one picture to the next.
//!
//! ONLY WHAT IS SEEN IS LIT (2026-12-25, `hold_first`; a trial until it is measured). The scene's shading is most of the card's time, and what is
//! painted over later, or was hidden already, is shaded for nothing. Two steps. A surface or a plant that leaves no dot out is drawn by a pipeline
//! that cannot (`pipeline::SOLID`), so that the card knows its hidden dots before they are lit. And the solid things can be drawn once
//! for their depth alone, a hair farther off than they are (`pipeline::SOLID_DEPTH`), before the first is lit: whatever lies behind
//! another thing is then never lit, in whatever order they come. The second drawing writes its own depth and colour as ever, so the
//! picture stays the same to the byte. It costs every solid thing's corners twice.
//!
//! WITH ONE HAND (`cores::hands`: one core only, a computer with two cores, a web page) or with little to draw it is one pass,
//! recorded and finished here, as it was before.

use std::ops::Range;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Mutex, OnceLock};

use humanity_core::cores;

use super::skinning::strands;
use super::*;

/// The fewest things worth a pass of their own: beginning one costs the processor about as much as ten.
const LEAST: usize = 100;

/// The check's own fault: the last thing of every piece is lost (src/engine/same_picture.rs, which must be seen to find it).
static LOSE_ONE: AtomicBool = AtomicBool::new(false);

#[cfg(feature = "native")]
pub(crate) fn hold_fault(on: bool) {
    LOSE_ONE.store(on, Ordering::Relaxed);
}

/// Which solid things are drawn for their depth first (`hold_first`), and the check's own fault: what is cut out by a picture too.
static FIRST: AtomicU8 = AtomicU8::new(PLAYED);
static CUT_OUTS_TOO: AtomicBool = AtomicBool::new(false);
pub(crate) const NONE_FIRST: u8 = 0;
pub(crate) const ALL_FIRST: u8 = 1;
pub(crate) const LARGE_FIRST: u8 = 2;
/// Nobody's depth first, but the solid pipeline for what is solid.
pub(crate) const SOLID_ALONE: u8 = 3;
/// What everyone plays with: the picture is the same dot for dot, and the square's scene at 20:00 took 20 ms of the card in place of 37
/// (RTX 4070, 2560x1387, 2026-12-26; docs/design/render-frame.md).
pub(crate) const PLAYED: u8 = ALL_FIRST;
/// A large thing: this much from its middle to its farthest corner, metres.
const LARGE_M: f32 = 1.0;

/// Whose depth is drawn first: nobody's, every solid thing's, or the large ones' alone; and with the last three, whatever is solid is lit
/// by the pipeline that leaves no dot out.
#[cfg(feature = "native")]
pub(crate) fn hold_first(which: u8, cut_outs_too: bool) {
    FIRST.store(which, Ordering::Relaxed);
    CUT_OUTS_TOO.store(cut_outs_too, Ordering::Relaxed);
}

#[cfg(feature = "native")]
pub(crate) fn first() -> u8 {
    FIRST.load(Ordering::Relaxed)
}

/// Whether a thing of this size is drawn for its depth first; `solid`: no dot of it is ever left out.
fn goes_first(which: u8, solid: bool, radius_m: f32) -> bool {
    solid && match which {
        NONE_FIRST | SOLID_ALONE => false,
        LARGE_FIRST => !(radius_m < LARGE_M),
        _ => true,
    }
}

/// MEASURING ONLY: 0 as the list stands, 1 nearest first within a class, 2 nearest first in bands with the materials together.
static NEAREST: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

#[cfg(feature = "native")]
pub(crate) fn set_nearest(how: u8) {
    NEAREST.store(how, Ordering::Relaxed);
}

/// For measuring: whether the scene is drawn as one pass for each kind of thing, each with a time of its own (the showcase's `by_kind`).
static BY_KIND: AtomicBool = AtomicBool::new(false);

#[cfg(feature = "native")]
pub(crate) fn set_by_kind(on: bool) {
    BY_KIND.store(on, Ordering::Relaxed);
}

/// For measuring, and for the same-picture check: whether every thing is a draw of its own with a binding of its own, as before 2027-01-01 (the showcase's `one_by_one`).
/// The picture is the same.
static ONE_BY_ONE: AtomicBool = AtomicBool::new(false);

#[cfg(feature = "native")]
pub(crate) fn set_one_by_one(on: bool) {
    ONE_BY_ONE.store(on, Ordering::Relaxed);
}

#[cfg(feature = "native")]
pub(crate) fn one_by_one() -> bool {
    ONE_BY_ONE.load(Ordering::Relaxed)
}

/// How many of these, from the first on, go to the card as one draw: what is alike in every way, its numbers one after another in the
/// object buffer and bound at once with the first one's (`pipeline::OBJECT_ROWS`). Each comes with what it is and its place there.
fn together<K: PartialEq>(mut things: impl Iterator<Item = (K, u32)>) -> u32 {
    let Some((what, first)) = things.next() else { return 0 };
    let bound = first + 1..(first / pipeline::OBJECT_ROWS + 1) * pipeline::OBJECT_ROWS;
    1 + things.zip(bound).take_while(|((w, slot), next)| *w == what && slot == next).count() as u32
}

/// The kinds in the order they are drawn, near and large ones first; the copies and the bodies come by themselves.
const KINDS: [&str; 7] = ["gpu.kind_ship", "gpu.kind_models", "gpu.kind_plain", "gpu.kind_people", "gpu.kind_leaves", "gpu.kind_lawns", "gpu.kind_ground"];

/// One thing of a list, with all its draw needs, so that any thread can draw it.
#[derive(Clone, Copy)]
pub(super) struct Thing<'a> {
    /// Its place in the list, which is its place in the object buffer.
    slot: u32,
    /// Its class, whether the solid pipeline lights it, and whether it is a street's ground, which has one of its own.
    kind: (ShaderClass, bool, bool),
    pipeline: &'a wgpu::RenderPipeline,
    material: usize,
    /// Its material's own numbers (group 2) and pictures (group 3).
    groups: [&'a wgpu::BindGroup; 2],
    mesh: usize,
    shape: &'a Mesh,
    /// Drawn for its depth before anything is lit.
    first: bool,
    /// Strips or cards of hair: their depth goes before all of the colour pass (pipeline.rs HAIR_DEPTH), so that hair is lit once a pixel.
    hair: bool,
}

/// What every draw of a scene pass shares.
#[derive(Clone, Copy)]
pub(super) struct Shared<'a> {
    camera: &'a wgpu::BindGroup,
    objects: &'a wgpu::BindGroup,
    /// Slot 1 for a thing that is no copy: an instance for each row of things bound at once (`copies::rows`).
    still: &'a wgpu::Buffer,
}

impl Shared<'_> {
    /// What a pass starts with.
    fn begin(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_vertex_buffer(1, self.still.slice(..));
        pass.set_bind_group(0, self.camera, &[]);
    }

    /// Draw `things`, one after another. What the pass had bound before is not relied on, but for group 0.
    pub(super) fn draw(&self, pass: &mut wgpu::RenderPass<'_>, things: &[Thing<'_>]) {
        self.draw_with(pass, things, None);
    }

    /// The same, all through one pipeline where one is given.
    fn draw_with(&self, pass: &mut wgpu::RenderPass<'_>, things: &[Thing<'_>], one: Option<&wgpu::RenderPipeline>) {
        let (mut kind, mut material, mut mesh, mut bound) = (None, usize::MAX, usize::MAX, u32::MAX);
        let alone = ONE_BY_ONE.load(Ordering::Relaxed);
        let mut at = 0;
        while let Some(t) = things.get(at) {
            let (from, row, many) = if alone {
                (t.slot, 0, 1)
            } else {
                let row = t.slot % pipeline::OBJECT_ROWS;
                (t.slot - row, row, together(things[at..].iter().map(|t| ((t.kind, t.material, t.mesh), t.slot))))
            };
            at += many as usize;
            if kind != Some(t.kind) {
                kind = Some(t.kind);
                pass.set_pipeline(one.unwrap_or(t.pipeline));
                pass.set_vertex_buffer(1, self.still.slice(..));
                (material, bound) = (usize::MAX, u32::MAX);
            }
            if bound != from {
                bound = from;
                pass.set_bind_group(1, self.objects, &[pipeline::OBJECT_STEP as u32 * from]);
            }
            // Things that stand together in the list often share a material (3,000 patches of ground one, v0.891) or a mesh.
            if material != t.material {
                material = t.material;
                pass.set_bind_group(2, t.groups[0], &[]);
                pass.set_bind_group(3, t.groups[1], &[]);
            }
            if mesh != t.mesh {
                mesh = t.mesh;
                t.shape.bind_vertices(pass);
                pass.set_index_buffer(t.shape.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
            }
            pass.draw_indexed(t.shape.indices(), t.shape.base_vertex, row..row + many);
        }
    }
}

/// One part of the scene's pass.
#[derive(Debug, Clone, PartialEq)]
enum Part {
    /// These of the solid things, for their depth alone, before all others.
    First(Range<usize>),
    /// The hair of all the things, for its depth alone, before anything has colour.
    Hair,
    /// These of the things, in their order.
    Things(Range<usize>),
    /// The homes on the far plots, one mesh at many places (renderer/copies.rs).
    Copies,
    /// The bodies in the middle distance (renderer/skinning.rs).
    Bodies,
    /// Whoever stands close, hair by hair (renderer/strands.rs).
    Strands,
}

/// The solid things' depth, cut up for `hands` threads.
fn first_parts(solid: usize, hands: usize) -> Vec<Part> {
    let pieces = (solid / LEAST).clamp(1, hands.max(1));
    (0..pieces).map(|k| solid * k / pieces..solid * (k + 1) / pieces).filter(|r| !r.is_empty()).map(Part::First).collect()
}

/// The pass in its order, cut up for `hands` threads: `things` of them, the copies after the first so many (None: there are none)
/// and at the end the bodies and the single hairs, where there are any; `hair`: whether hair's depth goes first. Never empty: a pass with
/// nothing to draw still clears its targets.
fn parts(things: usize, copies_after: Option<usize>, [hair, bodies, strands]: [bool; 3], hands: usize) -> Vec<Part> {
    let pieces = (things / LEAST).clamp(1, hands.max(1));
    let mut copies = copies_after;
    let mut out = Vec::with_capacity(pieces + 5);
    if hair {
        out.push(Part::Hair);
    }
    for k in 0..pieces {
        let (mut from, to) = (things * k / pieces, things * (k + 1) / pieces);
        if let Some(at) = copies.filter(|at| *at < to || to == things) {
            copies = None;
            if at > from {
                out.push(Part::Things(from..at));
            }
            out.push(Part::Copies);
            from = at;
        }
        if to > from {
            out.push(Part::Things(from..to));
        }
    }
    if bodies {
        out.push(Part::Bodies);
    }
    if strands {
        out.push(Part::Strands);
    }
    if out.is_empty() {
        out.push(Part::Things(0..0));
    }
    out
}

/// The targets of the scene's pass: what its first piece does to them, and what the others do.
struct Targets<'a, const N: usize> {
    first: [Option<wgpu::RenderPassColorAttachment<'a>>; N],
    then: [Option<wgpu::RenderPassColorAttachment<'a>>; N],
    depth: &'a wgpu::TextureView,
}

impl<const N: usize> Targets<'_, N> {
    /// `colour`: None for a pass of depths alone, else whether it is the first with colour; `first`: whether it is the first of all.
    fn begin<'e>(&self, encoder: &'e mut wgpu::CommandEncoder, colour: Option<bool>, first: bool, timer: Option<wgpu::RenderPassTimestampWrites<'_>>) -> wgpu::RenderPass<'e> {
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Scene Overlay Pass"),
            timestamp_writes: timer,
            color_attachments: match colour {
                None => &[],
                Some(true) => &self.first,
                Some(false) => &self.then,
            },
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: self.depth,
                depth_ops: Some(wgpu::Operations {
                    // Reverse-Z: cleared to 0, the farthest.
                    load: if first { wgpu::LoadOp::Clear(0.0) } else { wgpu::LoadOp::Load },
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        })
    }
}

/// The strips and cards of hair among `things`.
fn hair_of<'a>(things: &[Thing<'a>]) -> Vec<Thing<'a>> {
    things.iter().copied().filter(|t| t.hair).collect()
}

fn new_encoder(device: &wgpu::Device) -> wgpu::CommandEncoder {
    device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Scene Overlay Encoder") })
}

impl Renderer {
    /// The things of an OPAQUE list that `draws` answers yes to, by their place in it, in the order they are drawn: class by
    /// class (`pipeline::OPAQUE_CLASS_ORDER`), and within a class as they stand in the list, which is roughly front to back.
    ///
    /// Why by class and not in the list's order: the lists mix the classes finely (a near tree is bark, a surface, beside its
    /// leaves; a garden bed is a planter beside its plant), so the pipeline would change hundreds of times a picture. Solid
    /// things with a depth test give the same picture in any order, so which class comes first is a matter of cost alone.
    ///
    /// The objects' numbers must be in the object buffer, object `i` at `OBJECT_STEP * i` (`upload_object_uniforms`).
    ///
    /// A shell, cloud or water material in an opaque list is a caller's mistake: a debug build stops here and names the place
    /// (`site`), a release build draws it last through the surface pipeline (`opaque_for` falls back), which has no branch for
    /// its type, so it looks plainly wrong and is never silently missing.
    pub(super) fn things_in_order(&self, objects: &[RenderObject], draws: impl Fn(usize) -> bool, site: &str) -> Vec<Thing<'_>> {
        // (A thing wholly dissolved, `RenderObject::fade` at -1, has not a pixel to show; it casts its shadow still.)
        let mut by_class: [Vec<Thing<'_>>; ShaderClass::ALL.len()] = std::array::from_fn(|_| Vec::new());
        // The streets' grounds go last of all surfaces: they are the dearest and lie behind whatever stands on them.
        let mut grounds: Vec<Thing<'_>> = Vec::new();
        let (first, cut_outs_too) = (FIRST.load(Ordering::Relaxed), CUT_OUTS_TOO.load(Ordering::Relaxed));
        for (slot, o) in objects.iter().enumerate().take(MAX_OBJECTS).filter(|(i, o)| draws(*i) && o.fade > -1.0) {
            let (Some(shape), Some(material)) = (self.meshes.get(o.mesh), self.materials.get(o.material)) else { continue };
            let class = pipeline::shader_class(material.material_type);
            debug_assert!(
                class.draws_opaque(),
                "{site}: a {class:?}-class material is in an OPAQUE draw list; shells, clouds and water must be pushed to the \
                 transparent list (lib.rs celestial_transparent)"
            );
            // Whether no dot of it is ever left out: not while it comes or goes, nor by what it shows.
            let whole = cut_outs_too || (o.fade == 0.0 && !material.casts_cutout_shadow());
            let solid = first != NONE_FIRST && whole && if cut_outs_too { matches!(class, ShaderClass::Surface | ShaderClass::Vegetation) } else { pipeline::is_solid(material.material_type) };
            let paved = material.paved && class == ShaderClass::Surface;
            let row = if paved { &mut grounds } else { &mut by_class[class as usize] };
            row.push(Thing {
                slot: slot as u32,
                kind: (class, solid, paved),
                pipeline: match (solid, class) {
                    _ if paved => &self.pipeline.paved_render_pipeline,
                    (false, _) => self.pipeline.opaque_for(class),
                    (true, ShaderClass::Vegetation) => &self.pipeline.solid_plants_pipeline,
                    (true, _) => &self.pipeline.solid_render_pipeline,
                },
                material: o.material,
                // Group 3 (v0.811): the material's own picture where it has one, else the 1x1 white one: the shared layout wants
                // something there.
                groups: [&material.bind_group, material.albedo_group().unwrap_or(&self.default_texture_bind_group)],
                mesh: o.mesh,
                shape,
                first: goes_first(first, solid || (whole && matches!(class, ShaderClass::Terrain | ShaderClass::Grass)), shape.bounds[3] * o.scale.abs().max_element()),
                hair: class == ShaderClass::People && material.is_hair(),
            });
        }
        let stray = ShaderClass::ALL.iter().copied().filter(|c| !c.draws_opaque());
        let mut row = Vec::with_capacity(by_class.iter().map(Vec::len).sum());
        for class in pipeline::OPAQUE_CLASS_ORDER.into_iter().chain(stray) {
            row.append(&mut by_class[class as usize]);
            if class == ShaderClass::Surface {
                row.append(&mut grounds);
            }
        }
        row
    }

    /// MEASURING ONLY: the things of each class nearest first, so that what is behind them is never worked out.
    pub(super) fn nearest_first(&self, things: &mut [Thing<'_>], objects: &[RenderObject], eye: Vec3) {
        let how = NEAREST.load(Ordering::Relaxed);
        if how == 0 {
            return;
        }
        things.sort_by_cached_key(|t| {
            let near = super::in_view::nearest_m(t.shape.bounds, &objects[t.slot as usize], eye);
            // Half as far again from band to band.
            let band = if how == 2 { ((near.max(0.5) * 2.0).ln() / 1.5_f32.ln()) as u32 } else { (near * 1000.0).min(4.0e9) as u32 };
            (pipeline::OPAQUE_CLASS_ORDER.iter().position(|c| *c == t.kind.0).unwrap_or(99), (t.kind.2, !t.kind.1), band, if how == 2 { t.material } else { 0 })
        });
    }

    /// MEASURING ONLY: which of `KINDS` a thing is.
    fn kind_of(&self, t: &Thing<'_>) -> usize {
        let of = self.materials.get(t.material).map_or(0.0, |m| m.material_type);
        match t.kind.0 {
            ShaderClass::Vegetation => 4,
            _ if (18.5..19.5).contains(&of) => 4,
            ShaderClass::Grass => 5,
            ShaderClass::Terrain => 6,
            ShaderClass::People => 3,
            _ if t.shape.prev_vertex_buffer.is_some() => 3,
            _ if (28.5..29.5).contains(&of) => 0,
            _ if (29.5..30.5).contains(&of) => 1,
            _ => 2,
        }
    }

    /// The scene's triangles by kind, in the log (triangles.rs).
    fn say_triangles(&self, things: &[Thing<'_>], first: usize) {
        let mut sum = super::triangles::Tally::default();
        for t in things {
            let [_, _, _, radius] = t.shape.bounds;
            let of = self.materials.get(t.material).map_or(0.0, |m| m.material_type);
            sum.add(KINDS[self.kind_of(t)].rsplit('_').next().unwrap_or_default(), format!("mesh {} (type {of}, {radius:.1} m)", t.mesh), t.shape.index_count as u64 / 3);
        }
        for d in self.copies.drawn() {
            if let Some(m) = self.meshes.get(d.mesh) {
                sum.add("copies", format!("copies of mesh {} ({:.1} m)", d.mesh, m.bounds[3]), m.index_count as u64 / 3 * d.at.len() as u64);
            }
        }
        log::info!("[Triangles] the main scene ({first} things for their depth before it): {}", sum.said());
        log::info!("[Alike] the main scene: {}", self.say_alike(things));
    }

    /// How many of the things are one mesh in one material and could be one draw: how many there are, how many different ones, and
    /// those there are most of.
    fn say_alike(&self, things: &[Thing<'_>]) -> String {
        let mut of: std::collections::BTreeMap<(usize, usize, usize), usize> = std::collections::BTreeMap::new();
        for t in things {
            *of.entry((t.kind.0 as usize, t.mesh, t.material)).or_default() += 1;
        }
        let mut most: Vec<_> = of.iter().map(|(what, n)| (*n, *what)).collect();
        most.sort_by(|a, b| b.cmp(a));
        let (mut at, mut draws) = (0, 0);
        while at < things.len() {
            at += together(things[at..].iter().map(|t| ((t.kind, t.material, t.mesh), t.slot))) as usize;
            draws += 1;
        }
        let changes = |same: fn(&Thing<'_>, &Thing<'_>) -> bool| things.windows(2).filter(|w| !same(&w[0], &w[1])).count() + 1;
        let most: Vec<String> = most.iter().take(25).map(|(n, (class, mesh, material))| {
            let of = self.materials.get(*material).map_or(0.0, |m| m.material_type);
            format!("{n} x mesh {mesh} ({:.1} m) in {material} (type {of}, class {class})", self.meshes.get(*mesh).map_or(0.0, |m| m.bounds[3]))
        }).collect();
        format!(
            "{} things in {draws} draws, {} different; one after another the mesh changes {} times, the material {}; most: {}",
            things.len(), of.len(), changes(|a, b| a.mesh == b.mesh), changes(|a, b| a.material == b.material), most.join(", ")
        )
    }

    /// MEASURING ONLY: the scene as one pass for each kind, each with a time of its own (after the solid things' depth, where that goes first).
    fn hand_over_by_kind<const N: usize>(&self, targets: &Targets<'_, N>, shared: &Shared<'_>, solid: &[Thing<'_>], things: &[Thing<'_>], copies: Option<(usize, usize)>, grass: Option<usize>, strands: &[strands::Shown], seen: &super::in_view::InView) {
        let mut encoder = new_encoder(&self.device);
        self.encode_skinning(&mut encoder);
        if !solid.is_empty() {
            let mut pass = targets.begin(&mut encoder, None, true, self.pass_timer("gpu.kind_depth"));
            shared.begin(&mut pass);
            shared.draw_with(&mut pass, solid, Some(&self.pipeline.solid_depth_pipeline));
        }
        for (k, name) in KINDS.into_iter().enumerate() {
            let these: Vec<Thing<'_>> = things.iter().copied().filter(|t| self.kind_of(t) == k).collect();
            let mut pass = targets.begin(&mut encoder, Some(k == 0), k == 0 && solid.is_empty(), self.pass_timer(name));
            shared.begin(&mut pass);
            self.draw_in_order(&mut pass, &these);
        }
        if let Some((_, slot)) = copies {
            let mut pass = targets.begin(&mut encoder, Some(false), false, self.pass_timer("gpu.kind_copies"));
            shared.begin(&mut pass);
            self.draw_copies(&mut pass, slot, false);
        }
        if self.has_skinned_middle() || grass.is_some() || !strands.is_empty() {
            let mut pass = targets.begin(&mut encoder, Some(false), false, self.pass_timer("gpu.kind_bodies"));
            shared.begin(&mut pass);
            self.draw_skinned_middle(&mut pass, seen);
            grass.into_iter().for_each(|slot| self.draw_grass(&mut pass, slot));
            self.draw_strands(&mut pass, strands);
        }
        self.queue.hand_in(encoder);
    }

    /// Draw `things` into a pass that has its group 0: the depth of what hair is among them, then all of them.
    pub(super) fn draw_in_order(&self, pass: &mut wgpu::RenderPass<'_>, things: &[Thing<'_>]) {
        let shared = self.shared_by_draws();
        shared.draw_with(pass, &hair_of(things), Some(&self.pipeline.hair_depth_pipeline));
        shared.draw(pass, things);
    }

    /// What every draw of a scene pass shares.
    fn shared_by_draws(&self) -> Shared<'_> {
        Shared { camera: &self.camera_bind_group, objects: &self.object_bind_group, still: &self.dummy_instance_buf }
    }

    /// Draw the scene's solid things onto `view`: `things`, with the copies (object slot `copies.1`) after the first `copies.0`
    /// of them, and after all the bodies in the middle distance, the grass beside the streets (object slot `grass`) and the single hairs of whoever stands close (`strands`).
    pub(super) fn hand_over_scene(&self, view: &wgpu::TextureView, things: &[Thing<'_>], copies: Option<(usize, usize)>, grass: Option<usize>, strands: &[strands::Shown], seen: &super::in_view::InView, gpu_id: &'static str) {
        let colour = || {
            Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                // The stars and the planet are there already.
                ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
            })
        };
        let [motion, near, surf] = self.motion_attachments(taa::MotionLoad::ClearIfFirst);
        let [motion_then, near_then, surf_then] = self.motion_attachments(taa::MotionLoad::Load);
        let targets = Targets { first: [colour(), motion, near, surf], then: [colour(), motion_then, near_then, surf_then], depth: &self.depth_view };
        let shared = self.shared_by_draws();
        let solid: Vec<Thing<'_>> = things.iter().copied().filter(|t| t.first).collect();
        if gpu_id == "gpu.scene" && super::triangles::asked(super::triangles::SCENE) {
            self.say_triangles(things, solid.len());
        }
        if BY_KIND.load(Ordering::Relaxed) && gpu_id == "gpu.scene" {
            return self.hand_over_by_kind(&targets, &shared, &solid, things, copies, grass, strands, seen);
        }
        let (copies_slot, hair) = (copies.map_or(0, |c| c.1), hair_of(things));
        // The copies, the bodies and the single hairs read the renderer's own books, which are one thread's.
        let ours = |pass: &mut wgpu::RenderPass<'_>, part: &Part| match part {
            Part::First(which) => shared.draw_with(pass, &solid[which.clone()], Some(&self.pipeline.solid_depth_pipeline)),
            Part::Things(which) => shared.draw(pass, &things[which.clone()]),
            Part::Copies => self.draw_copies(pass, copies_slot, false),
            Part::Bodies => {
                self.draw_skinned_middle(pass, seen);
                grass.into_iter().for_each(|slot| self.draw_grass(pass, slot));
            }
            Part::Hair => shared.draw_with(pass, &hair, Some(&self.pipeline.hair_depth_pipeline)),
            Part::Strands => self.draw_strands(pass, strands),
        };
        let hands = if cores::off(1) { 1 } else { cores::hands() };
        let mut row = first_parts(solid.len(), hands);
        let depths = row.len();
        row.append(&mut parts(things.len(), copies.map(|c| c.0), [!hair.is_empty(), self.has_skinned_middle() || grass.is_some(), !strands.is_empty()], hands));
        let parts = row;
        // This frame's near bodies, posed ahead of the pass that draws them (renderer/skinning.rs): once a frame, in the
        // first encoder, so no submit of its own.
        let mut encoder = new_encoder(&self.device);
        self.encode_skinning(&mut encoder);
        // Too little for two pieces: one pass for all of it, the copies and the bodies too, after the one of the solid things' depth.
        if hands == 1 || things.len() < 2 * LEAST {
            let [mut whole, mut end] = [self.pass_timer(gpu_id), None];
            if depths > 0 {
                [whole, end] = self.pass_timer_over(gpu_id);
                let mut pass = targets.begin(&mut encoder, None, true, whole.take());
                shared.begin(&mut pass);
                parts[..depths].iter().for_each(|part| ours(&mut pass, part));
            }
            {
                let mut pass = targets.begin(&mut encoder, Some(true), depths == 0, whole.or(end));
                shared.begin(&mut pass);
                parts[depths..].iter().for_each(|part| ours(&mut pass, part));
            }
            self.queue.hand_in(encoder);
            return;
        }
        // A web page has one hand, and its graphics handles stay with the thread that made them.
        #[cfg(not(target_arch = "wasm32"))]
        self.hand_over_in_pieces(&targets, &shared, [&solid, things], &parts, encoder, &ours, gpu_id);
    }

    /// The parts, each in an encoder of its own (the first in `first`), written down and finished by whoever is free, and handed in as one.
    /// `ours` writes down what only this thread may read (the copies, the bodies, the single hairs), and hair's depth, which is little.
    #[cfg(not(target_arch = "wasm32"))]
    #[allow(clippy::too_many_arguments)]
    fn hand_over_in_pieces<const N: usize>(
        &self,
        targets: &Targets<'_, N>,
        shared: &Shared<'_>,
        [solid, things]: [&[Thing<'_>]; 2],
        parts: &[Part],
        first: wgpu::CommandEncoder,
        ours: &dyn Fn(&mut wgpu::RenderPass<'_>, &Part),
        gpu_id: &'static str,
    ) {
        // One timer over all of them: it starts with the first and stops with the last.
        let timer = self.pass_timer_over(gpu_id);
        let last = parts.len() - 1;
        let depths = parts.iter().take_while(|p| matches!(p, Part::First(_))).count();
        let depth_alone = &self.pipeline.solid_depth_pipeline;
        let begin = |encoder: &mut wgpu::CommandEncoder, i: usize, draw: &dyn Fn(&mut wgpu::RenderPass<'_>)| {
            let timer = if i == 0 { timer[0].clone() } else if i == last { timer[1].clone() } else { None };
            let mut pass = targets.begin(encoder, (i >= depths).then_some(i == depths), i == 0, timer);
            shared.begin(&mut pass);
            draw(&mut pass);
        };
        // The encoders already begun: the first, and those of the parts written down here; each with whether it is written down.
        let mut first = Some(first);
        let begun: Vec<Mutex<Option<(wgpu::CommandEncoder, bool)>>> = parts
            .iter()
            .enumerate()
            .map(|(i, part)| {
                let here = !matches!(part, Part::Things(_) | Part::First(_));
                let encoder = if i == 0 { first.take() } else { here.then(|| new_encoder(&self.device)) };
                Mutex::new(encoder.map(|mut encoder| {
                    if here {
                        begin(&mut encoder, i, &|pass| ours(pass, part));
                    }
                    (encoder, here)
                }))
            })
            .collect();
        let finished: Vec<OnceLock<wgpu::CommandBuffer>> = parts.iter().map(|_| OnceLock::new()).collect();
        let lose_one = LOSE_ONE.load(Ordering::Relaxed);
        let device = &self.device;
        cores::share(parts.len(), if cores::off(1) { 1 } else { cores::hands() }, &|i| {
            let taken = begun[i].lock().unwrap_or_else(|e| e.into_inner()).take();
            let (mut encoder, written) = taken.unwrap_or_else(|| (new_encoder(device), false));
            match &parts[i] {
                _ if written => {}
                Part::First(which) => begin(&mut encoder, i, &|pass| shared.draw_with(pass, &solid[which.clone()], Some(depth_alone))),
                Part::Things(which) => {
                    let to = which.end - usize::from(lose_one && !which.is_empty());
                    begin(&mut encoder, i, &|pass| shared.draw(pass, &things[which.start..to]));
                }
                Part::Hair | Part::Copies | Part::Bodies | Part::Strands => {}
            }
            let _ = finished[i].set(encoder.finish());
        });
        self.queue.hand_in_finished(finished.into_iter().filter_map(OnceLock::into_inner).collect());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pass in one piece, as it was before there were others: the things up to the copies, the copies, the rest, the bodies,
    /// the single hairs; and before them all the depth of what hair there is.
    fn whole(things: usize, copies_after: Option<usize>, [hair, bodies, strands]: [bool; 3]) -> Vec<Part> {
        let mut row: Vec<Part> = (0..things).map(|i| Part::Things(i..i + 1)).collect();
        if let Some(at) = copies_after {
            row.insert(at, Part::Copies);
        }
        if hair {
            row.insert(0, Part::Hair);
        }
        row.extend(bodies.then_some(Part::Bodies));
        row.extend(strands.then_some(Part::Strands));
        row
    }

    /// EVERY DRAW ONCE, IN ITS ORDER: laid end to end, the pieces are the one pass, for any number of things, wherever the copies
    /// come and for any number of hands; and no piece is empty but the only one of an empty pass.
    #[test]
    fn the_pieces_end_to_end_are_the_one_pass() {
        for things in (0..12_usize).chain([99, 100, 199, 200, 201, 499, 500, 777, 3180]) {
            let places = [0, 1, things / 3, things / 2, things.saturating_sub(1), things];
            for copies in std::iter::once(None).chain(places.into_iter().filter(|p| *p <= things).map(Some)) {
                for with in (0..8).map(|n| [n & 1 > 0, n & 2 > 0, n & 4 > 0]) {
                    for hands in [0, 1, 2, 3, 5, 9] {
                        let cut = parts(things, copies, with, hands);
                        let each: Vec<Part> = cut
                            .iter()
                            .flat_map(|p| match p {
                                Part::Things(r) => r.clone().map(|i| Part::Things(i..i + 1)).collect(),
                                other => vec![other.clone()],
                            })
                            .collect();
                        assert_eq!(each, whole(things, copies, with), "{things} things, copies after {copies:?}, {with:?}, {hands} hands: {cut:?}");
                        assert!(!cut.is_empty(), "a pass with nothing to draw still clears its targets");
                        let empty = cut.iter().filter(|p| matches!(p, Part::Things(r) if r.is_empty())).count();
                        assert_eq!(empty, usize::from(things == 0 && copies.is_none() && with == [false; 3]), "{cut:?}");
                    }
                }
            }
        }
    }

    /// THE DEPTHS FIRST: every solid thing's, once and in order, in no more pieces than hands and in none where nothing is solid.
    #[test]
    fn the_depths_are_drawn_once_each() {
        for solid in [0, 1, 99, 100, 250, 1000, 3181] {
            for hands in [0, 1, 2, 5] {
                let cut = first_parts(solid, hands);
                let each: Vec<usize> = cut.iter().flat_map(|p| if let Part::First(r) = p { r.clone() } else { 0..0 }).collect();
                assert_eq!(each, (0..solid).collect::<Vec<_>>(), "{solid} things, {hands} hands: {cut:?}");
                assert!(cut.len() <= hands.max(1) && cut.iter().all(|p| !matches!(p, Part::First(r) if r.is_empty())), "{cut:?}");
            }
        }
    }

    /// What has a hole somewhere never goes first, whatever its size: behind the hole there would be nothing. Of the solid things
    /// all go, or only the large ones, and one of unknown size (a radius that is no number, or none given) counts as large.
    #[cfg(feature = "native")]
    #[test]
    fn only_what_is_solid_goes_first() {
        for radius in [0.1, 0.99, 1.0, 50.0, f32::NAN] {
            assert!([NONE_FIRST, ALL_FIRST, LARGE_FIRST, SOLID_ALONE].iter().all(|w| !goes_first(*w, false, radius)), "cut out, {radius} m");
            assert!(!goes_first(NONE_FIRST, true, radius) && !goes_first(SOLID_ALONE, true, radius) && goes_first(ALL_FIRST, true, radius));
            assert_eq!(goes_first(LARGE_FIRST, true, radius), !(radius < 1.0), "{radius} m");
        }
    }

    /// WHAT IS ALIKE AND SIDE BY SIDE IS ONE DRAW, AND NOTHING ELSE IS: every thing of a long mixed row is drawn once, with its own
    /// numbers, and a draw ends only where the next thing is another, or its numbers are not the next ones, or are not bound with these.
    /// Seen red 2027-01-01 with a block of rows one row too long.
    #[test]
    fn what_is_alike_goes_to_the_card_together() {
        let rows = pipeline::OBJECT_ROWS;
        let mut seed = 20_270_101u32;
        let mut dice = |n: u32| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 16) % n
        };
        let mut slot = 0;
        let mut things: Vec<(u32, u32)> = Vec::new();
        for _ in 0..400 {
            let (what, many) = (dice(5), 1 + dice(150));
            for _ in 0..many {
                things.push((what, slot));
                slot += 1;
            }
            // Something that is not drawn in this pass lies between them in the buffer.
            slot += u32::from(dice(3) == 0);
        }
        let (mut at, mut draws) = (0, 0);
        while at < things.len() {
            let many = together(things[at..].iter().copied()) as usize;
            let (what, first) = things[at];
            // The vertex step takes the number `first % rows + n` of those bound from `first - first % rows` on.
            assert!(things[at..at + many].iter().enumerate().all(|(n, t)| *t == (what, first + n as u32)) && first % rows + many as u32 <= rows, "the draw at {at}");
            let next = things.get(at + many);
            assert!(next.is_none_or(|n| n.0 != what || n.1 != first + many as u32 || n.1 % rows == 0), "the draw at {at} ends too early");
            (at, draws) = (at + many, draws + 1);
        }
        assert_eq!(at, things.len());
        assert!(draws * 20 < things.len(), "{draws} draws for {} things", things.len());
        assert_eq!(together(std::iter::empty::<(u8, u32)>()), 0);
    }

    /// The shader and the processor mean the same things' numbers: as many bound at once, each instance tells its own row (`row_told`),
    /// the first is nought all through, and the weakest card lets a shader see them all.
    /// Seen red 2027-01-01 with the row's sign turned round.
    #[test]
    fn a_things_row_is_the_same_to_the_card() {
        let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/00-bindings-vertex.wgsl"));
        assert!(shader.contains(&format!("const OBJECT_ROWS: u32 = {}u;", pipeline::OBJECT_ROWS)));
        assert!(shader.contains("fn row_told(x: f32) { g_row = select(0u, u32(0.5 - x), x < -0.5); }"));
        for (row, told) in copies::rows().into_iter().enumerate() {
            let x = told.tint[3];
            assert_eq!(if x < -0.5 { (0.5 - x) as usize } else { 0 }, row);
            assert_eq!(told, copies::CopyInstance { tint: [0.0, 0.0, 0.0, x], ..Default::default() });
        }
        assert_eq!(bytemuck::bytes_of(&copies::rows()[0]), [0u8; mesh::INSTANCE_STRIDE as usize]);
        assert!(std::mem::size_of::<ObjectUniforms>() as u64 <= pipeline::OBJECT_STEP);
        assert!(pipeline::OBJECT_WINDOW <= u64::from(wgpu::Limits::downlevel_webgl2_defaults().max_uniform_buffer_binding_size));
    }

    /// What everyone plays with leaves out what is hidden before it is lit.
    #[test]
    fn what_is_hidden_is_not_lit() {
        assert!(goes_first(PLAYED, true, 5.0) && !goes_first(PLAYED, false, 5.0));
        assert_eq!(FIRST.load(Ordering::Relaxed), PLAYED, "and the switch starts there");
    }

    /// As many pieces as hands where there is enough to draw, as even as they come; few things stay in one.
    #[test]
    fn there_is_a_piece_for_every_hand_where_it_is_worth_it() {
        let sizes = |things, hands| -> Vec<usize> {
            parts(things, None, [false; 3], hands).iter().map(|p| if let Part::Things(r) = p { r.len() } else { 0 }).collect()
        };
        assert_eq!(sizes(3180, 5), [636; 5]);
        assert_eq!(sizes(3180, 1), [3180], "one core only: one pass, as before");
        assert_eq!(sizes(LEAST * 2 - 1, 5), [LEAST * 2 - 1], "too few to share");
        assert_eq!(sizes(LEAST * 3, 5), [LEAST; 3], "no piece smaller than the least");
        let most = sizes(1234, 5);
        assert!(most.iter().max().expect("some") - most.iter().min().expect("some") <= 1, "{most:?}");
    }
}
