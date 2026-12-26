//! THE FRAME'S WORK, HANDED TO THE CARD IN ONE GO, FINISHED ON OTHER CORES (thought out 2026-12-23, in the frame since 2026-12-25;
//! docs/design/concurrency-roadmap.md step 2).
//!
//! WHY. A pass costs the processor twice: recording it, which in wgpu 30 is only writing the calls down,
//! and finishing it (`CommandEncoder::finish`), which checks every call, works out the barriers and writes
//! the Direct3D list. The second is the larger half, needs nothing of the main thread's, and until this
//! day was done there, one pass after another, each followed by a submit of its own: 20 to 30 a frame.
//!
//! WHAT STOOD IN THE WAY. The passes share their buffers: `camera_buffer` and `object_buffer` are written
//! again before nearly every one, and `Queue::write_buffer` takes effect just before the NEXT SUBMIT. Hand
//! thirty passes over in one submit and they would all read the last one's numbers.
//!
//! WHAT THIS DOES. [`FrameQueue`] stands where the renderer's `wgpu::Queue` stood. It takes the writes and
//! the passes in the order they come and keeps that order: the writes since the last pass become copies,
//! recorded just ahead of the pass they were meant for. A helper (humanity_core::cores) records the copies
//! and finishes the pass while the main thread goes on to the next. [`FrameQueue::flush`] sends the lot:
//! the numbers in one write, the passes in one submit, in order.
//!
//! NOTHING CAN GET AHEAD OF IT BY MISTAKE. Whatever needs the bare queue (a texture's pixels, egui, a
//! picture read back, the present) reaches it through `Deref`, which FLUSHES FIRST. So a pass nobody has
//! moved over still sees everything before it done, exactly as before; it only costs the main thread the
//! wait. Moving a pass over is `self.queue.hand_in(encoder)` for its submit, and `&impl TakesWork` for a
//! `&wgpu::Queue` it is given. A pass whose own buffer is read back asks in its encoder, before it is
//! handed in (`CommandEncoder::map_buffer_on_submit`): a `map_async` right after would come before the
//! submit. And keep no `&wgpu::Queue` from before while work is handed in beside it.
//!
//! ROWS WRITTEN BY SEVERAL CORES ([`FrameQueue::fill`], renderer/rows.rs) go straight into the memory the card copies from, into a
//! buffer of their own, and from there to their place by a copy ahead of their pass, in the same order as every write.
//!
//! ONE CORE ONLY (humanity_core::cores): every write and every pass goes straight to the card as it comes,
//! the old way and the twin the new one is held against.

use std::ops::Deref;
use std::sync::{Arc, Mutex, MutexGuard};

use humanity_core::cores::{self, Job};
use humanity_core::frame_costs;

/// The first size of the buffer the frame's numbers are sent in; it doubles until a frame fits.
const FIRST_ROOM: u64 = 1 << 20;
/// It grows no further than this; a frame with more goes in more than one submit.
const MOST_ROOM: u64 = 64 << 20;
/// A single write this large (a whole mesh pool) goes straight to the card: copying it twice costs more
/// than a submit.
const LARGE: usize = 8 << 20;

/// What a pass gives its numbers and its encoder to: the frame's queue, or the bare one (a test, a bake at
/// the start), which takes both at once.
pub trait TakesWork {
    /// `wgpu::Queue::write_buffer`, for the next pass handed in and all after it.
    fn write_buffer(&self, buffer: &wgpu::Buffer, offset: wgpu::BufferAddress, data: &[u8]);
    /// The pass is recorded: finish it and send it, after everything before it.
    fn hand_in(&self, encoder: wgpu::CommandEncoder);
    /// The bare queue, for the rare thing the two above cannot do (a texture's pixels), with everything
    /// given so far sent ahead of it.
    fn bare(&self) -> &wgpu::Queue;
}

impl<T: TakesWork> TakesWork for &T {
    fn write_buffer(&self, buffer: &wgpu::Buffer, offset: wgpu::BufferAddress, data: &[u8]) {
        T::write_buffer(self, buffer, offset, data);
    }
    fn hand_in(&self, encoder: wgpu::CommandEncoder) {
        T::hand_in(self, encoder);
    }
    fn bare(&self) -> &wgpu::Queue {
        T::bare(self)
    }
}

impl TakesWork for wgpu::Queue {
    fn write_buffer(&self, buffer: &wgpu::Buffer, offset: wgpu::BufferAddress, data: &[u8]) {
        wgpu::Queue::write_buffer(self, buffer, offset, data);
    }
    fn hand_in(&self, encoder: wgpu::CommandEncoder) {
        self.submit(std::iter::once(encoder.finish()));
    }
    fn bare(&self) -> &wgpu::Queue {
        self
    }
}

/// A write waiting for its pass: these bytes of the frame's numbers go to this place. `filled`: they stand in this buffer, not among
/// the numbers (`FrameQueue::fill`).
struct Write {
    to: wgpu::Buffer,
    at: u64,
    from: usize,
    len: usize,
    filled: Option<wgpu::Buffer>,
}

/// A pass on its way.
enum Pass {
    /// Being finished: its copies' list, if it has any, and its own.
    Coming(Job<Vec<wgpu::CommandBuffer>>),
    /// Finished by the one who gave it (renderer/scene_share.rs).
    Finished(Vec<wgpu::CommandBuffer>),
}

impl Pass {
    fn lists(self) -> Vec<wgpu::CommandBuffer> {
        match self {
            Pass::Coming(job) => job.take(),
            Pass::Finished(lists) => lists,
        }
    }
}

/// The lists that take the writes of a pass to their places.
fn copies(device: &wgpu::Device, numbers: Option<&wgpu::Buffer>, writes: &[Write]) -> wgpu::CommandBuffer {
    let mut copies = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("A pass's numbers") });
    for w in writes {
        if let Some(from) = w.filled.as_ref().or(numbers) {
            copies.copy_buffer_to_buffer(from, w.from as u64, &w.to, w.at, w.len as u64);
        }
    }
    copies.finish()
}

/// What has come in since the last flush.
#[derive(Default)]
struct Held {
    /// The numbers of every write, one after another.
    bytes: Vec<u8>,
    /// How many of them belong to a pass already handed in.
    promised: usize,
    /// The writes since the last pass.
    writes: Vec<Write>,
    passes: Vec<Pass>,
    /// The buffer on the card the numbers are sent to, and copied out of.
    numbers: Option<wgpu::Buffer>,
    /// The buffer rows are written into by several cores, and how much of it is taken since the last flush.
    filled: Option<(wgpu::Buffer, u64)>,
    /// The frame's passes and submits so far (`count_frame`).
    counted: (u64, u64),
}

impl Held {
    fn room(&self) -> u64 {
        self.numbers.as_ref().map_or(0, |b| b.size())
    }

    /// Put a write into the bytes of one that waits already: true if the newest waiting write that
    /// touches the same bytes covers all of these. Nothing after it touches them, so writing them there
    /// is the same as writing them last. (The celestial pass writes its camera whole and then pokes about
    /// twenty numbers into it: one copy, not twenty-one.)
    fn poke(&mut self, buffer: &wgpu::Buffer, offset: u64, data: &[u8]) -> bool {
        let end = offset + data.len() as u64;
        let touches = |w: &&Write| w.at < end && offset < w.at + w.len as u64 && w.to == *buffer;
        let Some(w) = self.writes.iter().rev().find(touches) else { return false };
        if w.filled.is_some() || offset < w.at || end > w.at + w.len as u64 {
            return false;
        }
        let from = w.from + (offset - w.at) as usize;
        self.bytes[from..from + data.len()].copy_from_slice(data);
        true
    }
}

/// The renderer's queue (the module docs). Not `Clone`: `.clone()` on it is the bare queue's, for a thread
/// of its own; [`FrameQueue::join`] makes one handle the same queue as another.
pub struct FrameQueue {
    device: wgpu::Device,
    bare: wgpu::Queue,
    held: Arc<Mutex<Held>>,
}

impl FrameQueue {
    pub fn new(device: &wgpu::Device, queue: wgpu::Queue) -> Self {
        Self { device: device.clone(), bare: queue, held: Default::default() }
    }

    /// Become another handle to `other`: what is given to one is in order with what is given to the other
    /// from now on. The world's renderer joins the pages' queue when it is put in place, whatever it was
    /// given while it was being built sent first.
    pub fn join(&mut self, other: &FrameQueue) {
        self.flush();
        *self = Self { device: other.device.clone(), bare: other.bare.clone(), held: other.held.clone() };
    }

    /// Whether all is done here and now, in the order it comes: one core only, or a web page, whose
    /// passes cannot leave their thread.
    fn at_once() -> bool {
        cfg!(target_arch = "wasm32") || cores::one_core() || cores::off(2)
    }

    fn lock(&self) -> MutexGuard<'_, Held> {
        self.held.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// `wgpu::Queue::write_buffer`, in order with the passes handed in.
    pub fn write_buffer(&self, buffer: &wgpu::Buffer, offset: wgpu::BufferAddress, data: &[u8]) {
        let mut held = self.lock();
        if Self::at_once() || data.len() > LARGE {
            self.send(&mut held);
            self.bare.write_buffer(buffer, offset, data);
            return;
        }
        if data.is_empty() || held.poke(buffer, offset, data) {
            return;
        }
        if (held.bytes.len() + data.len()) as u64 > held.room() {
            self.more_room(&mut held, data.len());
        }
        let from = held.bytes.len();
        held.bytes.extend_from_slice(data);
        held.writes.push(Write { to: buffer.clone(), at: offset, from, len: data.len(), filled: None });
    }

    /// `wgpu::Queue::write_buffer_with`, in order with the passes handed in: `size` bytes to be written by the caller, by several
    /// cores at once if it likes, and let go of before anything else is asked of this queue.
    pub fn fill(&self, buffer: &wgpu::Buffer, size: wgpu::BufferSize) -> Option<wgpu::QueueWriteBufferView> {
        let mut held = self.lock();
        if Self::at_once() {
            self.send(&mut held);
            return self.bare.write_buffer_with(buffer, 0, size);
        }
        let len = size.get();
        if held.filled.as_ref().is_none_or(|(room, taken)| taken + len > room.size()) {
            // The one before stays until the copies out of it are done: they hold it.
            let size = len.next_power_of_two().max(FIRST_ROOM);
            let usage = wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC;
            held.filled = Some((self.device.create_buffer(&wgpu::BufferDescriptor { label: Some("Rows from several cores"), size, usage, mapped_at_creation: false }), 0));
        }
        let (room, from) = held.filled.clone()?;
        let view = self.bare.write_buffer_with(&room, from, size)?;
        held.filled = Some((room.clone(), from + len));
        held.writes.push(Write { to: buffer.clone(), at: 0, from: from as usize, len: len as usize, filled: Some(room) });
        Some(view)
    }

    /// The numbers do not fit: send what there is, and next time have room for twice as many. (The passes
    /// already handed in read the buffer there is, so it cannot be swapped under them.)
    fn more_room(&self, held: &mut Held, len: usize) {
        self.send(held);
        let size = (held.room() * 2).clamp(FIRST_ROOM, MOST_ROOM).max((len as u64).next_power_of_two());
        if size > held.room() {
            held.numbers = Some(self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("The frame's numbers"),
                size,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false,
            }));
        }
    }

    /// The pass is recorded: a helper finishes it, and it goes to the card at the next flush, after
    /// everything given before it.
    pub fn hand_in(&self, encoder: wgpu::CommandEncoder) {
        let mut held = self.lock();
        if Self::at_once() {
            self.send(&mut held);
            self.bare.submit(std::iter::once(encoder.finish()));
            held.counted.0 += 1;
            held.counted.1 += 1;
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.hand_out(&mut held, encoder);
    }

    /// A pass its owner has finished already, in one list or several: it goes to the card like any other.
    pub fn hand_in_finished(&self, lists: Vec<wgpu::CommandBuffer>) {
        let mut held = self.lock();
        if Self::at_once() {
            self.send(&mut held);
            self.bare.submit(lists);
            held.counted.0 += 1;
            held.counted.1 += 1;
            return;
        }
        let writes = std::mem::take(&mut held.writes);
        held.promised = held.bytes.len();
        if !writes.is_empty() {
            let copied = copies(&self.device, held.numbers.as_ref(), &writes);
            held.passes.push(Pass::Finished(vec![copied]));
        }
        held.passes.push(Pass::Finished(lists));
    }

    /// Give the pass and its numbers to a helper.
    #[cfg(not(target_arch = "wasm32"))]
    fn hand_out(&self, held: &mut Held, encoder: wgpu::CommandEncoder) {
        let writes = std::mem::take(&mut held.writes);
        held.promised = held.bytes.len();
        let (device, numbers) = (self.device.clone(), held.numbers.clone());
        held.passes.push(Pass::Coming(cores::hand_out(move || {
            let mut lists = Vec::with_capacity(2);
            if !writes.is_empty() {
                lists.push(copies(&device, numbers.as_ref(), &writes));
            }
            lists.push(encoder.finish());
            lists
        })));
    }

    /// Send everything given so far to the card. The present does it at the end of a frame, and so does
    /// anything that reaches for the bare queue.
    pub fn flush(&self) {
        self.send(&mut self.lock());
    }

    fn send(&self, held: &mut Held) {
        if !held.passes.is_empty() {
            let _cost = frame_costs::stage("cpu.hand_in");
            // First the numbers: a write takes effect before the submit that follows it, so every copy in
            // it finds them there.
            if let (Some(numbers), 1..) = (&held.numbers, held.promised) {
                self.bare.write_buffer(numbers, 0, &held.bytes[..held.promised]);
            }
            held.counted.0 += held.passes.len() as u64;
            held.counted.1 += 1;
            // A pass no helper has begun is finished here (humanity_core::cores).
            let lists: Vec<wgpu::CommandBuffer> = held.passes.drain(..).flat_map(Pass::lists).collect();
            self.bare.submit(lists);
        }
        // Then the writes no pass has come for: they take effect before whatever is submitted next. Rows in a buffer of their own are
        // copied by a list of their own, and what was written before them must be there first.
        for w in held.writes.drain(..) {
            if w.filled.is_some() {
                self.bare.submit([copies(&self.device, None, std::slice::from_ref(&w))]);
            } else {
                self.bare.write_buffer(&w.to, w.at, &held.bytes[w.from..w.from + w.len]);
            }
        }
        held.bytes.clear();
        // What the card copies out of it was submitted above, so it may be written from its start again.
        if let Some((_, taken)) = held.filled.as_mut() {
            *taken = 0;
        }
        held.promised = 0;
    }

    /// A frame is over: say how many passes it handed in and in how many submits (the Performance page's
    /// store, beside what they cost).
    pub fn count_frame(&self) {
        let (passes, submits) = std::mem::take(&mut self.lock().counted);
        frame_costs::set_count("draw.passes_handed_in", passes);
        frame_costs::set_count("draw.submits_handed_in", submits);
    }

    /// How many passes wait for the next flush.
    #[cfg(test)]
    fn waiting(&self) -> usize {
        self.lock().passes.len()
    }
}

impl TakesWork for FrameQueue {
    fn write_buffer(&self, buffer: &wgpu::Buffer, offset: wgpu::BufferAddress, data: &[u8]) {
        FrameQueue::write_buffer(self, buffer, offset, data);
    }
    fn hand_in(&self, encoder: wgpu::CommandEncoder) {
        FrameQueue::hand_in(self, encoder);
    }
    fn bare(&self) -> &wgpu::Queue {
        self
    }
}

/// The bare queue, with everything given so far sent ahead of whatever is done with it. The place that
/// reached for it is in the log at trace level (`RUST_LOG=humanity_engine::renderer::hand_in=trace`): each
/// one makes the main thread wait for the helpers, so it is the list of what to move over next.
impl Deref for FrameQueue {
    type Target = wgpu::Queue;

    #[track_caller]
    fn deref(&self) -> &wgpu::Queue {
        let mut held = self.lock();
        if !held.passes.is_empty() {
            log::trace!("{} passes sent for {}", held.passes.len(), std::panic::Location::caller());
        }
        self.send(&mut held);
        drop(held);
        &self.bare
    }
}

#[cfg(test)]
#[path = "hand_in_tests.rs"]
mod tests;
