// EVERY DEV LAUNCHER STARTS THE GAME IN A SANDBOX DATA FOLDER (2026-12-01, after BUG-443).
//
// On 2026-12-01 lib tests saved their settings over the operator's real config.json and emptied
// his desktop identity. Test builds now answer a stand-in folder of their own; this lint holds the
// other half: every script or Justfile recipe that STARTS HumanityOS (a rig, the headless sim, a
// throwaway relay, `just launch-bg`) gives it HUMANITY_DATA_DIR, a sandbox folder, so config.json,
// identity.json, saves, messages and every store beside them land there and never in the person's
// own %APPDATA%\HumanityOS (src/config.rs config_path, humanity_core::storage::os_root, the DM
// store). spawnGame (scripts/lib/game-launch.js), the one door every rig boots through, sets it to
// the rig copy's own folder.
//
// The only launchers that use the real folder are the operator's own `just play` and `just launch`
// (scripts/archive-build.js), by design; they and a few calls whose "exe" is not the game are
// listed below with their reason.
//
// How a launch is found: a child-process call (spawn, spawnSync, execFile, execFileSync, a relay's
// spawnProcess, or exec/execSync of a command naming the exe) whose program is the game's exe by
// name (exe, opts.exe, h.exe, exePath, EXE_NAME, HumanityOS); it passes when HUMANITY_DATA_DIR is
// named within the lines around it (the env it builds). A Justfile recipe line running
// {{game_exe}} or HumanityOS.exe must set HUMANITY_DATA_DIR= on that line.
//
// Seen RED 2026-12-01 before the launchers were fixed: "scripts/lib/game-launch.js:243,
// scripts/lib/sim-transport.js:37, scripts/lib/throwaway-relay.js:560, scripts/verify-live-screen.js:558
// start the game with no sandbox data folder" and "Justfile recipes launch-bg, sim-soak, sim-ladder,
// sim-walk run the game with no HUMANITY_DATA_DIR".

"use strict";
const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const path = require("path");

const ROOT = path.resolve(__dirname, "..", "..");

/** Files whose matching calls are not an agent's launch of the game, with the reason. */
const NOT_A_SANDBOXED_LAUNCH = {
  "scripts/archive-build.js": "the operator's own launch (just play, just launch): his real folder by design, never an agent's",
  "scripts/browser-webrtc.js": "its exe is a Chromium browser, not the game (the relay it dials goes through throwaway-relay.js)",
  "scripts/draw-homes.js": "its exe is a Chromium browser drawing a picture, not the game",
  "scripts/phone-web.js": "its exe is a Chromium browser emulating a phone, not the game",
  "scripts/run-lints.js": "its exe is a std-only lint program built by rustc, not the game",
  "scripts/blender/build.js": "its exe is Blender, not the game",
  "scripts/simready/build.js": "its exe is Blender, not the game",
  "scripts/simready/find-blender.js": "its exe is Blender, not the game",
  "scripts/lib-tests.js": "its exe is a cargo test program: a test build answers its own stand-in folder (humanity_core::storage::test_stand_in_root)",
  "scripts/build-slot.js": "its exe is the compiler it wraps, not the game",
  "scripts/lib/stack-dump.js": "its exe is a debugger reading a stuck process, not a launch",
};

/** Justfile recipes that run the exe as a tool that exits before the app starts, with the reason. */
const TOOL_RECIPES = {
  "gen-release-key": "the operator's release-signing tool: it makes a key and exits before the app starts",
  "sign-release": "the operator's release-signing tool: it signs a manifest and exits before the app starts",
  "hold-release": "the operator's release tool: it signs a hold and exits before the app starts",
  "lift-hold": "the operator's release tool: it signs a lift and exits before the app starts",
};

const PROGRAM = /\b(exe|opts\.exe|h\.exe|exePath)\b|EXE_NAME|HumanityOS|game_?exe/i;
const CALL = /\b(spawn|spawnSync|execFile|execFileSync|spawnProcess|exec|execSync)\(/g;

function jsFiles(dir, out = []) {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) {
      if (e.name !== "node_modules" && e.name !== "tests") jsFiles(p, out);
    } else if (e.name.endsWith(".js")) out.push(p);
  }
  return out;
}

/** The program argument's text: from the call's parenthesis to its first top-level comma. */
function programArg(text, from) {
  let depth = 0;
  for (let i = from; i < Math.min(text.length, from + 400); i++) {
    const c = text[i];
    if ("([{".includes(c)) depth++;
    else if (")]}".includes(c)) { if (depth === 0) return text.slice(from, i); depth--; }
    else if (c === "," && depth === 0) return text.slice(from, i);
  }
  return text.slice(from, from + 400);
}

/** Every launch of the game in `text`: [{ line, sandboxed }]. */
function launchesIn(text) {
  const lines = text.split("\n");
  const found = [];
  let m;
  CALL.lastIndex = 0;
  while ((m = CALL.exec(text))) {
    const arg = programArg(text, m.index + m[0].length);
    const isExec = m[1] === "exec" || m[1] === "execSync";
    // exec/execSync take a command line: a launch only when it names the exe.
    const names = isExec ? /HumanityOS|\$\{(exe|exePath|dest)\}/.test(arg) : PROGRAM.test(arg);
    if (!names || /process\.execPath/.test(arg)) continue;
    const line = text.slice(0, m.index).split("\n").length;
    const around = lines.slice(Math.max(0, line - 30), line + 15).join("\n");
    found.push({ line, sandboxed: /HUMANITY_DATA_DIR/.test(around) });
  }
  return found;
}

test("every script that starts the game gives it a sandbox data folder", () => {
  const bad = [];
  const allowedSeen = new Set();
  for (const f of jsFiles(path.join(ROOT, "scripts"))) {
    const rel = path.relative(ROOT, f).replace(/\\/g, "/");
    const launches = launchesIn(fs.readFileSync(f, "utf8"));
    if (!launches.length) continue;
    if (NOT_A_SANDBOXED_LAUNCH[rel]) { allowedSeen.add(rel); continue; }
    for (const l of launches) if (!l.sandboxed) bad.push(`${rel}:${l.line}`);
  }
  assert.deepStrictEqual(bad, [], `${bad.join(", ")} start the game with no sandbox data folder (HUMANITY_DATA_DIR): give it one, as scripts/lib/game-launch.js spawnGame does`);
  const stale = Object.keys(NOT_A_SANDBOXED_LAUNCH).filter((f) => !allowedSeen.has(f));
  assert.deepStrictEqual(stale, [], `listed as not a sandboxed launch but no longer start anything: ${stale.join(", ")} (remove them from the list)`);
});

test("every Justfile recipe that runs the game sets HUMANITY_DATA_DIR", () => {
  const text = fs.readFileSync(path.join(ROOT, "Justfile"), "utf8").replace(/\r\n/g, "\n");
  const bad = [];
  let recipe = null;
  for (const line of text.split("\n")) {
    const head = /^([a-z][a-z0-9_-]*)[^:=]*:(?!=)/.exec(line);
    if (head && !line.startsWith(" ")) { recipe = head[1]; continue; }
    if (!recipe || !/^\s+/.test(line) || /^\s*#/.test(line)) continue;
    const runs = /\{\{game_exe\}\}|HumanityOS\.exe/.test(line) && !/\btest -f\b|\becho\b|git rev-parse/.test(line);
    if (!runs || TOOL_RECIPES[recipe]) continue;
    if (!/HUMANITY_DATA_DIR=/.test(line)) bad.push(recipe);
  }
  assert.deepStrictEqual([...new Set(bad)], [], `Justfile recipes ${[...new Set(bad)].join(", ")} run the game with no HUMANITY_DATA_DIR (a sandbox folder, as launch-bg does)`);
});

// BUG-524 (2026-12-12): a game runs dropped dev request files only when its launcher set
// HUMANITY_DEV_IPC and its files are a sandbox (src/engine/ipc_gate.rs). spawnGame sets it for every
// rig (scripts/tests/game-launch.test.js); `just launch-bg`, the developer's quick boot that people
// drop screenshot requests at, sets it on its run line. Seen red with it taken off that line.
test("just launch-bg asks for the dev request files (HUMANITY_DEV_IPC=1)", () => {
  const text = fs.readFileSync(path.join(ROOT, "Justfile"), "utf8").replace(/\r\n/g, "\n");
  const at = text.indexOf("\nlaunch-bg:");
  assert.ok(at >= 0, "the Justfile has a launch-bg recipe");
  const body = text.slice(at + 1).split("\n").slice(1).filter((l) => /^\s+\S/.test(l));
  const run = body.find((l) => /\{\{game_exe\}\}/.test(l));
  assert.ok(run, "launch-bg runs the game");
  assert.match(run, /\bHUMANITY_DEV_IPC=1\b/, "launch-bg must set HUMANITY_DEV_IPC=1 or its game ignores every request file dropped at it");
});

test("the lint finds a launch with no sandbox (positive control)", () => {
  const unsandboxed = 'const child = spawn(exe, ["--headless"], { cwd: dir, env: process.env });\n';
  assert.deepStrictEqual(launchesIn(unsandboxed).map((l) => l.sandboxed), [false]);
  const sandboxed = 'const env = { ...process.env, HUMANITY_DATA_DIR: dir };\nconst child = spawn(opts.exe, [], { env });\n';
  assert.deepStrictEqual(launchesIn(sandboxed).map((l) => l.sandboxed), [true]);
  assert.deepStrictEqual(launchesIn('spawn(process.execPath, ["x.js"]);\n'), []);
});
