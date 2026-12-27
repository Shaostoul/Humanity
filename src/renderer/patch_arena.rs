//! Terrain patch mega-buffer arena (draw-batching increment 1, v0.1001).
//!
//! WHY: at high patch budgets the celestial pass was submitting ~12k terrain
//! patches as 12k individual draws, each with its own bind-group set (dynamic
//! offset), vertex-buffer bind, and index-buffer bind -- ~50k render-pass
//! commands per frame, plus two 3 MB object-uniform uploads and ~25k CPU
//! matrix inversions staging them. The operator's 12,288-budget config ran at
//! 13 FPS in an empty desert on that submission cost alone.
//!
//! THE FIX (increment 1): all batched patches live in ONE shared vertex
//! buffer + ONE shared index buffer (range-allocated), per-patch data
//! (anchor translation + LOD fade) rides an instance-rate VERTEX ATTRIBUTE
//! (slot 1), and the draw loop becomes: bind everything once, then one
//! `draw_indexed(irange, base_vertex, i..i+1)` per patch.
//!
//! Increment 2: measurement showed wgpu's ~1.5 us per draw_indexed encoding
//! still dominated (2,049 draws = 15.8 ms vs 8,718 draws = 25.8 ms, same
//! scene), so when the device runs indirect draws (INDIRECT_EXECUTION;
//! MULTI_DRAW_INDIRECT before wgpu 27) with INDIRECT_FIRST_INSTANCE
//! the whole batch collapses into ONE
//! multi_draw_indexed_indirect over `indirect_buf`. The per-instance data
//! deliberately rides an ATTRIBUTE and not the instance_index builtin:
//! this project's primary DX12 adapter is missing the
//! VERTEX_AND_INSTANCE_INDEX_RESPECTS_RESPECTIVE_FIRST_VALUE_IN_INDIRECT_DRAW
//! downlevel flag (boot log, 2026-07-27), so the BUILTIN would not see
//! first_instance from indirect args there -- while instance-attribute
//! fetch honors first_instance in hardware everywhere. Devices without the
//! features keep the per-draw loop (same shaders, same buffers).
//!
//! Patch geometry VARIES in size (the base grid is a fixed 1056 vertices, but
//! vegetation cards are appended into the same mesh), so slots are variable
//! ranges from a first-fit free-list allocator, not fixed-size bins. When the
//! arena is full, the caller falls back to the classic per-mesh path for that
//! patch (graceful degradation, logged -- never a crash).

use humanity_core::vertex::Vertex;
// The ranges a patch is given (the patch cache keeps one per batched patch; terrain's since the
// crate split's rung 0).
use humanity_terrain::planet_chunks::PatchSlot;

#[path = "patch_pack.rs"]
mod pack;

/// First-fit range allocator over `0..cap` with free-list merging on free.
/// Units are ELEMENTS (vertices or indices), not bytes. Shared with the own-mesh pool
/// (`renderer::mesh_pool`, 2026-11-10), which also packs ranges down (`alloc_at`).
#[derive(Debug, Clone)]
pub struct RangeAlloc {
    cap: u32,
    /// Sorted, non-overlapping, non-adjacent free ranges (start, len).
    free: Vec<(u32, u32)>,
}

impl RangeAlloc {
    pub fn new(cap: u32) -> Self {
        Self { cap, free: vec![(0, cap)] }
    }

    pub fn cap(&self) -> u32 {
        self.cap
    }

    /// Total free elements (fragmentation may still fail a large alloc).
    pub fn free_total(&self) -> u32 {
        self.free.iter().map(|(_, l)| *l).sum()
    }

    /// Allocate `len` contiguous elements; None when no free range fits.
    pub fn alloc(&mut self, len: u32) -> Option<u32> {
        if len == 0 {
            return None;
        }
        let i = self.free.iter().position(|(_, l)| *l >= len)?;
        let (start, flen) = self.free[i];
        if flen == len {
            self.free.remove(i);
        } else {
            self.free[i] = (start + len, flen - len);
        }
        Some(start)
    }

    /// Allocate exactly `start..start + len`, which must lie inside one free range; false (and
    /// nothing taken) when it does not. The own-mesh pool packs a person down into the gap below
    /// them this way (`mesh_pool::MeshPool::pack_step`).
    pub fn alloc_at(&mut self, start: u32, len: u32) -> bool {
        if len == 0 {
            return false;
        }
        let Some(i) = self.free.iter().position(|&(s, l)| s <= start && start as u64 + len as u64 <= s as u64 + l as u64) else {
            return false;
        };
        let (s, l) = self.free[i];
        let before = (s, start - s);
        let after = (start + len, s + l - start - len);
        self.free.remove(i);
        if after.1 > 0 {
            self.free.insert(i, after);
        }
        if before.1 > 0 {
            self.free.insert(i, before);
        }
        true
    }

    /// Raise the capacity to `cap`, the new elements free (merged into a free run that reaches the
    /// old end). The tree card records grow this way (`tree_card_cull::CardRecords`).
    pub fn grow_to(&mut self, cap: u32) {
        if cap <= self.cap {
            return;
        }
        let old = self.cap;
        self.cap = cap;
        self.free(old, cap - old);
    }

    /// How large to make it so that `need` more fit in one run: as it is when they do already, else larger by half (by `step` at the
    /// most) or by what is needed, whichever is more; None past `most`. The room past the old end is one free run, so they fit there
    /// however the rest is broken up.
    pub fn cap_for(&self, need: u32, most: u32, step: u32) -> Option<u32> {
        if self.largest_free() >= need {
            return Some(self.cap);
        }
        let least = self.cap.checked_add(need).filter(|&c| c <= most)?;
        Some(least.max(self.cap.saturating_add((self.cap / 2).min(step))).min(most))
    }

    /// The longest free run (what the largest single allocation can be now).
    pub fn largest_free(&self) -> u32 {
        self.free.iter().map(|(_, l)| *l).max().unwrap_or(0)
    }

    /// Return a range to the free list, merging with neighbors. Freeing a
    /// range that was never allocated is a caller bug; debug builds assert.
    pub fn free(&mut self, start: u32, len: u32) {
        if len == 0 {
            return;
        }
        debug_assert!(start + len <= self.cap, "free out of range");
        let pos = self.free.partition_point(|(s, _)| *s < start);
        debug_assert!(
            (pos == 0 || {
                let (ps, pl) = self.free[pos - 1];
                ps + pl <= start
            }) && (pos == self.free.len() || start + len <= self.free[pos].0),
            "double free / overlap in RangeAlloc"
        );
        self.free.insert(pos, (start, len));
        // Merge with next, then previous.
        if pos + 1 < self.free.len() {
            let (ns, nl) = self.free[pos + 1];
            if start + len == ns {
                self.free[pos].1 += nl;
                self.free.remove(pos + 1);
            }
        }
        if pos > 0 {
            let (ps, pl) = self.free[pos - 1];
            if ps + pl == start {
                self.free[pos - 1].1 += self.free[pos].1;
                self.free.remove(pos);
            }
        }
    }
}

/// One per-patch instance record as the shader sees it (the inst_pos_fade
/// vertex attribute, slot 1): xyz = anchor translation, w = LOD fade.
///
/// `_unused` covers shader locations 5 and 6, which slot 1 has carried since
/// v0.1091 (grass strands need a full per-instance transform). Terrain reads
/// neither, but the STRIDE is part of the shared vertex layout, so this
/// struct has to match `renderer::mesh::INSTANCE_STRIDE` exactly or every
/// patch after the first fetches its translation from the wrong offset.
#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct PatchInstance {
    pub pos_fade: [f32; 4],
    pub _unused: [f32; 8],
}

impl PatchInstance {
    pub fn new(pos_fade: [f32; 4]) -> Self {
        Self { pos_fade, _unused: [0.0; 8] }
    }
}

/// One multi_draw_indexed_indirect entry (wgpu arg order: index_count,
/// instance_count, first_index, base_vertex, first_instance).
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct IndirectArgs {
    pub index_count: u32,
    pub instance_count: u32,
    pub first_index: u32,
    pub base_vertex: i32,
    pub first_instance: u32,
}

/// The most an arena's buffer grows by at once, bytes: while it grows, the old buffer and the new one both take the card's memory.
pub(super) const MOST_GROWN: u64 = 256 << 20;

/// What the two buffers begin with, bytes. All that is seen of Earth and the Moon from the ship fits in it, or nearly (158 to 393 MB on
/// 2026-12-26); near a planet they grow as the patches come (`take`). Until that day they were made as large as they may ever be, which
/// kept more than a gigabyte of the card's memory for nothing aboard.
const START_BYTES: (u64, u64) = (256 << 20, 128 << 20);

/// Max batched patch draws per frame (instance buffer capacity). Matches
/// the renderer's MAX_OBJECTS scale; patches beyond it draw classically.
pub const MAX_PATCH_DRAWS: usize = 16384;

/// The GPU-side arena: shared geometry buffers + the per-frame instance
/// storage + batch uniform the terrain-batch pipelines bind at group 1.
pub struct PatchArena {
    pub vertex_buf: wgpu::Buffer,
    pub index_buf: wgpu::Buffer,
    pub instance_buf: wgpu::Buffer,
    pub indirect_buf: wgpu::Buffer,
    pub batch_buf: wgpu::Buffer,
    pub bind_group: wgpu::BindGroup,
    pub valloc: RangeAlloc,
    pub ialloc: RangeAlloc,
    /// The most elements either may grow to (`capacities`), and what they began with and shrink to at the least (patch_pack.rs).
    most: (u32, u32),
    least: (u32, u32),
    /// What packing found that nobody told it of (patch_pack.rs): it leaves the arena alone from then on.
    held_elsewhere: bool,
    /// One-shot log flag: the first alloc failure after a success logs
    /// (no silent caps), then stays quiet until pressure clears.
    overflow_logged: bool,
    /// The tree card cull: every card quad's cull record, and the per-frame cull into indirect
    /// draws (renderer/tree_card_cull.rs, 2026-11-14).
    pub cards: super::tree_card_cull::CardCull,
}

/// A range of `len` elements in one of the two buffers. Where it has none so long the buffer is made larger (`RangeAlloc::cap_for`), up
/// to `most` elements, and the card copies over what it held, every range staying where it was; what was written to the old one is in it
/// by then, a queue's writes going before its next work.
fn take(device: &wgpu::Device, queue: &wgpu::Queue, half: &mut RangeAlloc, buf: &mut wgpu::Buffer, what: &'static str, most: u32, len: u32) -> Option<u32> {
    if let Some(at) = half.alloc(len) {
        return Some(at);
    }
    let each = buf.size() / half.cap() as u64;
    let cap = half.cap_for(len, most, (MOST_GROWN / each) as u32).filter(|&c| c > half.cap())?;
    let larger = device.create_buffer(&wgpu::BufferDescriptor { label: Some(what), size: cap as u64 * each, usage: buf.usage(), mapped_at_creation: false });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Patch Arena Grows") });
    encoder.copy_buffer_to_buffer(buf, 0, &larger, 0, buf.size());
    queue.submit([encoder.finish()]);
    log::info!("[PatchArena] {what}: grew from {} to {} MB", buf.size() >> 20, larger.size() >> 20);
    half.grow_to(cap);
    *buf = larger;
    half.alloc(len)
}

impl PatchArena {
    /// The most elements either buffer may grow to, honoring the device's real buffer-size limit.
    ///
    /// SPLIT REBALANCED v0.1062. The old split was 1280 MB of vertices to
    /// 192 MB of indices, chosen to sit in the same ballpark as the patch
    /// cache's byte cap - but it never checked the ratio a patch actually
    /// CONSUMES. A PATCH_TESS = 16 triangular patch is 153 grid vertices and
    /// 768 grid indices, so demand runs about 5 indices per vertex, while the
    /// old arena provisioned about 1.2. Indices therefore exhausted while a
    /// fifth of the vertex arena sat stranded and unusable:
    ///
    ///   [PatchArena] index arena full (9,222,583 of 41,943,040 vertex elems
    ///   free, 937,440 of 50,331,648 index elems free)
    ///
    /// measured live - 22% of the vertex arena free, 1.9% of the index arena.
    /// Every patch past that point falls to the CLASSIC per-draw path, and
    /// [PatchBatch] shows the cost: 4,442 of 12,294 patches per frame paying a
    /// full set_bind_group + 2 buffer binds + draw_indexed each, on one thread.
    ///
    /// MEASURED from the live overflow logs rather than derived from the grid,
    /// because vertex sharing means a patch does NOT cost the naive 153:768.
    /// Two independent exhaustion snapshots give 1.51 and 1.26 indices per
    /// vertex, i.e. about 713 vertices and 1076 indices per patch. (A first
    /// attempt at this fix reasoned from the raw grid, assumed 5:1, and simply
    /// moved the exhaustion to the VERTEX pool - worth recording so nobody
    /// re-derives it from the tessellation again.)
    ///
    /// RE-SPLIT v0.1084 for INDEXED CARDS (the third rebalance, and the doc
    /// above explains why each one chased a moving geometry mix). Indexing
    /// cut card vertices 3x (12 -> 4 per card) with index count unchanged, so
    /// the aggregate demand ratio flipped from 1.2-1.3 i/v to 3.0-3.4 i/v and
    /// the INDEX pool became the binding one: the first deep-LOD session after
    /// indexing hit "index arena full, 560 of 71M free" with 22% of the vertex
    /// pool idle. 1050 MiB verts (34.4M elems) + 420 MiB indices (110.1M)
    /// provisions ~3.2 i/v, matching the measured post-indexing mix, roughly
    /// 2.2x the measured working set on BOTH pools at once. The patch CACHE
    /// ceiling (planet_chunks::PATCH_CACHE_MAX_BYTES) sits BELOW this total so
    /// graceful LRU eviction, not arena overflow, is the limiter.
    fn capacities(device: &wgpu::Device) -> (u32, u32) {
        let max_buf = device.limits().max_buffer_size;
        let vert_bytes = (1050u64 * 1024 * 1024).min(max_buf);
        let idx_bytes = (420u64 * 1024 * 1024).min(max_buf);
        let vcap = (vert_bytes / std::mem::size_of::<Vertex>() as u64) as u32;
        let icap = (idx_bytes / 4) as u32;
        (vcap, icap)
    }

    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, layout: &wgpu::BindGroupLayout) -> Self {
        let most = Self::capacities(device);
        let (vcap, icap) = (((START_BYTES.0 / std::mem::size_of::<Vertex>() as u64) as u32).min(most.0), ((START_BYTES.1 / 4) as u32).min(most.1));
        log::info!(
            "[PatchArena] created: {} MB vertices ({}M) + {} MB indices ({}M), instance cap {}",
            vcap as u64 * std::mem::size_of::<Vertex>() as u64 / (1024 * 1024),
            vcap / 1_000_000,
            icap as u64 * 4 / (1024 * 1024),
            icap / 1_000_000,
            MAX_PATCH_DRAWS,
        );
        let vertex_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Patch Arena Vertices"),
            size: vcap as u64 * std::mem::size_of::<Vertex>() as u64,
            // COPY_SRC: what it holds goes along when it grows.
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let index_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Patch Arena Indices"),
            size: icap as u64 * 4,
            // STORAGE: the tree card cull writes the main view's kept card indices into a range
            // reserved here (renderer/tree_card_cull.rs), so they draw in the patches' own list.
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        });
        // Instance data is a VERTEX buffer (slot 1, step_mode Instance) --
        // attribute fetch respects first_instance in both direct and
        // indirect draws on every backend, unlike the instance_index
        // builtin (broken for indirect on this DX12 adapter).
        let instance_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Patch Instance Data"),
            size: (MAX_PATCH_DRAWS * std::mem::size_of::<PatchInstance>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        // Indirect draw args (increment 2): 20 bytes per patch draw, one
        // multi_draw_indexed_indirect submits them all when the device
        // supports it (the per-draw loop is the fallback).
        let indirect_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Patch Indirect Args"),
            size: (MAX_PATCH_DRAWS * 20) as u64,
            usage: wgpu::BufferUsages::INDIRECT | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let batch_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Patch Batch Uniforms"),
            size: 64, // one mat4x4<f32>
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Patch Batch Bind Group"),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: batch_buf.as_entire_binding(),
            }],
        });
        let mut arena = Self {
            vertex_buf,
            index_buf,
            instance_buf,
            indirect_buf,
            batch_buf,
            bind_group,
            valloc: RangeAlloc::new(vcap),
            ialloc: RangeAlloc::new(icap),
            most,
            least: (vcap, icap),
            held_elsewhere: false,
            overflow_logged: false,
            cards: super::tree_card_cull::CardCull::new(device),
        };
        arena.reserve_card_region(device, queue, super::tree_card_cull::REGION_START);
        arena
    }

    /// Reserve (or grow to) `want` indices of the index buffer for the tree card cull's main view,
    /// at a 256-byte-aligned start (a storage binding's offset rule), within the device's binding
    /// size. Keeps the old range when no free run fits.
    fn reserve_card_region(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, want: u32) {
        let want = want.min(super::tree_card_cull::CardCull::max_region(device)) & !63;
        let (old_start, old_cap) = self.cards.region;
        if want <= old_cap {
            return;
        }
        let Some(raw) = take(device, queue, &mut self.ialloc, &mut self.index_buf, "Patch Arena Indices", self.most.1, want + 64) else {
            log::warn!("[TreeCards] no room for {want} card indices in the patch arena: the cull keeps {old_cap}");
            return;
        };
        let start = (raw + 63) & !63;
        // Hand back the alignment slack on both sides, and the old range.
        self.ialloc.free(raw, start - raw);
        self.ialloc.free(start + want, raw + want + 64 - (start + want));
        if old_cap > 0 {
            self.ialloc.free(old_start, old_cap);
            log::info!("[TreeCards] the main view's card range grew to {want} indices");
        }
        self.cards.region = (start, want);
    }

    /// Allocate arena ranges and upload the geometry. None = arena full
    /// (or geometry empty); the caller falls back to a classic mesh.
    pub fn upload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        vertices: &[Vertex],
        indices: &[u32],
    ) -> Option<PatchSlot> {
        if vertices.is_empty() || indices.is_empty() {
            return None;
        }
        let vstart = match take(device, queue, &mut self.valloc, &mut self.vertex_buf, "Patch Arena Vertices", self.most.0, vertices.len() as u32) {
            Some(s) => s,
            None => {
                self.log_overflow("vertex");
                return None;
            }
        };
        let istart = match take(device, queue, &mut self.ialloc, &mut self.index_buf, "Patch Arena Indices", self.most.1, indices.len() as u32) {
            Some(s) => s,
            None => {
                // Roll back the vertex claim so the arenas never skew.
                self.valloc.free(vstart, vertices.len() as u32);
                self.log_overflow("index");
                return None;
            }
        };
        self.overflow_logged = false;
        queue.write_buffer(
            &self.vertex_buf,
            vstart as u64 * std::mem::size_of::<Vertex>() as u64,
            bytemuck::cast_slice(vertices),
        );
        queue.write_buffer(&self.index_buf, istart as u64 * 4, bytemuck::cast_slice(indices));
        self.cards.records.add(device, queue, vstart, vertices, indices);
        let wanted = self.cards.wanted.get();
        if wanted > self.cards.region.1 {
            self.reserve_card_region(device, queue, wanted.saturating_add(wanted / 2));
        }
        Some(PatchSlot {
            vstart,
            vcount: vertices.len() as u32,
            istart,
            icount: indices.len() as u32,
        })
    }

    pub fn release(&mut self, slot: PatchSlot) {
        self.cards.records.remove(slot.vstart);
        self.valloc.free(slot.vstart, slot.vcount);
        self.ialloc.free(slot.istart, slot.icount);
    }

    fn log_overflow(&mut self, which: &str) {
        if !self.overflow_logged {
            self.overflow_logged = true;
            log::warn!(
                "[PatchArena] {} arena full ({} of {} vertex elems free, {} of {} index elems free) - overflow patches draw on the classic path until eviction frees ranges",
                which,
                self.valloc.free_total(),
                self.valloc.cap(),
                self.ialloc.free_total(),
                self.ialloc.cap(),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It grows by half, by no more than the step at once, by enough for what is asked, and never past the most it may have.
    #[test]
    fn a_full_arena_grows_no_more_than_it_must() {
        let mut a = RangeAlloc::new(1000);
        assert_eq!(a.cap_for(1000, 5000, 800), Some(1000), "there is room");
        a.alloc(990).expect("room");
        assert_eq!([a.cap_for(100, 5000, 800), a.cap_for(100, 5000, 300), a.cap_for(2000, 5000, 300), a.cap_for(100, 1200, 800), a.cap_for(100, 1050, 800)], [Some(1500), Some(1300), Some(3000), Some(1200), None]);
    }

    /// On a graphics card: when a buffer grows, what stood in it stands where it stood, and what was only just written too.
    #[cfg(feature = "native")]
    #[test]
    fn what_the_arena_held_stays_where_it_was() {
        use wgpu::BufferUsages as U;
        let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("patch arena")) else { return };
        let (device, queue) = (&gpu.device, &gpu.queue);
        let mut half = RangeAlloc::new(8);
        let mut buf = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: 32, usage: U::COPY_DST | U::COPY_SRC | U::INDEX, mapped_at_creation: false });
        let mut want = Vec::new();
        for k in 0..6u32 {
            let words = [k * 10 + 1, k * 10 + 2, k * 10 + 3];
            let at = take(device, queue, &mut half, &mut buf, "test", 18, 3).expect("room for six of three");
            assert_eq!(at as usize, want.len(), "each after the one before, however often it grew");
            queue.write_buffer(&buf, at as u64 * 4, bytemuck::cast_slice(&words));
            want.extend(words);
        }
        assert_eq!((buf.size(), take(device, queue, &mut half, &mut buf, "test", 18, 3)), (72, None), "no larger than it may be");
        let back = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: 72, usage: U::COPY_DST | U::MAP_READ, mapped_at_creation: false });
        let mut encoder = device.create_command_encoder(&Default::default());
        encoder.copy_buffer_to_buffer(&buf, 0, &back, 0, 72);
        queue.submit([encoder.finish()]);
        back.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("mapped"));
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        assert_eq!(bytemuck::cast_slice::<u8, u32>(&back.slice(..).get_mapped_range().expect("the readback buffer is mapped")), want);
    }

    #[test]
    fn alloc_free_roundtrip_and_merge() {
        let mut a = RangeAlloc::new(100);
        let x = a.alloc(30).unwrap();
        let y = a.alloc(30).unwrap();
        let z = a.alloc(30).unwrap();
        assert_eq!((x, y, z), (0, 30, 60));
        assert_eq!(a.free_total(), 10);
        // Free the middle, then the first: they must merge into one 60-run.
        a.free(y, 30);
        a.free(x, 30);
        assert_eq!(a.alloc(60), Some(0));
        // Free everything; the whole range must be one run again.
        a.free(0, 60);
        a.free(z, 30);
        assert_eq!(a.free_total(), 100);
        assert_eq!(a.alloc(100), Some(0));
    }

    #[test]
    fn alloc_fails_when_fragmented_but_not_lost() {
        let mut a = RangeAlloc::new(100);
        let x = a.alloc(40).unwrap();
        let _y = a.alloc(40).unwrap();
        a.free(x, 40);
        // 60 free total, but the largest run is 40.
        assert_eq!(a.free_total(), 60);
        assert!(a.alloc(50).is_none());
        assert_eq!(a.alloc(40), Some(0));
    }

    /// `alloc_at` takes exactly the range asked for when it lies inside one free run, splitting the
    /// run around it, and refuses a range that crosses a held one (the own-mesh pool's packing).
    #[test]
    fn alloc_at_takes_exactly_the_range_inside_one_free_run() {
        let mut a = RangeAlloc::new(100);
        assert_eq!(a.alloc(10), Some(0));
        assert!(a.alloc_at(40, 20), "40..60 lies inside the free 10..100");
        assert_eq!(a.free_total(), 70);
        assert_eq!(a.largest_free(), 40, "60..100");
        assert!(!a.alloc_at(5, 10), "5..15 crosses the held 0..10");
        assert!(!a.alloc_at(50, 5), "50..55 is held");
        assert_eq!(a.alloc(30), Some(10), "10..40 is still one run");
        a.free(40, 20);
        assert!(a.alloc_at(40, 60), "40..100 is one run again after the free merged it");
        assert_eq!(a.free_total(), 0);
    }

    #[test]
    fn zero_len_alloc_rejected() {
        let mut a = RangeAlloc::new(10);
        assert!(a.alloc(0).is_none());
        assert_eq!(a.free_total(), 10);
    }

    #[test]
    fn exhaustion_returns_none() {
        let mut a = RangeAlloc::new(10);
        assert_eq!(a.alloc(10), Some(0));
        assert!(a.alloc(1).is_none());
        a.free(0, 10);
        assert_eq!(a.alloc(1), Some(0));
    }

    /// Churn like real patch streaming: interleaved allocs/frees of varied
    /// sizes must never leak elements or corrupt the free list.
    #[test]
    fn churn_never_leaks() {
        let mut a = RangeAlloc::new(10_000);
        let mut live: Vec<(u32, u32)> = Vec::new();
        let mut seed = 0x51F0_A11Cu64;
        let mut rng = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for step in 0..2000 {
            if step % 3 != 2 || live.is_empty() {
                let len = (rng() % 97 + 1) as u32;
                if let Some(s) = a.alloc(len) {
                    // No overlap with any live range.
                    for &(ls, ll) in &live {
                        assert!(s + len <= ls || ls + ll <= s, "overlap at step {step}");
                    }
                    live.push((s, len));
                }
            } else {
                let i = (rng() as usize) % live.len();
                let (s, l) = live.swap_remove(i);
                a.free(s, l);
            }
            let live_total: u32 = live.iter().map(|(_, l)| *l).sum();
            assert_eq!(a.free_total() + live_total, 10_000, "leak at step {step}");
        }
        for (s, l) in live.drain(..) {
            a.free(s, l);
        }
        assert_eq!(a.alloc(10_000), Some(0));
    }
}
