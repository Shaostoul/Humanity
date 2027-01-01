// scripts/sccache-measure.js (`just sccache-measure`, 2026-12-20): the shadow workspace it measures in
// must be the real one's dependency graph, or every number it prints is about some other build.
//
// - makeShadow on this checkout, read by cargo itself:
//   - anywhere (CI too): the same members, libraries and build scripts. Seen red 2026-12-20 with the
//     root build.rs stub taken out, which the first measurement's shadow lacked.
//   - where the registry holds the lockfile's crates (not CI's clean checkout, which skips it): the
//     full resolve, offline, with the same packages, features and dependency edges. Seen red
//     2026-12-20 with the member manifests' copy taken out and with vendor\ left out ("cargo reads
//     the shadow": the patched crates no longer resolve).
// - The --timings reader, summary and the longest-units table on a small cargo-shaped report.
"use strict";
const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const path = require("path");
const { spawnSync } = require("child_process");
const M = require("../sccache-measure.js");

const ROOT = path.resolve(__dirname, "..", "..");

function metadata(dir, extra = []) {
  const r = spawnSync("cargo", ["metadata", "--format-version", "1", "--offline", "--features", "native", ...extra], {
    cwd: dir,
    encoding: "utf8",
    maxBuffer: 1 << 28,
    env: { ...process.env, CARGO_TERM_COLOR: "never" },
  });
  return r;
}

// Without the registry's copies of the lockfile's crates (CI's clean checkout keeps no cargo cache)
// the full resolve cannot run offline; the members-only check below still runs there.
const NO_REGISTRY = /offline|not been downloaded|no matching package|failed to (load|download)|unable to update/i;

test("the shadow workspace has every member, its manifest and its targets (no registry needed)", () => {
  const dir = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hos-sccache-shadow-"));
  try {
    M.makeShadow(ROOT, dir);
    // The targets `cargo test --lib` compiles: each library and build script (integration tests,
    // examples and bins found by their folders are not built by it, so the shadow leaves them out).
    const built = (p) => p.targets.filter((x) => x.kind.some((k) => /lib|custom-build/.test(k))).map((x) => x.name).sort().join(",");
    const names = (r) => JSON.parse(r.stdout).packages.map((p) => `${p.name} ${p.version} ${built(p)}`).sort();
    const real = metadata(ROOT, ["--no-deps"]);
    assert.strictEqual(real.status, 0, real.stderr);
    const shadow = metadata(dir, ["--no-deps"]);
    assert.strictEqual(shadow.status, 0, `cargo reads the shadow: ${shadow.stderr}`);
    assert.deepStrictEqual(names(shadow), names(real), "the same members, libraries and build scripts");
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test("the shadow workspace resolves to the real workspace's packages, features and dependencies", (t) => {
  const dir = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hos-sccache-shadow-"));
  try {
    const members = M.makeShadow(ROOT, dir);
    assert.ok(members.length >= 2, `members read from the root Cargo.toml: ${members}`);
    assert.deepStrictEqual(fs.readFileSync(path.join(dir, "Cargo.lock")), fs.readFileSync(path.join(ROOT, "Cargo.lock")), "the same lockfile");
    const real = metadata(ROOT);
    if (real.status !== 0 && NO_REGISTRY.test(real.stderr)) {
      t.skip("this machine's cargo registry lacks the lockfile's crates, so nothing resolves offline (CI's clean checkout)");
      return;
    }
    assert.strictEqual(real.status, 0, real.stderr);
    const shadow = metadata(dir);
    assert.strictEqual(shadow.status, 0, `cargo reads the shadow: ${shadow.stderr}`);
    const shape = (out) => {
      const m = JSON.parse(out);
      const rel = (id) => {
        const p = m.packages.find((x) => x.id === id);
        return `${p.name} ${p.version}`;
      };
      return {
        packages: m.packages.map((p) => `${p.name} ${p.version}`).sort(),
        resolved: m.resolve.nodes.map((n) => `${rel(n.id)} [${n.features.slice().sort().join(",")}] -> ${n.deps.map((d) => rel(d.pkg)).sort().join(",")}`).sort(),
      };
    };
    const a = shape(real.stdout);
    const b = shape(shadow.stdout);
    assert.deepStrictEqual(b.packages, a.packages, "the same packages");
    assert.deepStrictEqual(b.resolved, a.resolved, "the same features and dependency edges");
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test("targetPaths and workspaceMembers read what a manifest names", () => {
  assert.deepStrictEqual(M.workspaceMembers('[workspace]\nmembers = [".", "crates/a", \'crates/b\']\n'), [".", "crates/a", "crates/b"]);
  assert.throws(() => M.workspaceMembers("[package]\nname = \"x\"\n"), /no `members/);
  assert.deepStrictEqual(M.targetPaths('build = "../repo_root.rs"\n[[bin]]\npath = "src/main.rs"\n[dependencies]\nx = { path = "../x" }\n'), ["../repo_root.rs", "src/main.rs"]);
});

test("the timings reader, summary and longest-units table", () => {
  const dir = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hos-sccache-timings-"));
  try {
    const write = (t, units) => {
      fs.mkdirSync(path.join(dir, t, "cargo-timings"), { recursive: true });
      fs.writeFileSync(path.join(dir, t, "cargo-timings", "cargo-timing-20261220T000000Z.html"), `<html><script>\nconst UNIT_DATA = ${JSON.stringify(units)};\nconst CONCURRENCY_DATA = [];\n</script>`);
    };
    const u = (name, target, start, duration) => ({ name, version: "1.0.0", target, mode: "todo", start, duration });
    write("a", [u("big-sys", " build-script (run)", 10, 200), u("serde", "", 0, 5), u("humanity-core", ' humanity_core "lib" (test)', 210, 3)]);
    write("c", [u("big-sys", " build-script (run)", 10, 198), u("serde", "", 0, 0.5), u("humanity-core", ' humanity_core "lib" (test)', 208, 3)]);
    const A = M.readTimings(path.join(dir, "a"));
    const C = M.readTimings(path.join(dir, "c"));
    assert.strictEqual(A.length, 3);
    assert.strictEqual(M.readTimings(path.join(dir, "missing")), null);
    assert.deepStrictEqual(M.summarize(A), { units: 2, seconds_summed: 205, last_ends_s: 213 }, "our crates are left out of the dependency counts");
    const rows = M.longest([{ units: A }, { units: null }, { units: C }], 2);
    assert.deepStrictEqual(rows.map((r) => r.unit), ["big-sys 1.0.0 build-script (run) todo", "serde 1.0.0 todo"]);
    assert.deepStrictEqual(rows[0].seconds, [200, null, 198]);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});
