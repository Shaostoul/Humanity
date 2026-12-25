// The website's press-and-hold control (web/shared/hold-confirm.js), held down and, with Settings' "Press once
// instead of holding", pressed once.   Run: node --test scripts/tests/hold-confirm.test.js

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const WEB = process.env.HOS_WEB_DIR || path.join(__dirname, "..", "..", "web");

/** One control of a second on a page whose stored settings are `settings`, and a clock to turn by hand. */
function control(settings) {
  const on = {};
  const classes = new Set();
  const el = {
    style: { setProperty() {} },
    classList: { add: (c) => classes.add(c), remove: (c) => classes.delete(c) },
    setPointerCapture() {},
    addEventListener: (type, fn) => { (on[type] = on[type] || []).push(fn); },
  };
  let frame = null, now = 0, fired = 0;
  const ctx = {
    document: { readyState: "loading", addEventListener() {} },
    localStorage: { getItem: () => settings },
    requestAnimationFrame: (fn) => { frame = fn; return 1; },
    cancelAnimationFrame: () => { frame = null; },
  };
  ctx.window = ctx;
  vm.createContext(ctx);
  vm.runInContext(fs.readFileSync(path.join(WEB, "shared", "hold-confirm.js"), "utf8"), ctx);
  ctx.holdToConfirm(el, { seconds: 1, onConfirm: () => { fired++; } });
  const send = (type) => { for (const fn of on[type] || []) fn({ button: 0, pointerId: 1, preventDefault() {} }); };
  return {
    down: () => send("pointerdown"),
    // A browser sends these after a press, and `click` alone for the Enter key.
    up: () => { send("pointerup"); send("lostpointercapture"); send("click"); },
    enter: () => send("click"),
    wait: (ms) => { for (let t = 0; t <= ms; t += 50) { now += 50; const f = frame; frame = null; if (f) f(now); } },
    fired: () => fired,
    going: () => classes.has("holding"),
  };
}

test("held for its time it fires once; let go early, never", () => {
  for (const settings of [null, "{}", '{"press-once":false}', "not json"]) {
    const c = control(settings);
    c.down(); c.wait(500); c.up(); c.wait(3000);
    assert.equal(c.fired(), 0, "let go early");
    c.down(); c.wait(1200); c.up(); c.wait(3000);
    assert.equal(c.fired(), 1, "held for its second");
    c.enter(); c.wait(3000);
    assert.equal(c.fired(), 1, "a click alone does nothing");
  }
});

test("pressed once it runs by itself, and a second press stops it", () => {
  const c = control('{"press-once":true}');
  c.down(); c.up();
  assert.ok(c.going(), "one press starts it");
  c.wait(500); c.down(); c.up(); c.wait(3000);
  assert.equal(c.fired(), 0, "a second press stops it");
  c.down(); c.up(); c.wait(3000);
  assert.equal(c.fired(), 1);
  assert.ok(!c.going(), "and it is over");
  c.enter(); c.wait(3000);
  assert.equal(c.fired(), 2, "the Enter key starts it too");
});
