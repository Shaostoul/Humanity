#!/usr/bin/env node
// Before a push: run the checks your change touches, not the whole battery (operator, 2026-12-20:
// "Yeah, let's try it and see how things go").
//
//   node scripts/verify-changed.js                 plan, print it, run it         (just verify-changed)
//   node scripts/verify-changed.js --plan          print the plan, run nothing
//   node scripts/verify-changed.js --base <ref>    measure against another ref (default origin/main)
//   node scripts/verify-changed.js --paths a b ... plan for these paths instead of git's (what WOULD
//                                                  a change to src/gui/x.rs run?)
//   node scripts/verify-changed.js --part scripts  one of three parts (scripts, data, tests), for three
//                                                  machines side by side (.github/workflows/changed.yml)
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
//   - Always (seconds of node): the unreferenced-pub ratchet, the doc path and link checks, CI's
//     other quick node checks (the page list, the website's example of the game, the BIP39 lists,
//     the headless walk's route) and `just lints`.
//   - The warnings ratchet for the relay (one cargo check of the whole workspace), when the
//     change can alter what rustc says (ratchetHits): Rust source, a manifest, the toolchain, cargo's
//     config, vendor/, the ratchet itself, or a path that is gone, since an include_str! of a deleted
//     file stops the build. A document, a data file, a page or a script adds no warning, and the
//     check waits in the build slot for memory (2026-12-21: a docs push stood 50 minutes there).
//     The app's own count (native) is GitHub's since 2026-12-22, on a Windows machine on every push
//     (verify.yml, native-warnings-windows), and runs here only in `just verify`, before a release:
//     its two compiles of about 9.5 GB kept every session waiting. The plan says so each time.
//   - Lib tests, for the workspace members whose files changed AND every member that depends on
//     one of them (normal, build or dev dependency), read from `cargo metadata`, never a hand list:
//     humanity-engine (src/) depends on nearly every crate, so a change in a crate runs that crate's
//     tests and the engine's; a change only in src/ runs the engine's. Cargo.toml, Cargo.lock,
//     rust-toolchain.toml and vendor/ reach every member: that is a full run, which
//     scripts/lib-tests.js refuses on a tree that already passed and records when it passes.
//     A changed data/ file brings in the members whose sources name it, or name its folder where
//     they read the folder whole (section "the members whose lib tests read a data file" below).
//   - `just validate-data` when data/ changed.
//   - `just rig-tests` when web/ or scripts/ changed, or a data/ file a script names (or whose
//     folder a script reads whole).
//   - The cross-language KATs (vote, mod, pq) when a file one of them reads changed: the files each
//     KAT script names (its join(REPO, ...) paths and the Rust goldens its comments cite), followed
//     through their relative imports, so a new input is picked up without editing this file.
//   - The Library freshness check when a document data/library/catalog.json lists changed (or the
//     shipped copies, the catalog, or the build script).
// Pure node steps run first and all of them run; the cargo steps run after, and once one fails the
// rest are skipped (the same compile error again would only cost another wait in the build slot).
// Exit 1 when anything failed.
//
// What it does NOT cover, on purpose: a data/ file a lib test reaches without its source naming
// the file or its folder (through another data file that names it, or a folder scan helper called
// from another source file: CI's full run catches it), a data/ file only web/ code names that a
// rig test loads (web/ is not searched), the boot (`just verify-runtime` for renderer, shader or
// startup work), the relay battery (`just verify-relay` after src/relay/ work). `just verify`
// stays the whole battery, for a release.
//
// Tests: scripts/tests/verify-changed.test.js (the plan from fixed path lists; no cargo).

"use strict";

const fs = require("fs");
const path = require("path");
const { spawnSync } = require("child_process");
const { membersOf } = require("./lib/lib-test-programs");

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

/** The members that have lib tests (membersOf, the list lib-tests.js takes names from), each
 *  { name, dir (repo-relative, "" for the root package), deps: [member names] }, from `cargo metadata
 *  --no-deps` JSON. A dependency is another member named with a path (normal, build or dev: a dev-dependency's
 *  change reaches the dependent's tests). */
function membersFromMetadata(meta, root) {
  const tested = new Set(membersOf(meta));
  const pkgs = meta.packages.filter((p) => tested.has(p.name));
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

/** The members to test: those changed, those whose sources name a changed data file (`readers`,
 *  dataReaders below; optional), and every member depending on one of them (transitively). Map
 *  name -> why (the changed path, "data/x.ron (named in src/a.rs)", or "depends on <member>"), in
 *  the members' order. */
function affectedMembers(paths, members, readers = () => new Map()) {
  const why = new Map();
  const byData = readers(paths);
  const isMember = new Set(members.map((m) => m.name));
  for (const p of paths) {
    for (const n of membersOfPath(p, members)) if (!why.has(n)) why.set(n, p);
    for (const r of byData.get(p) || []) {
      // RIG_TESTS reads data too, but it is no member: plan() runs it as its own step.
      if (why.has(r.member) || !isMember.has(r.member)) continue;
      why.set(r.member, readerNote(p, r));
    }
  }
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

// ── the members whose lib tests read a data file ─────────────────────────────────
//
// A data file is code for every test that reads it. On 2026-12-20 06c75e6b4 gave
// data/machines/home_cell.ron a Food loop, and the engine's where_you_live_in_words, which loads
// that file and asserted it had no loops, went red on GitHub's Verify; this plan's answer for a
// data/ path was validate-data and no lib tests. So a changed file under data/ (except
// data/library/, which has the Library check) brings in the lib tests of every member whose source
// names it, and their dependents as for code. "Names it" is searched in what a member's lib tests
// compile, its src/ (the *_tests.rs files and tests/ folders inside it included) and its build.rs,
// never the root's tests/ (std-only lints that `just lints` runs on every change):
//   - its file name, anywhere: a string, a comment, an include_str!. "home_cell.ron",
//     "machines/home_cell.ron" and "/data/machines/home_cell.ron" name it; "my_home_cell.ron" and
//     "home_cell.ron.orig" do not.
//   - its folder, for the loaders that read a folder whole (read_dir) or a file in it by a computed
//     name, and so name no file:
//       in any source file, a computed name in it: data/<folder>/{...}, "<folder>/{...}", or
//       .join("<folder>").join(<not a string>) ("homes" in .join("homes").join(format!(..)));
//       in a source file that scans folders (read_dir, WalkDir, glob), the folder named:
//       data/<folder> anywhere (a comment or an expect message citing it), a path string naming it
//       or its tail ("music/genres", "ship/orders"), or one word as a path piece: .join("genres"),
//       a `const ..: &str = "homes"`, an element of a list it walks (`for d in ["moods", ...]`).
// Only the changed file's own folder counts, never a parent: "music" and "fonts" are named in some
// scanning file for unrelated reasons, and every sample and font would run the engine's tests. A
// folder word anywhere else does not count either: measured 2026-12-20, one-word strings in
// scanning files were mostly JSON keys, role names and page ids ("server", "items", "admin"), and
// a folder word in a file that scans nothing ("wallet", "site") was a page name.
// The node rig tests read data too, and GitHub's Verify runs them on every push (its tooling job
// runs `just rig-tests`; its check job help-topics.test.js and game-example.test.js over
// data/help/topics.json and data/game_example.json). So the same search runs over scripts/ (its
// .js, .mjs and .cjs, not node_modules), as one more reader named "rig-tests": a changed data file
// a script names, or whose folder a script reads whole (data/<folder> or path.join(.., 'data',
// '<folder>') in a file that calls readdir), runs `just rig-tests`.
// One plain recursive read of the members' sources and the scripts in node, only when a data/ path
// changed (under a second for their 60 MB; a change with no data/ path pays nothing).

const SCANS_FOLDERS = /read_dir|readdir|WalkDir|walkdir|\bglob\(/;
// The reader that stands for `just rig-tests` (scripts/**/*.js): not a workspace member.
const RIG_TESTS = "rig-tests";
// A folder as a script joins it: path.join(ROOT, 'data', 'music', 'styles') is data/music/styles.
// Only a join that ends with its strings: path.join(ROOT, 'data', 'music', d) reads below it.
const JS_DATA_PIECES = /['"]data['"]\s*,\s*((?:['"][A-Za-z0-9_\-.]+['"]\s*,\s*)*['"][A-Za-z0-9_\-.]+['"])\s*\)/g;
const PATH_CHARS = "A-Za-z0-9_\\-.\\\\/";
const DATA_MENTION = /(?<![A-Za-z0-9_\-])data[\\/]+([A-Za-z0-9_\-.\\/]*[A-Za-z0-9_\-])/g;
// Folders a computed name is read in (any source file).
const COMPUTED_IN_DATA = /(?<![A-Za-z0-9_\-])data[\\/]+([A-Za-z0-9_\-\\/]+?)[\\/]+\{/g;
const COMPUTED = [new RegExp(`"([${PATH_CHARS}]+?)[\\\\/]+\\{[^"\\n]*"`, "g"), new RegExp(`\\.join\\(\\s*"([${PATH_CHARS}]+)"\\s*\\)\\s*\\.join\\(\\s*[^"\\s]`, "g")];
// Folders named in a file that scans folders: a path string with a slash, or one word as a path
// piece. A list it walks is found whole (LIST_WALKED), then its strings (LIST_STRING).
const NAMED_IN_SCAN = [
  new RegExp(`"([${PATH_CHARS}]*[A-Za-z0-9_\\-][\\\\/]+[${PATH_CHARS}]+)"`, "g"),
  new RegExp(`\\.join\\(\\s*"([${PATH_CHARS}]+)"\\s*\\)`, "g"),
  new RegExp(`\\bconst\\s+[A-Z0-9_]+\\s*:\\s*&(?:'static\\s+)?str\\s*=\\s*"([${PATH_CHARS}]+)"`, "g"),
];
const LIST_WALKED = /\bfor\s+[A-Za-z0-9_(), ]+?\s+in\s+&?\[([^\]]*)\]/g;
const LIST_STRING = new RegExp(`"([${PATH_CHARS}]+)"`, "g");
// Where a file name ends: no name character after it, nor a dot or dash going on into one
// ("cell.ron.orig" and "cell.ron-old" are other names; the dot in "cell.ron." ends a sentence).
const NAME_END = "(?![A-Za-z0-9_]|[.\\-][A-Za-z0-9_])";
const NAME_CHAR = /[A-Za-z0-9_.\-]/;

/** A changed path the data rule asks about: under data/, but not data/library/ (the Library check
 *  has those). */
function isDataPath(p) {
  return /^data\//.test(p) && !/^data\/library\//.test(p);
}

/** A folder or file as the index keys it: forward slashes, no ./ or trailing slash. Case counts:
 *  GitHub's Verify runs on Linux, where the app folder's name, HumanityOS, is not the folder
 *  data/how_to/humanityos/ (and matching them as one brought the core in for every how-to). */
function dataKey(s) {
  return s.replace(/[\\/]+/g, "/").replace(/^\.\//, "").replace(/\/$/, "");
}

/** The .rs files a member's lib tests compile, repo-relative and sorted: everything under its src/,
 *  and its build.rs. */
function memberSourceFiles(root, member) {
  const out = [];
  const walk = (rel) => {
    let entries;
    try {
      entries = fs.readdirSync(path.join(root, rel), { withFileTypes: true });
    } catch {
      return;
    }
    for (const e of entries) {
      const r = `${rel}/${e.name}`;
      if (e.isDirectory()) walk(r);
      else if (e.name.endsWith(".rs")) out.push(r);
    }
  };
  const base = member.dir ? `${member.dir}/` : "";
  walk(`${base}src`);
  if (fs.existsSync(path.join(root, `${base}build.rs`))) out.push(`${base}build.rs`);
  return out.sort();
}

/** The scripts the rig tests run and load: scripts/**\/*.{js,mjs,cjs}, not node_modules,
 *  repo-relative and sorted. All of them, not only the ones a test loads: one a test spawns by its
 *  path is not an import to follow, and a script too many costs one rig-tests run, a script too few
 *  a red Verify. Except this file: its comments cite data paths and folders as examples of the
 *  rule, and it reads none of them (it reads only data/library/catalog.json, which the Library
 *  check has). */
function scriptSourceFiles(root) {
  const out = [];
  const walk = (rel) => {
    let entries;
    try {
      entries = fs.readdirSync(path.join(root, rel), { withFileTypes: true });
    } catch {
      return;
    }
    for (const e of entries) {
      const r = `${rel}/${e.name}`;
      if (e.isDirectory()) {
        if (e.name !== "node_modules") walk(r);
      } else if (/\.(m?js|cjs)$/.test(e.name) && r !== "scripts/verify-changed.js") out.push(r);
    }
  };
  walk("scripts");
  return out.sort();
}

/** A changed data path's parts: { name: "home_cell.ron", dirs: ["machines"] }, under
 *  data/. */
function dataParts(p) {
  const parts = dataKey(p.slice("data/".length)).split("/");
  return { name: parts[parts.length - 1], dirs: parts.slice(0, -1) };
}

/** One pass over every reader's sources for the changed data paths `asked`: { names, folders,
 *  tails }, each Map key -> Map reader -> [files]. A reader is a member ({ name, dir }: its
 *  memberSourceFiles) or { name, files }. names: the asked files' names, each found at its
 *  extension and read back to where the name starts (so "my_home_cell.ron" is not "home_cell.ron");
 *  folders: data/<path> mentions; tails: whole path strings, each a possible end of an asked
 *  folder. Only keys an asked path can match are kept. */
function dataIndex(root, members, asked) {
  const wanted = new Set();
  const wantedFolders = new Set();
  for (const p of asked) {
    const { name, dirs } = dataParts(p);
    wanted.add(name);
    for (let i = 0; i < dirs.length; i++) wantedFolders.add(dirs.slice(i).join("/"));
  }
  // A name with an extension is found by it (one cheap search for all of them); one without
  // (LICENSE) or with only one (.gitkeep) is searched whole.
  const hasExt = (n) => /^[^.].*\.[A-Za-z0-9]+$/.test(n);
  const exts = [...new Set([...wanted].filter(hasExt).map((n) => n.slice(n.lastIndexOf(".") + 1)))];
  const atExt = exts.length ? new RegExp(`\\.(?:${exts.join("|")})${NAME_END}`, "g") : null;
  const whole = [...wanted].filter((n) => !hasExt(n)).map((n) => new RegExp(`(?<![A-Za-z0-9_.\\-])${n.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}${NAME_END}`, "g"));

  const names = new Map();
  const folders = new Map();
  const tails = new Map();
  const add = (map, key, member, file) => {
    let byMember = map.get(key);
    if (!byMember) map.set(key, (byMember = new Map()));
    let files = byMember.get(member);
    if (!files) byMember.set(member, (files = []));
    if (files[files.length - 1] !== file) files.push(file);
  };
  const addName = (name, member, file) => {
    if (wanted.has(name)) add(names, name, member, file);
  };
  const addFolder = (map, raw, member, file) => {
    const key = dataKey(raw);
    if (wantedFolders.has(key)) add(map, key, member, file);
  };
  for (const m of members) {
    for (const file of m.files || memberSourceFiles(root, m)) {
      let text;
      try {
        text = fs.readFileSync(path.join(root, file), "utf8");
      } catch {
        continue;
      }
      if (atExt) {
        for (const x of text.matchAll(atExt)) {
          let s = x.index;
          while (s > 0 && NAME_CHAR.test(text[s - 1])) s--;
          // Leading dots are punctuation ("...home_cell.ron"); a dotfile is searched whole.
          addName(text.slice(s, x.index + x[0].length).replace(/^\.+/, ""), m.name, file);
        }
      }
      for (const re of whole) for (const x of text.matchAll(re)) addName(x[0], m.name, file);
      if (!wantedFolders.size) continue;
      for (const x of text.matchAll(COMPUTED_IN_DATA)) addFolder(folders, x[1], m.name, file);
      for (const re of COMPUTED) for (const x of text.matchAll(re)) addFolder(tails, x[1], m.name, file);
      if (!SCANS_FOLDERS.test(text)) continue;
      for (const x of text.matchAll(DATA_MENTION)) addFolder(folders, x[1], m.name, file);
      for (const re of NAMED_IN_SCAN) for (const x of text.matchAll(re)) addFolder(tails, x[1], m.name, file);
      for (const list of text.matchAll(LIST_WALKED)) for (const x of list[1].matchAll(LIST_STRING)) addFolder(tails, x[1], m.name, file);
      for (const x of text.matchAll(JS_DATA_PIECES)) addFolder(folders, [...x[1].matchAll(/['"]([^'"]+)['"]/g)].map((y) => y[1]).join("/"), m.name, file);
    }
  }
  return { names, folders, tails };
}

/** For a changed data path: the members whose sources name it, each { member, file (the first
 *  that names it), more (how many other files do), how: "named" or "folder" }, in the members'
 *  order. A member naming the file itself is reported for that, over its folder. */
function dataReadersOf(p, index, members) {
  const { name, dirs } = dataParts(p);
  const byName = index.names.get(name) || new Map();
  const byFolder = new Map();
  const merge = (hits) => {
    for (const [member, files] of hits || []) byFolder.set(member, [...new Set([...(byFolder.get(member) || []), ...files])].sort());
  };
  if (dirs.length) {
    merge(index.folders.get(dirs.join("/")));
    // The folder's own path and each tail of it: "music/genres", then "genres".
    for (let i = 0; i < dirs.length; i++) merge(index.tails.get(dirs.slice(i).join("/")));
  }
  const out = [];
  for (const m of members) {
    const named = byName.get(m.name);
    const scanned = byFolder.get(m.name);
    if (named) out.push({ member: m.name, file: named[0], more: named.length - 1, how: "named" });
    else if (scanned) out.push({ member: m.name, file: scanned[0], more: scanned.length - 1, how: "folder" });
  }
  return out;
}

/** How a reader came to read data path p, as the plan prints it: "data/x.ron (named in src/a.rs and
 *  2 more files)" or "data/q/x.ron (its folder, read whole, named in src/b.rs)". */
function readerNote(p, r) {
  const more = r.more ? ` and ${r.more} more file${r.more === 1 ? "" : "s"}` : "";
  return `${p} (${r.how === "named" ? "named" : "its folder, read whole, named"} in ${r.file}${more})`;
}

/** dataReaders(paths) for this workspace: Map changed data path -> its readers (dataReadersOf):
 *  the members, then RIG_TESTS for scripts/. The sources are read only when a data path is among
 *  `paths`. */
function dataReaders(root, members) {
  return (paths) => {
    const asked = [...new Set(paths.map(norm).filter(isDataPath))];
    if (!asked.length) return new Map();
    const readers = [...members, { name: RIG_TESTS, files: scriptSourceFiles(root) }];
    const index = dataIndex(root, readers, asked);
    return new Map(asked.map((p) => [p, dataReadersOf(p, index, readers)]));
  };
}

/** Everything the plan needs to know about the repo, read once (the data index when asked). */
function readContext(root, { members } = {}) {
  members = members || readMembers(root);
  return {
    members,
    kats: KATS.map((k) => ({ ...k, inputs: scriptInputs(root, k.script) })),
    library: librarySources(root),
    dataReaders: dataReaders(root, members),
    gone: (p) => !fs.existsSync(path.join(root, p)),
  };
}

// ── the plan ─────────────────────────────────────────────────────────────────────

/** The changed paths that can alter what rustc says: a warning gained or lost, or a build that no
 *  longer compiles. `gone(p)` is whether the path is no longer there: any file a source embeds
 *  (include_str!, include_bytes!) stops the build when it goes, whatever kind it is. The build
 *  slot's own programs (scripts/build-slot/) are no part of the workspace: plain rustc builds them
 *  with warnings off, and build-slot.test.js runs their tests. */
function ratchetHits(paths, gone = () => false) {
  const speaks = /\.rs$|(^|\/)Cargo\.toml$|^Cargo\.lock$|^rust-toolchain(\.toml)?$|(^|\/)\.?clippy\.toml$|^\.cargo\/|^vendor\/|^scripts\/warnings-(ratchet\.js|budget\.json)$/;
  return paths.filter((p) => gone(p) || (speaks.test(p) && !/^scripts\/build-slot\//.test(p)));
}

/** Why a Rust change does not run the app's own warnings count here (operator, 2026-12-22). */
const NATIVE_COUNT_ON_GITHUB = "GitHub counts it on Windows after the push (Verify, native-warnings-windows): watch your commit's run and fix a red one at once";

const node = (...a) => ["node", ...a];
const just = (...a) => ["just", ...a];

/** The plan for these changed paths. Pure. { steps: [{ id, title, cmd, cargo, why }], skipped:
 *  [{ id, title, why }] }; why is "always" or the paths (or member reasons) that triggered it. */
function plan(paths, ctx) {
  paths = paths.map(norm);
  // Who reads each changed data file (the members and the rig tests), read once.
  const byData = ctx.dataReaders ? ctx.dataReaders(paths) : new Map();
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
  always("game-example", "the website's example of the game matches the game's data (CI)", node("scripts/gen-game-example.js", "--check"));
  always("bip39", "BIP39 word lists in sync (CI)", node("scripts/check-bip39-wordlists.js"));
  always("sim-walk-route", "the headless walk's route from the home data (CI)", node("scripts/sim-walk-route.js", "--out", "target/sim-walk-route.json"));
  always("lints", "just lints", just("lints"));

  const rigData = [];
  for (const [p, readers] of byData) {
    const r = readers.find((x) => x.member === RIG_TESTS);
    if (r) rigData.push(readerNote(p, r));
  }
  when("rig-tests", "just rig-tests", just("rig-tests"), [...paths.filter((p) => /^(web|scripts)\//.test(p)), ...rigData], "nothing under web/ or scripts/, and no script names a changed data file or reads its folder");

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
  const speaks = ratchetHits(paths, ctx.gone);
  const silent = "no Rust source, manifest, toolchain or cargo config changed, and no file is gone";
  skipped.push({ id: "ratchet-native", title: "warnings ratchet, native", why: speaks.length ? NATIVE_COUNT_ON_GITHUB : silent });
  when("ratchet-relay", "warnings ratchet, relay (CI deploys it)", node("scripts/warnings-ratchet.js", "relay"), speaks, silent, true);
  // validate-data builds the test programs (a filtered lib-tests run): after the ratchets, so a
  // compile error costs one wait in the slot, not two.
  when("validate-data", "just validate-data", just("validate-data"), paths.filter((p) => /^data\//.test(p)), "nothing under data/", true);

  const affected = affectedMembers(paths, ctx.members, () => byData);
  const all = ctx.members.length > 0 && affected.size === ctx.members.length;
  if (affected.size) {
    const cmd = all ? node("scripts/lib-tests.js") : node("scripts/lib-tests.js", ...[...affected.keys()].flatMap((m) => ["--crate", m]));
    // Every member is named (at most a dozen), each on its own line with what brought it in.
    const why = [...affected].map(([m, w]) => (w.startsWith("depends on ") ? `${m} (${w})` : `${m} <- ${w}`));
    steps.push({ id: "lib-tests", title: all ? "lib tests, every member (a full run)" : "lib tests", cmd, cargo: true, why, whyAll: true });
  } else {
    const data = paths.some(isDataPath);
    skipped.push({ id: "lib-tests", title: "lib tests", why: data ? "no workspace member's files changed, and no member's source names the changed data files or their folders" : "no workspace member's files changed" });
  }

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
  for (const s of p.steps.filter((s) => s.why !== "always")) {
    if (s.whyAll) lines.push(`  ${s.title}:`, ...s.why.map((w) => `    ${w}`));
    else lines.push(`  ${s.title}  ${show(s.why)}`);
  }
  for (const s of p.skipped) lines.push(`  not run: ${s.title} (${s.why})`);
  if (!changed.length) lines.push("  (no changed paths: only the always-run checks)");
  return lines.join("\n");
}

/** The three parts a check can be split into, one machine each (.github/workflows/changed.yml): the
 *  node steps, the cargo steps that are no full test run, and the lib tests, by far the longest. */
const PARTS = ["scripts", "data", "tests"];
const partOf = (s) => (!s.cargo ? "scripts" : s.id === "lib-tests" ? "tests" : "data");

/** The plan with only one part's steps; the others are named as left to the other parts. */
function onlyPart(p, part) {
  const left = p.steps.filter((s) => partOf(s) !== part);
  return {
    steps: p.steps.filter((s) => partOf(s) === part),
    skipped: [...p.skipped, ...left.map((s) => ({ id: s.id, title: s.title, why: `left to the part "${partOf(s)}"` }))],
  };
}

// ── running it ───────────────────────────────────────────────────────────────────

function run(p, root, part) {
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
  if (part) {
    console.log(`\nverify-changed: OK, its part "${part}" only. Push when all of them are green: ${PARTS.join(", ")}.`);
    return 0;
  }
  console.log("\nverify-changed: OK. Push, then watch the commit's Verify on GitHub (`just ci`) and fix a red one at once:");
  console.log("it runs every member's lib tests, which this run did not. A release still runs `just verify` whole.");
  return 0;
}

function main(argv) {
  let base = "origin/main";
  let onlyPlan = false;
  let given = null;
  let part = null;
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === "--plan") onlyPlan = true;
    else if (a === "--base" && argv[i + 1]) base = argv[++i];
    else if (a === "--part" && PARTS.includes(argv[i + 1])) part = argv[++i];
    else if (a === "--paths") {
      // Everything after --paths is a path.
      given = argv.slice(i + 1).map(norm);
      break;
    } else {
      console.error(`verify-changed: unknown option ${a}. Usage: node scripts/verify-changed.js [--plan] [--part ${PARTS.join("|")}] [--base <ref>] [--paths <path>...]`);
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
  const whole = plan(changed, readContext(ROOT));
  const p = part ? onlyPart(whole, part) : whole;
  console.log(describe(p, { changed, header }));
  if (onlyPlan) return 0;
  return run(p, ROOT, part);
}

if (require.main === module) process.exit(main(process.argv.slice(2)));

module.exports = { norm, changedPaths, membersFromMetadata, membersOfPath, affectedMembers, scriptInputs, librarySources, isDataPath, memberSourceFiles, dataIndex, dataReadersOf, dataReaders, readContext, ratchetHits, plan, onlyPart, PARTS, describe, run, KATS };
