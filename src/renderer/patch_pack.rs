//! THE PATCHES' MEMORY GIVEN BACK (2026-12-26). Near a planet the arena grows to 1.5 GB, and seen from the ship the same
//! planet fills a fifth of that. Until now what it had grown to it kept: back aboard, the shadows' own arena
//! found the card full, Windows put it into the computer's memory, and the game drew 2 pictures a second in place of 20
//! (seen in the game, 2026-12-26). So once less than a third of it is in use, the patches are packed together into
//! smaller buffers, with half as much again to spare. The card copies them; nothing is built anew.

use super::{PatchArena, PatchSlot, RangeAlloc};
use humanity_core::vertex::Vertex;

/// How much of a buffer is in use.
fn used(half: &RangeAlloc) -> u32 {
    half.cap() - half.free_total()
}

/// Whether a buffer that began with `least` elements is worth packing.
fn loose(half: &RangeAlloc, least: u32) -> bool {
    half.cap() > least && used(half) < half.cap() / 3
}

/// How large it is made then: half as much again as is in use, so the next patches need no larger one at once.
fn packed(half: &RangeAlloc, least: u32) -> u32 {
    used(half).saturating_add(used(half) / 2).clamp(least, half.cap())
}

/// Copies from one buffer to another in elements of one size, those that follow on one another as one.
#[derive(Default)]
struct Copies(Vec<(u32, u32, u32)>);

impl Copies {
    fn add(&mut self, from: u32, to: u32, len: u32) {
        match self.0.last_mut() {
            Some((f, t, l)) if *f + *l == from && *t + *l == to => *l += len,
            _ => self.0.push((from, to, len)),
        }
    }

    fn encode(&self, encoder: &mut wgpu::CommandEncoder, from: &wgpu::Buffer, to: &wgpu::Buffer, each: u64) {
        for &(f, t, l) in &self.0 {
            encoder.copy_buffer_to_buffer(from, f as u64 * each, to, t as u64 * each, l as u64 * each);
        }
    }
}

impl PatchArena {
    /// Whether so little of it is in use that packing it gives the card much back.
    pub fn loose(&self) -> bool {
        !self.held_elsewhere && (loose(&self.valloc, self.least.0) || loose(&self.ialloc, self.least.1))
    }

    /// Pack what `slots` hold, which must be every patch in it, into smaller buffers; each slot says its new place after.
    pub fn pack(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, mut slots: Vec<&mut PatchSlot>) {
        let held: u64 = slots.iter().map(|s| s.vcount as u64).sum();
        if held != used(&self.valloc) as u64 {
            self.held_elsewhere = true;
            log::warn!("[PatchArena] not packed: {held} vertices are the planets', {} are in use", used(&self.valloc));
            return;
        }
        let before = (self.vertex_buf.size() + self.index_buf.size()) >> 20;
        let (mut v, mut i) = (RangeAlloc::new(packed(&self.valloc, self.least.0)), RangeAlloc::new(packed(&self.ialloc, self.least.1)));
        // The tree cards' range first: it must begin at a multiple of 64, and holds nothing from one frame to the next.
        let cards = self.cards.region.1;
        let region = if cards > 0 { i.alloc(cards).expect("room for what was in use") } else { 0 };
        slots.sort_unstable_by_key(|s| s.vstart);
        let (mut verts, mut indices, mut places) = (Copies::default(), Copies::default(), Vec::with_capacity(slots.len()));
        for s in slots {
            // One after the other into empty buffers that hold more than all of them.
            let (a, b) = (v.alloc(s.vcount).expect("room for what was in use"), i.alloc(s.icount).expect("room for what was in use"));
            verts.add(s.vstart, a, s.vcount);
            indices.add(s.istart, b, s.icount);
            places.push((s.vstart, a));
            (s.vstart, s.istart) = (a, b);
        }
        let make = |label, old: &wgpu::Buffer, size| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage: old.usage(), mapped_at_creation: false });
        let each = std::mem::size_of::<Vertex>() as u64;
        let vertex_buf = make("Patch Arena Vertices", &self.vertex_buf, v.cap() as u64 * each);
        let index_buf = make("Patch Arena Indices", &self.index_buf, i.cap() as u64 * 4);
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Patch Arena Packs") });
        verts.encode(&mut encoder, &self.vertex_buf, &vertex_buf, each);
        indices.encode(&mut encoder, &self.index_buf, &index_buf, 4);
        queue.submit([encoder.finish()]);
        (self.vertex_buf, self.index_buf, self.valloc, self.ialloc) = (vertex_buf, index_buf, v, i);
        self.cards.region.0 = region;
        self.cards.records.moved(&places);
        log::info!("[PatchArena] packed {} patches: {before} MB before, {} MB now", places.len(), (self.vertex_buf.size() + self.index_buf.size()) >> 20);
    }
}

impl crate::renderer::Renderer {
    /// Whether the planets' patches use so little of their memory that it is time for [`Self::patch_arena_pack`].
    pub fn patch_arena_loose(&self) -> bool {
        self.patch_arena.as_ref().is_some_and(|a| a.loose())
    }

    /// Give the card back what the patches no longer need. `slots`: every patch of every planet. Before a frame's draws are listed.
    pub fn patch_arena_pack(&mut self, slots: Vec<&mut PatchSlot>) {
        if let Some(arena) = self.patch_arena.as_mut() {
            arena.pack(&self.device, &self.queue, slots);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A buffer is worth packing once two thirds of it stand empty, never at the size it began with, and keeps room to spare.
    #[test]
    fn a_planet_left_behind_gives_its_memory_back() {
        let mut half = RangeAlloc::new(100);
        half.alloc(20).expect("room");
        assert!(!loose(&half, 100), "as large as at the start");
        half.grow_to(1000);
        half.alloc(400).expect("room");
        assert!(!loose(&half, 100), "420 of 1000 in use");
        half.free(20, 400);
        assert!(loose(&half, 100), "20 of 1000 in use");
        assert_eq!([packed(&half, 100), packed(&half, 5)], [100, 30]);
        let mut now = RangeAlloc::new(packed(&half, 5));
        now.alloc(used(&half)).expect("all of it fits");
        assert!(!loose(&now, 5), "once is enough");
    }

    /// What follows on one another before and after is copied in one go.
    #[test]
    fn neighbours_are_copied_together() {
        let mut c = Copies::default();
        for (from, to, len) in [(10, 0, 5), (15, 5, 5), (30, 10, 5), (35, 15, 1), (36, 40, 2)] {
            c.add(from, to, len);
        }
        assert_eq!(c.0, [(10, 0, 10), (30, 10, 6), (36, 40, 2)]);
    }

    /// On a graphics card: after packing every patch's corners and corner numbers are where its slot says, and its tree cards are
    /// still its own.
    #[cfg(feature = "native")]
    #[test]
    fn every_patch_is_whole_after_packing() {
        let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("patch packing")) else { return };
        let (device, queue) = (&gpu.device, &gpu.queue);
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                count: None,
            }],
        });
        let mut arena = PatchArena::new(device, queue, &layout);
        // Eight patches of three ground corners and one card of four, told apart by their heights.
        let patch = |k: u32| {
            let v: Vec<Vertex> = (0..7).map(|j| Vertex { position: [j as f32, k as f32, 0.0], normal: [0.0, 1.0, 0.0], uv: [if j < 3 { 0.5 } else { -1.0 }, 0.0] }).collect();
            let cards = humanity_terrain::card_hull::face_indices(4).into_iter().map(|i| i + 3);
            (v, [0, 1, 2].into_iter().chain(cards).collect::<Vec<u32>>())
        };
        let mut slots: Vec<PatchSlot> = (0..8).map(|k| { let (v, i) = patch(k); arena.upload(device, queue, &v, &i).expect("room") }).collect();
        for k in [6, 3, 0] {
            arena.release(slots.remove(k));
        }
        assert!(!arena.loose(), "no larger than it began");
        arena.least = (64, arena.cards.region.1 + 64);
        assert!(arena.loose());
        arena.pack(device, queue, slots.iter_mut().collect());
        assert!(!arena.loose() && !arena.held_elsewhere);
        assert_eq!((arena.valloc.cap(), arena.cards.region.0 % 64), (64, 0));
        let read = |buf: &wgpu::Buffer, at: u64, len: u64| {
            let back = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: len, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
            let mut encoder = device.create_command_encoder(&Default::default());
            encoder.copy_buffer_to_buffer(buf, at, &back, 0, len);
            queue.submit([encoder.finish()]);
            back.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("mapped"));
            device.poll(wgpu::PollType::wait_indefinitely()).expect("done");
            back.slice(..).get_mapped_range().expect("mapped").to_vec()
        };
        let each = std::mem::size_of::<Vertex>() as u64;
        for (slot, k) in slots.iter().zip([1u32, 2, 4, 5, 7]) {
            let (v, i) = patch(k);
            assert_eq!(read(&arena.vertex_buf, slot.vstart as u64 * each, v.len() as u64 * each), bytemuck::cast_slice::<_, u8>(&v), "the corners of patch {k}");
            assert_eq!(read(&arena.index_buf, slot.istart as u64 * 4, i.len() as u64 * 4), bytemuck::cast_slice::<_, u8>(&i), "the numbers of patch {k}");
            assert_eq!(arena.cards.records.tail(slot.vstart).map(|t| t.faces), Some(1), "the card of patch {k}");
        }
        // A patch nobody told of: nothing is moved, and it is not asked again.
        arena.least = (1, 1);
        slots.pop();
        let was = slots.clone();
        arena.pack(device, queue, slots.iter_mut().collect());
        assert!(arena.held_elsewhere && !arena.loose() && slots == was);
    }
}
