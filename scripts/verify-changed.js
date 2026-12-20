#!/usr/bin/env node
// Before a push: run the checks your change touches, not the whole battery (operator, 2026-12-20:
// "Yeah, let's try it and see how things go").
//
//   node scripts/verify-changed.js                 plan, print it, run it         (just verify-changed)
//   node scripts/verify-changed.js --plan          print the plan, run nothing
//   node scripts/verify-changed.js --base <ref>    measure against another ref (default origin/main)
//   node scripts/verify-changed.js --paths a b ... plan for these paths instead of git's (what WOULD
//                                                  a change to src/gui/x.rs run?)
//
// WHY. Six or seven sessions share one PC, and each ran `just verify` before every push: up to 40
// minutes, most of it waiting in the build slot for memory, re-running tests of code the change
// never touched. GitHub's Verify (.github/workflows/verify.yml) runs every member's lib tests on
// every push (about 13 minutes, on Linux) besides check and lints, and a release runs `just verify`
// whole. So before a push only what the change can break runs here; watch the commit's Verify and
// fix a red one at once (CLAUDE.md, "Before a push, run the checks your change touches").
//
// WHAT RUNS. "Changed" is every path that differs from the merge base with origin/main: commits
// not on main, staged, unstaged, deleted and untracked files alike. A stale origin/main only makes
// the list longer (a superset), never shorter; `git fetch` refreshes it.
//   - Always (seconds of node, then two cargo checks): the unreferenced-pub ratchet, the doc path
//     and link checks, CI's other quick node checks (the page list, the Play example, the BIP39
//     lists, the headless walk's route), `just lints`, and the warnings ratchet native and relay.
//   - Lib tests, for the workspace members whose files changed AND every member that depends on
//     one of them (normal, build or dev dependency), read from `cargo metadata`, never a hand list:
//     humanity-engine (src/) depends on nearly every crate, so a change in a crate runs that crate's
//     tests and the engine's; a change only in src/ runs the engine's. Cargo.toml, Cargo.lock,
//     rust-toolchain.toml and vendor/ reach every member: that is a full run, which
//     scripts/lib-tests.js refuses on a tree that already passed and records when it passes.
//   - `just validate-data` when data/ changed.
//   - `just rig-tests` when web/ or scripts/ changed.
//   - The cross-language KATs (vote, mod, pq) when a file one of them reads changed: the files each
//     KAT script names (its join(REPO, ...) paths and the Rust goldens its comments cite), followed
//     through their relative imports, so a new input is picked up without editing this file.
//   - The Library freshness check when a document data/library/catalog.json lists changed (or the
//     shipped copies, the catalog, or the build script).
// Pure node steps run first and all of them run; the cargo steps run after, and once one fails the
// rest are skipped (the same compile error again would only cost another wait in the build slot).
// Exit 1 when anything failed.
//
// What it does NOT cover, on purpose: a data/ file a lib test reads outside the validate-data
// filters (CI's full run catches it), the boot (`just verify-runtime` for renderer, shader or
// startup work), the relay battery (`just verify-relay` after src/relay/ work). `just verify` stays
// the whole battery, for a release.
//
// Tests: scripts/tests/verify-changed.test.js (the plan from fixed path lists; no cargo).

"use strict";

const fs = require("fs");
const path = require("path");
const { spawnSync } = require("child_process");

const ROOT = path.resolve(__dirname, "..");

/** A path as git prints it: forward slashes, relative to the repo root. */
function norm(p) {
  return p.replace(/\\/g, "/").replace(/^\.\//, "");
}

// ── what changed ─────────────────────────────────────────────────────────────────

function git(args, cwd) {
  const r = spawnSync("git", args, { cwd, encoding: "utf8", maxBuffer: 1 << 28 });
  if (r.status !== 0) throw new Error(`git ${args.join(" ")} failed: ${(r.stderr || "").trim()}`);
  return r.stdout;
}

/** Every path that differs from the merge base of HEAD and `base`, plus untracked files.
 *  { paths, mergeBase, baseSha } */
function changedPaths(root, base = "origin/main") {
  const baseSha = git(["rev-parse", "--verify", `${base}^{commit}`], root).trim();
  const mergeBase = git(["merge-base", "HEAD", baseSha], root).trim();
  // Against the working tree: committed, staged and unstaged changes, deletions and renames (both
  // names) in one list.
  const diff = git(["diff", "--name-only", "--no-renames", mergeBase], root);
  const untracked = git(["ls-files", "--others", "--exclude-standard"], root);
  const set = new Set();
  for (const l of (diff + "\n" + untracked).split("\n")) if (l.trim()) set.add(norm(l.trim()));
  return { paths: [...set].sort(), mergeBase, baseSha };
}

// ── the workspace's graph (cargo metadata) ───────────────────────────────────────

/** The members, each { name, dir (repo-relative, "" for the root package), deps: [member names] },
 *  from `cargo metadata --no-deps` JSON. A dependency is another member named with a path
 *  (normal, build or dev: a dev-dependency's change reaches the dependent's tests). */
function membersFromMetadata(meta, root) {
  const ids = new Set(meta.workspace_members);
  const pkgs = meta.packages.filter((p) => ids.has(p.id));
  const byDir = new Map(pkgs.map((p) => [path.resolve(path.dirname(p.manifest_path)).toLowerCase(), p.name]));
  return pkgs.map((p) => {
    const deps = new Set();
    for (const d of p.dependencies || []) {
      if (!d.path) continue;
      const name = byDir.get(path.resolve(d.path).toLowerCase());
      if (name && name !== p.name) deps.add(name);
    }
    return { name: p.name, dir: norm(path.relative(root, path.dirname(p.manifest_path))), deps: [...deps].sort() };
  });
}

function readMembers(root) {
  const r = spawnSync("cargo", ["metadata", "--no-deps", "--format-version", "1"], { cwd: root, encoding: "utf8", maxBuffer: 1 << 28 });
  if (r.status !== 0) throw new Error(`cargo metadata failed:\n${r.stderr}`);
  return membersFromMetadata(JSON.parse(r.stdout), root);
}

// Paths that reach every member: the workspace's own manifest and lock, the toolchain, the patched
// dependencies under vendor/.
const EVERY_MEMBER = [/^Cargo\.toml$/, /^Cargo\.lock$/, /^rust-toolchain(\.toml)?$/, /^vendor\//, /^\.cargo\//];
// The root package's lib tests read src/ and its build script; tests/ holds the std-only lints
// (`just lints` runs them) and data/ has validate-data.
const ROOT_PACKAGE = [/^src\//, /^build\.rs$/];

/** Which members a path changes directly: [names] (empty for none). */
function membersOfPath(p, members) {
  if (EVERY_MEMBER.some((re) => re.test(p))) return members.map((m) => m.name);
  // crates/repo_root.rs is the build script every crate under crates/ shares.
  if (p === "crates/repo_root.rs") return members.filter((m) => m.dir.startsWith("crates/")).map((m) => m.name);
  let best = null;
  for (const m of members) {
    if (m.dir && (p === m.dir || p.startsWith(m.dir + "/")) && (!best || m.dir.length > best.dir.length)) best = m;
  }
  if (best) return [best.name];
  const root = members.find((m) => m.dir === "");
  if (root && ROOT_PACKAGE.some((re) => re.test(p))) return [root.name];
  return [];
}

/** The members to test: those changed, and every member depending on one of them (transitively).
 *  Map name -> why (the changed path, or "depends on <member>"), in the members' order. */
function affectedMembers(paths, members) {
  const why = new Map();
  for (const p of paths) for (const n of membersOfPath(p, members)) if (!why.has(n)) why.set(n, p);
  let grew = true;
  while (grew) {
    grew = false;
    for (const m of members) {
      if (why.has(m.name)) continue;
      const dep = m.deps.find((d) => why.has(d));
      if (dep) {
        why.set(m.name, `depends on ${dep}`);
        grew = true;
      }
    }
  }
  return new Map(members.filter((m) => why.has(m.name)).map((m) => [m.name, why.get(m.name)]));
}

// ── the KATs' inputs and the Library's sources ───────────────────────────────────

const KATS = [
  { id: "vote-kat", script: "scripts/vote-object-kat.mjs" },
  { id: "mod-kat", script: "scripts/mod-object-kat.mjs" },
  { id: "pq-kat", script: "scripts/pq-kat.mjs" },
];

/** Every repo file a script reads or names: its join(REPO, 'a', 'b') paths, the repo paths its
 *  text cites (the Rust goldens: "crates/humanity-protocol/src/object.rs::..."), and, for each .js
 *  or .mjs among them, its relative imports, followed. The script itself included. */
function scriptInputs(root, script) {
  const seen = new Set();
  const queue = [norm(script)];
  while (queue.length) {
    const rel = queue.shift();
    if (seen.has(rel)) continue;
    seen.add(rel);
    if (!/\.(m?js|cjs)$/.test(rel)) continue;
    let text;
    try {
      text = fs.readFileSync(path.join(root, rel), "utf8");
    } catch {
      continue;
    }
    if (rel === norm(script)) {
      for (const m of text.matchAll(/join\(\s*REPO\s*,\s*((?:'[^']*'\s*,?\s*)+)\)/g)) {
        queue.push([...m[1].matchAll(/'([^']*)'/g)].map((x) => x[1]).join("/"));
      }
      for (const m of text.matchAll(/\b((?:crates|src|web|data|scripts)\/[A-Za-z0-9_.\/-]+\.(?:rs|js|mjs|json|hex|html))/g)) queue.push(m[1]);
    }
    // Relative imports, so a KAT's inputs follow the website modules it loads.
    for (const m of text.matchAll(/(?:from\s+|import\(\s*|require\(\s*)['"](\.\.?\/[^'"]+)['"]/g)) {
      queue.push(norm(path.relative(root, path.resolve(path.dirname(path.join(root, rel)), m[1]))));
    }
  }
  return seen;
}

/** The Library's source documents (data/library/catalog.json), repo-relative. */
function librarySources(root) {
  try {
    const cat = JSON.parse(fs.readFileSync(path.join(root, "data", "library", "catalog.json"), "utf8"));
    const out = new Set();
    for (const c of cat.categories || []) for (const d of c.docs || []) if (d.src) out.add(norm(d.src));
    return out;
  } catch {
    return new Set();
  }
}

/** Everything the plan needs to know about the repo, read once. */
function readContext(root, { members } = {}) {
  return {
    members: members || readMembers(root),
    kats: KATS.map((k) => ({ ...k, inputs: scriptInputs(root, k.script) })),
    library: librarySources(root),
  };
}

// ── the plan ─────────────────────────────────────────────────────────────────────

const node = (...a) => ["node", ...a];
const just = (...a) => ["just", ...a];

/** The plan for these changed paths. Pure. { steps: [{ id, title, cmd, cargo, why }], skipped:
 *  [{ id, title, why }] }; why is "always" or the paths (or member reasons) that triggered it. */
function plan(paths, ctx) {
  paths = paths.map(norm);
  const steps = [];
  const skipped = [];
  const always = (id, title, cmd, cargo = false) => steps.push({ id, title, cmd, cargo, why: "always" });
  const when = (id, title, cmd, hits, otherwise, cargo = false) => {
    if (hits.length) steps.push({ id, title, cmd, cargo, why: hits });
    else skipped.push({ id, title, why: otherwise });
  };

  // Seconds of node first: the fastest red.
  always("unreferenced", "unreferenced-pub ratchet", node("scripts/check-unreferenced.js"));
  always("doc-paths", "docs name only files that exist", node("scripts/check-doc-paths.js"));
  always("doc-links", "doc links", node("scripts/check-doc-links.js"));
  always("every-page", "the page list and help match the menu (CI)", node("scripts/gen-every-page.js", "--check"));
  always("play-example", "the website's Play example matches the data (CI)", node("scripts/gen-play-example.js", "--check"));
  always("bip39", "BIP39 word lists in sync (CI)", node("scripts/check-bip39-wordlists.js"));
  always("sim-walk-route", "the headless walk's route from the home data (CI)", node("scripts/sim-walk-route.js", "--out", "target/sim-walk-route.json"));
  always("lints", "just lints", just("lints"));

  when("rig-tests", "just rig-tests", just("rig-tests"), paths.filter((p) => /^(web|scripts)\//.test(p)), "nothing under web/ or scripts/");

  const katHits = new Map();
  for (const k of ctx.kats) {
    const hits = paths.filter((p) => k.inputs.has(p));
    if (hits.length) katHits.set(k, hits);
  }
  if (katHits.size) {
    for (const k of ctx.kats) {
      // All three run when any one is touched: they share the bundle and the encoders, and each
      // takes a second or two.
      steps.push({ id: k.id, title: `just ${k.id}`, cmd: node(k.script), cargo: false, why: [...new Set([...katHits.values()].flat())] });
    }
  } else skipped.push({ id: "kats", title: "the cross-language KATs (vote, mod, pq)", why: "no file a KAT reads changed" });

  const libHits = paths.filter((p) => ctx.library.has(p) || /^data\/library\//.test(p) || p === "scripts/build-library.js" || p === "scripts/check-library-fresh.js");
  when("library-fresh", "the in-app Library matches its sources", node("scripts/check-library-fresh.js"), libHits, "no Library document changed");

  // Cargo last: each can wait in the build slot.
  always("ratchet-native", "warnings ratchet, native", node("scripts/warnings-ratchet.js", "native"), true);
  always("ratchet-relay", "warnings ratchet, relay (CI deploys it)", node("scripts/warnings-ratchet.js", "relay"), true);
  // validate-data builds the test programs (a filtered lib-tests run): after the ratchets, so a
  // compile error costs one wait in the slot, not two.
  when("validate-data", "just validate-data", just("validate-data"), paths.filter((p) => /^data\//.test(p)), "nothing under data/", true);

  const affected = affectedMembers(paths, ctx.members);
  const all = ctx.members.length > 0 && affected.size === ctx.members.length;
  if (affected.size) {
    const cmd = all ? node("scripts/lib-tests.js") : node("scripts/lib-tests.js", ...[...affected.keys()].flatMap((m) => ["--crate", m]));
    // Every member is named (at most a dozen), each with what brought it in.
    const why = [...affected].map(([m, w]) => `${m} (${w})`);
    steps.push({ id: "lib-tests", title: all ? "lib tests, every member (a full run)" : "lib tests", cmd, cargo: true, why, whyAll: true });
  } else skipped.push({ id: "lib-tests", title: "lib tests", why: "no workspace member's files changed" });

  return { steps, skipped };
}

/** The plan as the short block printed first. */
function describe(p, { changed, header }) {
  const lines = [header];
  const show = (why) => {
    if (why === "always") return "always";
    const list = why.slice(0, 3).join(", ");
    return `<- ${list}${why.length > 3 ? ` (+${why.length - 3} more)` : ""}`;
  };
  const alwaysSteps = p.steps.filter((s) => s.why === "always");
  lines.push(`  always:  ${alwaysSteps.map((s) => s.id).join(", ")}`);
  for (const s of p.steps.filter((s) => s.why !== "always")) lines.push(`  ${s.title}  ${s.whyAll ? s.why.join(", ") : show(s.why)}`);
  for (const s of p.skipped) lines.push(`  not run: ${s.title} (${s.why})`);
  if (!changed.length) lines.push("  (no changed paths: only the always-run checks)");
  return lines.join("\n");
}

// ── running it ───────────────────────────────────────────────────────────────────

function run(p, root) {
  const results = [];
  let cargoFailed = null;
  // Node steps first (all of them), cargo steps after.
  const ordered = [...p.steps.filter((s) => !s.cargo), ...p.steps.filter((s) => s.cargo)];
  for (const s of ordered) {
    if (s.cargo && cargoFailed) {
      results.push({ s, status: "skipped" });
      continue;
    }
    console.log(`\n-- verify-changed: ${s.title}: ${s.cmd.join(" ")}`);
    const t0 = Date.now();
    const r = spawnSync(s.cmd[0], s.cmd.slice(1), { cwd: root, stdio: "inherit" });
    const secs = Math.round((Date.now() - t0) / 1000);
    const ok = r.status === 0 && !r.error;
    if (r.error) console.error(`verify-changed: could not start ${s.cmd[0]}: ${r.error.message}`);
    results.push({ s, status: ok ? "ok" : "FAILED", secs });
    if (!ok && s.cargo) cargoFailed = s;
  }
  console.log("\n== verify-changed summary");
  for (const r of results) {
    const tail = r.status === "skipped" ? `(skipped: ${cargoFailed.title} failed first; fix it and run again)` : `${r.secs} s`;
    console.log(`  ${r.status.padEnd(7)} ${r.s.title}  ${tail}`);
  }
  const failed = results.filter((r) => r.status === "FAILED");
  if (failed.length) {
    console.log(`\nverify-changed: FAILED: ${failed.map((r) => r.s.title).join("; ")}.`);
    console.log("Fix what the step above printed, then run `just verify-changed` again. A red here would turn the push's GitHub Verify red too.");
    return 1;
  }
  console.log("\nverify-changed: OK. Push, then watch the commit's Verify on GitHub (`just ci`) and fix a red one at once:");
  console.log("it runs every member's lib tests, which this run did not. A release still runs `just verify` whole.");
  return 0;
}

function main(argv) {
  let base = "origin/main";
  let onlyPlan = false;
  let given = null;
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === "--plan") onlyPlan = true;
    else if (a === "--base" && argv[i + 1]) base = argv[++i];
    else if (a === "--paths") {
      // Everything after --paths is a path.
      given = argv.slice(i + 1).map(norm);
      break;
    } else {
      console.error(`verify-changed: unknown option ${a}. Usage: node scripts/verify-changed.js [--plan] [--base <ref>] [--paths <path>...]`);
      return 2;
    }
  }
  let changed;
  let header;
  if (given) {
    changed = given;
    header = `verify-changed: plan for ${changed.length} given path(s)`;
  } else {
    let c;
    try {
      c = changedPaths(ROOT, base);
    } catch (e) {
      console.error(`verify-changed: could not list the changed paths against ${base} (${e.message}).`);
      console.error("Fetch it (`git fetch origin main`) or name another ref with --base.");
      return 2;
    }
    changed = c.paths;
    header = `verify-changed: ${changed.length} changed path(s) against ${base} (merge base ${c.mergeBase.slice(0, 9)}; \`git fetch\` refreshes ${base})`;
  }
  const p = plan(changed, readContext(ROOT));
  console.log(describe(p, { changed, header }));
  if (onlyPlan) return 0;
  return run(p, ROOT);
}

if (require.main === module) process.exit(main(process.argv.slice(2)));

module.exports = { norm, changedPaths, membersFromMetadata, membersOfPath, affectedMembers, scriptInputs, librarySources, readContext, plan, describe, run, KATS };
