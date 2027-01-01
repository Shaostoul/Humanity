#!/usr/bin/env node
// check-shaders.js [file.wgsl ...]: are the shaders right? Without a file it looks at all of them. Exit 1 when one is wrong, with the file and the
// line it stands in.
//
// The game's own test of this (src/renderer/all_shaders_tests.rs) needs the whole game's test program, which is GitHub's to build. This one needs naga
// alone, the library the game reads its shaders with: the first run builds that (under a minute), the next ones take seconds. It knows the
// shaders that are put together from several files as the game puts them together, and tries the others by themselves, behind the shared pieces
// and behind the whole surface shader. It does not replace the test: the terrain's own variant and the kept lamps are checked only there.
"use strict";
const fs = require("node:fs");
const scratch = require("./lib/scratch.js");
const path = require("node:path");
const { spawnSync } = require("node:child_process");

const ROOT = path.join(__dirname, "..");
const SHADERS = "assets/shaders/";
const text = (file) => fs.readFileSync(path.join(ROOT, file), "utf8").replace(/\r\n/g, "\n");
const list = (dir) => fs.readdirSync(path.join(ROOT, dir)).filter((n) => n.endsWith(".wgsl")).sort().map((n) => dir + n);

// A piece: { file, line, text }, `line` being where it starts there.
const all = (file) => [{ file, line: 1, text: text(file) }];
/** One declaration of a file, from where it starts to its closing brace (clear_vessels.rs `block`). */
function block(file, start) {
  const s = text(file), from = s.indexOf(start), end = s.indexOf("\n}", from);
  if (from < 0) throw new Error(`${file} has no ${start}`);
  return { file, line: s.slice(0, from).split("\n").length, text: s.slice(from, end < 0 ? undefined : end + 2) + "\n" };
}
/** What `fn source()` of a renderer file takes from the surface shader, as its own list says. */
function taken(rust, files) {
  const s = text(rust), from = s.indexOf("in [", s.indexOf("fn source() -> String"));
  const pairs = [...s.slice(from, s.indexOf("] {", from)).matchAll(/(?:&(\w+), )?"([^"]+)"[),]/g)].map((m) => [m[1], m[2]]);
  if (!pairs.length) throw new Error(`${rust}: no list in fn source()`);
  return pairs.map(([name, start]) => {
    const from = (name ? [files[name]] : files).find((f) => f && text(f).includes(start));
    if (!from) throw new Error(`${rust}: nowhere found: ${name || ""} ${start}`);
    return block(from, start);
  });
}

const PBR = SHADERS + "pbr/", WATER = SHADERS + "moving_water/";
/** In the order the game builds them in, which is not the alphabet's. */
function surface() {
  const s = text("src/renderer/shader_loader.rs"), at = s.indexOf("pub const PBR_PARTS");
  return [...s.slice(at, s.indexOf("\n];", at)).matchAll(/^ *\(?\s*"([^"/]+\.wgsl)",/gm)].flatMap((m) => all(PBR + m[1]));
}
const curve = () => all(PBR + "07-tone-curve.wgsl");
const named = { bindings: PBR + "00-bindings-vertex.wgsl", tone: PBR + "07-tone-curve.wgsl", shared: PBR + "80-fragment-shared.wgsl", water: PBR + "92-clear-water.wgsl" };
const shade = () => {
  const lines = text(named.bindings).split("\n");
  const held = [8, 9, 10, 11].map((n) => lines.findIndex((l) => l.startsWith(`@group(0) @binding(${n}) `)));
  return [...held.map((i) => ({ file: named.bindings, line: i + 1, text: lines[i] + "\n" })), ...all(PBR + "09-ship-shade.wgsl")];
};
const ofLeaves = (...own) => own.flatMap((n) => all(SHADERS + n + ".wgsl"));
/** The ship's outside with the star in the eye's place (big_leaves.rs `from_the_star`). */
function starred(pieces) {
  const s = text("src/renderer/big_leaves.rs"), at = s.indexOf("const EYE_AND_STAR");
  const pairs = [...s.slice(at, s.indexOf("];", at)).matchAll(/\(\s*"([^"]+)",\s*"([^"]+)",?\s*\)/g)];
  if (!pairs.length) throw new Error("big_leaves.rs: no EYE_AND_STAR");
  return [...ofLeaves("ship_view"), ...pieces.map((p) => ({ ...p, text: pairs.reduce((t, [, eye, star]) => t.split(eye).join(star), p.text) }))];
}
const leaves = () => [...taken("src/renderer/big_leaves.rs", named), ...shade(), ...ofLeaves("leaf_wing", "leaf_film", "big_leaves")];
const outside = () => [
  ...taken("src/renderer/ship_outside.rs", [named.bindings, named.tone, named.shared, ...["leaf_wing", "leaf_film", "big_leaves"].map((n) => SHADERS + n + ".wgsl")]),
  ...shade(), ...ofLeaves("ship_metal", "ship_outside"),
];
const water = (...own) => own.flatMap((n) => all(WATER + n + ".wgsl"));

/** The shaders put together in a way of their own: name, and its pieces in order. */
const WHOLE = {
  "the surface": surface,
  "the clear vessels": () => [...taken("src/renderer/clear_vessels.rs", named), ...ofLeaves("clear_vessels")],
  "the big leaves": leaves,
  "the big leaves, from the star": () => starred([...leaves(), ...ofLeaves("leaves_shade")]),
  "the ship's outside": outside,
  "the ship's outside, from the star": () => starred(outside()),
  "the rooms' light": () => [...all(PBR + "85-room-gi.wgsl"), ...ofLeaves("room_blocks", "room_probes_update")],
  "the thrown water": () => water("00-water", "21-apart", "20-fly"),
  "the water's skin": () => water("00-water", "30-skin"),
  "the water's look": () => [...surface(), ...water("00-water", "40-look", "41-place")],
  "a room's water, step by step": () => water("50-room", "51-room-steps"),
  "a room's water, its picture": () => water("00-water", "50-room", "52-room-shown"),
  "a room's water, its skin": () => water("00-water", "50-room", "30-skin", "53-room-seen"),
  "a room's water, its look": () => [...surface(), ...water("00-water", "40-look", "41-place", "50-room", "54-room-look")],
};
/** The ways a file that is in none of them may be built, the cheap ones first. */
const WAYS = [
  [(f) => all(f), (f) => [...curve(), ...all(f)], (f) => [...curve(), ...ofLeaves("sun_glare"), ...all(f)], (f) => [...curve(), ...ofLeaves("taa"), ...all(f)]],
  [(f) => [...surface(), ...all(f)]],
];

/** The pieces as one text, each on lines of its own, and where a line of it comes from. */
function joined(pieces) {
  let out = "";
  const starts = [];
  for (const p of pieces) {
    starts.push([out.split("\n").length, p]);
    out += p.text.endsWith("\n") ? p.text : p.text + "\n";
  }
  return { text: out, where: (line) => { const [at, p] = starts.filter(([s]) => s <= line).pop(); return `${p.file}:${p.line + line - at}`; } };
}

const PROGRAM = path.join(ROOT, "target", "check-shaders", "release", process.platform === "win32" ? "check-shaders.exe" : "check-shaders");
function build() {
  const r = spawnSync("cargo", ["build", "--release", "--quiet", "--manifest-path", path.join(ROOT, "scripts/check-shaders/Cargo.toml"), "--target-dir", path.join(ROOT, "target", "check-shaders")], { stdio: "inherit" });
  if (r.status !== 0) throw new Error("the checker did not build");
}

/** What naga says of each: [{ name, pieces }] to [null or { at, what }]. */
function look(shaders) {
  if (!shaders.length) return [];
  const dir = fs.mkdtempSync(path.join(scratch.dir(), "check-shaders-"));
  try {
    const texts = shaders.map((s) => joined(s.pieces));
    const files = texts.map((t, i) => { const f = path.join(dir, i + ".wgsl"); fs.writeFileSync(f, t.text); return f; });
    const r = spawnSync(PROGRAM, files, { encoding: "utf8", maxBuffer: 1 << 26 });
    const lines = (r.stdout || "").trim().split(/\r?\n/);
    if (r.status !== 0 || lines.length !== files.length) throw new Error("the checker stopped: " + (r.stderr || r.error));
    return lines.map((l, i) => { const [said, , line, what] = l.split("\t"); return said === "ok" ? null : { at: +line ? texts[i].where(+line) : shaders[i].name, what }; });
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

function main(args) {
  const asked = args.map((a) => path.relative(ROOT, path.resolve(a)).replace(/\\/g, "/"));
  const whole = Object.entries(WHOLE).map(([name, pieces]) => ({ name, pieces: pieces() }));
  const pieceOf = new Set(whole.flatMap((w) => w.pieces.map((p) => p.file)));
  const files = (asked.length ? asked : list(SHADERS)).filter((f) => !pieceOf.has(f));
  const wanted = asked.length ? whole.filter((w) => w.pieces.some((p) => asked.includes(p.file))) : whole;
  build();
  const faults = new Map(); // what is wrong, and in which of the shaders that are put together
  const wrong = (fault, where) => { const said = `${fault.at}: ${fault.what}`; faults.set(said, [...(faults.get(said) || []), where]); };
  look(wanted).forEach((fault, i) => fault && wrong(fault, wanted[i].name));
  let left = files.map((f) => ({ file: f, first: null }));
  for (const ways of WAYS) {
    const said = look(left.flatMap((l) => ways.map((way) => ({ name: l.file, pieces: way(l.file) }))));
    left = left.filter((l, i) => {
      const mine = said.slice(i * ways.length, (i + 1) * ways.length);
      // Of several ways the one that got furthest into the file says what is wrong.
      const line = (x) => (x.at.startsWith(l.file + ":") ? +x.at.split(":").pop() : 0);
      l.first = [l.first, ...mine].filter(Boolean).sort((a, b) => line(b) - line(a))[0];
      return mine.every(Boolean);
    });
  }
  left = left.filter((l) => !/no entry point/.test(l.first.what));
  // Behind a shared piece that is wrong every shader is, so then only the piece is named.
  const shared = left.length ? look([{ name: "the surface", pieces: surface() }])[0] : null;
  if (shared && !faults.has(`${shared.at}: ${shared.what}`)) wrong(shared, "the surface");
  if (!shared) for (const l of left) wrong(l.first);
  for (const [said, where] of faults) console.log("WRONG " + said + (where[0] ? ` (in ${where.join(", ")})` : ""));
  if (shared) console.log(`Not known yet, until that is right: ${left.map((l) => l.file).join(", ")}`);
  console.log(`${wanted.length + files.length} shaders looked at, ${faults.size} ${faults.size === 1 ? "fault" : "faults"}`);
  return faults.size ? 1 : 0;
}

module.exports = { WHOLE, joined };
if (require.main === module) process.exitCode = main(process.argv.slice(2));
