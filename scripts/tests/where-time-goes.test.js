// scripts/where-time-goes.js and the sampling half of scripts/stackdump/hos-stackdump.rs (2027-01-01).
//
// What would make it a check that cannot fail: shares that add up whatever the stacks say. So a real program whose split is known
// (three quarters of its time in one function, one quarter in another) is looked at while it runs, and both must come out.
// RED, 2027-01-01: with the program's own table of functions not asked, every look ended in one name, "__ImageBase" at 100 percent.
"use strict";

const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const path = require("path");
const { spawn, spawnSync } = require("child_process");
const W = require("../where-time-goes.js");

test("a symbol is said as one reads it, in both ways Rust writes them", () => {
  assert.strictEqual(W.plain("HumanityOS.exe!_ZN4core3ptr4read17h0123456789abcdefE"), "core::ptr::read");
  assert.strictEqual(W.plain("HumanityOS.exe!_RNvNtCs1a2b3_4core3ptr4read"), "core::ptr::read");
  assert.strictEqual(W.plain("HumanityOS.exe!engine::frame::step"), "engine::frame::step");
  assert.strictEqual(W.plain("ntdll.dll!NtWaitForSingleObject"), "ntdll.dll!NtWaitForSingleObject");
  assert.strictEqual(W.plain("HumanityOS.exe!?1a40~_ZN4core3ptr4read17h0123456789abcdefE"), "?1a40~core::ptr::read");
});

test("a function is counted once a look, with what it calls and by itself, and under another alone", () => {
  const rows = W.looks("hos-stackdump: 10 looks\na.exe!main;a.exe!draw;a.exe!draw;a.exe!sort 6\na.exe!main;a.exe!sort 3\na.exe!main 1\n");
  const s = W.shares(rows, null);
  assert.deepStrictEqual([s.total, s.all.get("main"), s.all.get("draw"), s.all.get("sort")], [10, 10, 6, 9]);
  assert.deepStrictEqual([s.own.get("main"), s.own.get("draw"), s.own.get("sort")], [1, undefined, 9]);
  const d = W.shares(rows, "draw");
  assert.deepStrictEqual([d.total, d.all.get("main"), d.all.get("sort")], [6, undefined, 6]);
});

const supported = process.platform === "win32" && process.arch === "x64";
test("a program that spends three quarters of its time in one function is seen to", { skip: !supported && "x86-64 Windows only" }, async () => {
  const dir = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hum_time_goes_"));
  let child = null;
  try {
    const exe = path.join(dir, "busy.exe");
    const b = spawnSync("rustc", ["--edition", "2021", "-O", "-C", "debuginfo=line-tables-only", path.join(__dirname, "fixtures", "where-time-goes", "busy.rs"), "-o", exe], { encoding: "utf8", windowsHide: true });
    assert.strictEqual(b.status, 0, b.stderr);
    child = spawn(exe, [], { stdio: "ignore", windowsHide: true });
    await new Promise((r) => setTimeout(r, 300));
    const d = require("../lib/stack-dump.js").dumperExe();
    assert.ok(d.ok, d.error);
    const r = spawnSync(d.exe, [String(child.pid), "--sample", "300", "--every", "10"], { encoding: "utf8", windowsHide: true });
    assert.strictEqual(r.status, 0, r.stderr);
    const s = W.shares(W.looks(r.stdout), null);
    const share = (f) => (s.all.get(f) || 0) / s.total;
    assert.ok(s.total > 200, r.stdout.slice(0, 400));
    assert.ok(share("busy::picture") > 0.98, `picture ${share("busy::picture")}`);
    assert.ok(Math.abs(share("busy::heavy") - 0.75) < 0.1, `heavy ${share("busy::heavy")}`);
    assert.ok(Math.abs(share("busy::light") - 0.25) < 0.1, `light ${share("busy::light")}`);
    // Another of its threads, asked for by name, and one it has not got.
    const look = (who) => spawnSync(d.exe, [String(child.pid), "--sample", "60", "--every", "10", "--thread", who], { encoding: "utf8", windowsHide: true });
    const helper = W.shares(W.looks(look("helper 0").stdout), null);
    assert.ok((helper.all.get("busy::light") || 0) > 0.95 * helper.total && !helper.all.get("busy::heavy"), JSON.stringify([...helper.all]));
    assert.match(look("helper 7").stderr, /no thread is called "helper 7"/);
    assert.strictEqual(child.exitCode, null, "the program runs on");
  } finally {
    if (child) child.kill();
    await new Promise((r) => setTimeout(r, 300));
    fs.rmSync(dir, { recursive: true, force: true, maxRetries: 20, retryDelay: 250 });
  }
});
