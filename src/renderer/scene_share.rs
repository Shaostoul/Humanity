//! THE MAIN SCENE, HANDED TO THE GRAPHICS CARD FROM EVERY CORE (2026-12-25, docs/design/concurrency-roadmap.md).
//!
//! WHY. Every solid thing of the picture was handed over one after another by the main thread: 15.3 ms of the 60.8 the
//! view from the garden balcony took (measured 2026-12-25), while the processor's other cores had nothing to do. In wgpu 30 a pass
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
//! WITH ONE HAND (`cores::hands`: one core only, a computer with two cores, a web page) or with little to draw it is one pass,
//! recorded and finished here, as it was before.

use std::ops::Range;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use humanity_core::cores;

use super::*;

/// The fewest things worth a pass of their own: beginning one costs the processor about as much as ten.
const LEAST: usize = 100;

/// The check's own fault: the last thing of every piece is lost (src/engine/same_picture.rs, which must be seen to find it).
static LOSE_ONE: AtomicBool = AtomicBool::new(false);

#[cfg(feature = "native")]
pub(crate) fn hold_fault(on: bool) {
    LOSE_ONE.store(on, Ordering::Relaxed);
}

/// One thing of a list, with all its draw needs, so that any thread can draw it.
pub(super) struct Thing<'a> {
    /// Its place in the list, which is its place in the object buffer.
    slot: u32,
    class: ShaderClass,
    pipeline: &'a wgpu::RenderPipeline,
    material: usize,
    /// Its material's own numbers (group 2) and pictures (group 3).
    groups: [&'a wgpu::BindGroup; 2],
    mesh: usize,
    shape: &'a Mesh,
}

/// What every draw of a scene pass shares.
#[derive(Clone, Copy)]
pub(super) struct Shared<'a> {
    camera: &'a wgpu::BindGroup,
    objects: &'a wgpu::BindGroup,
    /// Slot 1 for a thing that is no copy: one instance of nothing.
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
        let (mut class, mut material, mut mesh) = (None, usize::MAX, usize::MAX);
        for t in things {
            if class != Some(t.class) {
                class = Some(t.class);
                pass.set_pipeline(t.pipeline);
                pass.set_vertex_buffer(1, self.still.slice(..));
                material = usize::MAX;
            }
            pass.set_bind_group(1, self.objects, &[256 * t.slot]);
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
            pass.draw_indexed(t.shape.indices(), t.shape.base_vertex, 0..1);
        }
    }
}

/// One part of the scene's pass.
#[derive(Debug, Clone, PartialEq)]
enum Part {
    /// These of the things, in their order.
    Things(Range<usize>),
    /// The homes on the far plots, one mesh at many places (renderer/copies.rs).
    Copies,
    /// The bodies in the middle distance (renderer/skinning.rs).
    Bodies,
}

/// The pass in its order, cut up for `hands` threads: `things` of them, the copies after the first so many (None: there are none)
/// and the bodies last. Never empty: a pass with nothing to draw still clears its targets.
fn parts(things: usize, copies_after: Option<usize>, bodies: bool, hands: usize) -> Vec<Part> {
    let pieces = (things / LEAST).clamp(1, hands.max(1));
    let mut copies = copies_after;
    let mut out = Vec::with_capacity(pieces + 3);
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
    fn begin<'e>(&self, encoder: &'e mut wgpu::CommandEncoder, first: bool, timer: Option<wgpu::RenderPassTimestampWrites<'_>>) -> wgpu::RenderPass<'e> {
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Scene Overlay Pass"),
            timestamp_writes: timer,
            color_attachments: if first { &self.first } else { &self.then },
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
    /// The objects' numbers must be in the object buffer, object `i` at `256 * i` (`upload_object_uniforms`).
    ///
    /// A shell, cloud or water material in an opaque list is a caller's mistake: a debug build stops here and names the place
    /// (`site`), a release build draws it last through the surface pipeline (`opaque_for` falls back), which has no branch for
    /// its type, so it looks plainly wrong and is never silently missing.
    pub(super) fn things_in_order(&self, objects: &[RenderObject], draws: impl Fn(usize) -> bool, site: &str) -> Vec<Thing<'_>> {
        let mut by_class: [Vec<Thing<'_>>; ShaderClass::ALL.len()] = std::array::from_fn(|_| Vec::new());
        for (slot, o) in objects.iter().enumerate().take(MAX_OBJECTS).filter(|(i, _)| draws(*i)) {
            let (Some(shape), Some(material)) = (self.meshes.get(o.mesh), self.materials.get(o.material)) else { continue };
            let class = pipeline::shader_class(material.material_type);
            debug_assert!(
                class.draws_opaque(),
                "{site}: a {class:?}-class material is in an OPAQUE draw list; shells, clouds and water must be pushed to the \
                 transparent list (lib.rs celestial_transparent)"
            );
            by_class[class as usize].push(Thing {
                slot: slot as u32,
                class,
                pipeline: self.pipeline.opaque_for(class),
                material: o.material,
                // Group 3 (v0.811): the material's own picture where it has one, else the 1x1 white one: the shared layout wants
                // something there.
                groups: [&material.bind_group, material.albedo_group().unwrap_or(&self.default_texture_bind_group)],
                mesh: o.mesh,
                shape,
            });
        }
        let stray = ShaderClass::ALL.iter().copied().filter(|c| !c.draws_opaque());
        let mut row = Vec::with_capacity(by_class.iter().map(Vec::len).sum());
        for class in pipeline::OPAQUE_CLASS_ORDER.into_iter().chain(stray) {
            row.append(&mut by_class[class as usize]);
        }
        row
    }

    /// What every draw of a scene pass shares.
    pub(super) fn shared_by_draws(&self) -> Shared<'_> {
        Shared { camera: &self.camera_bind_group, objects: &self.object_bind_group, still: &self.dummy_instance_buf }
    }

    /// Draw the scene's solid things onto `view`: `things`, with the copies (object slot `copies.1`) after the first `copies.0`
    /// of them, and the bodies in the middle distance after all.
    pub(super) fn hand_over_scene(&self, view: &wgpu::TextureView, things: &[Thing<'_>], copies: Option<(usize, usize)>, gpu_id: &'static str) {
        let colour = || {
            Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                // The stars and the planet are there already.
                ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
            })
        };
        let [motion, near] = self.motion_attachments(taa::MotionLoad::ClearIfFirst);
        let [motion_then, near_then] = self.motion_attachments(taa::MotionLoad::Load);
        let targets = Targets { first: [colour(), motion, near], then: [colour(), motion_then, near_then], depth: &self.depth_view };
        let shared = self.shared_by_draws();
        let copies_slot = copies.map_or(0, |c| c.1);
        // The copies and the bodies read the renderer's own books, which are one thread's.
        let ours = |pass: &mut wgpu::RenderPass<'_>, part: &Part| match part {
            Part::Things(which) => shared.draw(pass, &things[which.clone()]),
            Part::Copies => self.draw_copies(pass, copies_slot, false),
            Part::Bodies => self.draw_skinned_middle(pass),
        };
        let hands = cores::hands();
        let parts = parts(things.len(), copies.map(|c| c.0), self.has_skinned_middle(), hands);
        // This frame's near bodies, posed ahead of the pass that draws them (renderer/skinning.rs): once a frame, in the
        // first encoder, so no submit of its own.
        let mut encoder = new_encoder(&self.device);
        self.encode_skinning(&mut encoder);
        // Too little for two pieces: one pass for all of it, the copies and the bodies too.
        if hands == 1 || things.len() < 2 * LEAST {
            {
                let mut pass = targets.begin(&mut encoder, true, self.pass_timer(gpu_id));
                shared.begin(&mut pass);
                parts.iter().for_each(|part| ours(&mut pass, part));
            }
            self.queue.submit(std::iter::once(encoder.finish()));
            return;
        }
        // A web page has one hand, and its graphics handles stay with the thread that made them.
        #[cfg(not(target_arch = "wasm32"))]
        self.hand_over_in_pieces(&targets, &shared, things, &parts, encoder, &ours, gpu_id);
    }

    /// The parts, each in an encoder of its own (the first in `first`), written down and finished by whoever is free, and handed in as one.
    /// `ours` writes down what only this thread may read: the copies and the bodies.
    #[cfg(not(target_arch = "wasm32"))]
    #[allow(clippy::too_many_arguments)]
    fn hand_over_in_pieces<const N: usize>(
        &self,
        targets: &Targets<'_, N>,
        shared: &Shared<'_>,
        things: &[Thing<'_>],
        parts: &[Part],
        first: wgpu::CommandEncoder,
        ours: &dyn Fn(&mut wgpu::RenderPass<'_>, &Part),
        gpu_id: &'static str,
    ) {
        // One timer over all of them: it starts with the first and stops with the last.
        let timer = self.pass_timer_over(gpu_id);
        let last = parts.len() - 1;
        let begin = |encoder: &mut wgpu::CommandEncoder, i: usize, draw: &dyn Fn(&mut wgpu::RenderPass<'_>)| {
            let timer = if i == 0 { timer[0].clone() } else if i == last { timer[1].clone() } else { None };
            let mut pass = targets.begin(encoder, i == 0, timer);
            shared.begin(&mut pass);
            draw(&mut pass);
        };
        // The encoders already begun: the first, and those of the parts written down here; each with whether it is written down.
        let mut first = Some(first);
        let begun: Vec<Mutex<Option<(wgpu::CommandEncoder, bool)>>> = parts
            .iter()
            .enumerate()
            .map(|(i, part)| {
                let here = !matches!(part, Part::Things(_));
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
        cores::share(parts.len(), cores::hands(), &|i| {
            let taken = begun[i].lock().unwrap_or_else(|e| e.into_inner()).take();
            let (mut encoder, written) = taken.unwrap_or_else(|| (new_encoder(device), false));
            if let (Part::Things(which), false) = (&parts[i], written) {
                let to = which.end - usize::from(lose_one && !which.is_empty());
                begin(&mut encoder, i, &|pass| shared.draw(pass, &things[which.start..to]));
            }
            let _ = finished[i].set(encoder.finish());
        });
        self.queue.submit(finished.into_iter().filter_map(OnceLock::into_inner));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pass in one piece, as it was before there were others: the things up to the copies, the copies, the rest, the bodies.
    fn whole(things: usize, copies_after: Option<usize>, bodies: bool) -> Vec<Part> {
        let mut row: Vec<Part> = (0..things).map(|i| Part::Things(i..i + 1)).collect();
        if let Some(at) = copies_after {
            row.insert(at, Part::Copies);
        }
        row.extend(bodies.then_some(Part::Bodies));
        row
    }

    /// EVERY DRAW ONCE, IN ITS ORDER: laid end to end, the pieces are the one pass, for any number of things, wherever the copies
    /// come and for any number of hands; and no piece is empty but the only one of an empty pass.
    #[test]
    fn the_pieces_end_to_end_are_the_one_pass() {
        for things in (0..12_usize).chain([99, 100, 199, 200, 201, 499, 500, 777, 3180]) {
            let places = [0, 1, things / 3, things / 2, things.saturating_sub(1), things];
            for copies in std::iter::once(None).chain(places.into_iter().filter(|p| *p <= things).map(Some)) {
                for bodies in [false, true] {
                    for hands in [0, 1, 2, 3, 5, 9] {
                        let cut = parts(things, copies, bodies, hands);
                        let each: Vec<Part> = cut
                            .iter()
                            .flat_map(|p| match p {
                                Part::Things(r) => r.clone().map(|i| Part::Things(i..i + 1)).collect(),
                                other => vec![other.clone()],
                            })
                            .collect();
                        assert_eq!(each, whole(things, copies, bodies), "{things} things, copies after {copies:?}, {hands} hands: {cut:?}");
                        assert!(!cut.is_empty(), "a pass with nothing to draw still clears its targets");
                        let empty = cut.iter().filter(|p| matches!(p, Part::Things(r) if r.is_empty())).count();
                        assert_eq!(empty, usize::from(things == 0 && copies.is_none() && !bodies), "{cut:?}");
                    }
                }
            }
        }
    }

    /// As many pieces as hands where there is enough to draw, as even as they come; few things stay in one.
    #[test]
    fn there_is_a_piece_for_every_hand_where_it_is_worth_it() {
        let sizes = |things, hands| -> Vec<usize> {
            parts(things, None, false, hands).iter().map(|p| if let Part::Things(r) = p { r.len() } else { 0 }).collect()
        };
        assert_eq!(sizes(3180, 5), [636; 5]);
        assert_eq!(sizes(3180, 1), [3180], "one core only: one pass, as before");
        assert_eq!(sizes(LEAST * 2 - 1, 5), [LEAST * 2 - 1], "too few to share");
        assert_eq!(sizes(LEAST * 3, 5), [LEAST; 3], "no piece smaller than the least");
        let most = sizes(1234, 5);
        assert!(most.iter().max().expect("some") - most.iter().min().expect("some") <= 1, "{most:?}");
    }
}
