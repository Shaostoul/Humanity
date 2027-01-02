// The list of who asks for memory (scripts/who-asks-for-memory.js), from notes written by hand: no game and no build needed.
"use strict";

const test = require("node:test");
const assert = require("node:assert");
const { notes, askers } = require("../who-asks-for-memory.js");

const E = "HumanityOS.exe!";
const grow = `${E}humanity_core::heap_sites::impl$1::realloc|core/heap_sites.rs:150;${E}alloc::raw_vec::RawVecInner::finish_grow<alloc::alloc::Global>|raw_vec/mod.rs:700`;
const frame = `${E}humanity_engine::engine::frame_world_passes::run|engine/frame_world_passes.rs:90;ntdll.dll!RtlUserThreadStart|`;
const TEXT = [
  "pictures 10 lost 0",
  // The same list grown twice, from two chains that differ further out, and a library's own list.
  `grown 20 2097152 0 ${grow};${E}humanity_engine::renderer::Renderer::render_shadow_atlas|renderer/local_shadows.rs:1580;${frame}`,
  `grown 10 8388608 10 ${grow};${E}humanity_engine::renderer::Renderer::render_shadow_atlas|renderer/local_shadows.rs:1580;${E}humanity_engine::engine::other|a.rs:1;${frame}`,
  `new 500 1048576 0 ${grow};${E}wgpu_core::track::buffer::BufferTracker::set_size|track/buffer.rs:9;${E}wgpu_core::device::queue::Queue::submit|queue.rs:8;${E}humanity_engine::renderer::hand_in::FrameQueue::send|renderer/hand_in.rs:70;${frame}`,
  "",
].join("\n");

test("each request counts for the nearest function of our own, with what it had called of the library", () => {
  const list = askers(notes(TEXT)).sort((a, b) => b.bytes - a.bytes);
  assert.strictEqual(list.length, 2);
  const [atlas, send] = list;
  assert.strictEqual(atlas.who, "humanity_engine::renderer::Renderer::render_shadow_atlas");
  assert.strictEqual(atlas.place, "renderer/local_shadows.rs:1580");
  assert.deepStrictEqual([atlas.times, atlas.bytes, atlas.big, atlas.grown], [3, 1048576, 1, 3], "one picture's share of ten");
  assert.strictEqual(atlas.through, "", "the library's own growing of a list is nobody's");
  assert.strictEqual(send.who, "humanity_engine::renderer::hand_in::FrameQueue::send");
  assert.strictEqual(send.through, "wgpu_core::device::queue::Queue::submit", "the function we called, not the one deep inside it");
  assert.deepStrictEqual([send.times, send.grown], [50, 0]);
});

test("another file is refused by its first line", () => {
  assert.throws(() => notes("hos-stackdump: 2500 looks at thread 1\n"), /not the notes/);
});
