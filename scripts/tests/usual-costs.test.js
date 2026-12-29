// The rigs read what a picture usually costs, not the average the rig's own screenshot sits in (scripts/lib/usual-costs.js).
const test = require("node:test");
const assert = require("node:assert");
const { usualCosts, LEAST } = require("../lib/usual-costs.js");

const drop = (pictures) => ({
  frame_ms: 63.4,
  gpu_ms: { "gpu.scene": 30 },
  cpu_ms: { "cpu.span.tail": 7.2 },
  thread_ms: {},
  vram_bytes: { "vram.meshes": 1 },
  usual: { pictures, frame_ms: 44.4, gpu_ms: { "gpu.scene": 29 }, cpu_ms: { "cpu.span.tail": 0 }, thread_ms: { "cpu.span.ecs": 1 } },
});

test("the usual costs take the place of the averages, and the rest stays", () => {
  const c = usualCosts(drop(120));
  assert.deepStrictEqual([c.frame_ms, c.gpu_ms["gpu.scene"], c.cpu_ms["cpu.span.tail"], c.thread_ms["cpu.span.ecs"], c.vram_bytes["vram.meshes"]], [44.4, 29, 0, 1, 1]);
});

test("too few pictures, an older build's file or none is given back as it is", () => {
  assert.strictEqual(usualCosts(drop(LEAST - 1)).frame_ms, 63.4);
  const old = drop(120);
  delete old.usual;
  assert.strictEqual(usualCosts(old), old);
  assert.strictEqual(usualCosts(null), null);
});
