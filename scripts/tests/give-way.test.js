// A test's game makes way for the operator's (scripts/lib/give-way.js, spawnGame's point 10). The "game" here is node under the
// game's name, and the operator's is a line in a file that stands in for the process list: no game, no GPU.
//
// RED FIRST (2027-01-01): with spawnGame's \`makesWay\` false, the two rig tests failed with "the rig ends by itself: still running", and
// the folder test, before \\HumanityScratch\\ was a development folder, with "a rig's own server is no game of theirs".

const { test, after, describe } = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const { spawn } = require("node:child_process");

const GW = require("../lib/give-way.js");
const GL = require("../lib/game-launch.js");
const P = require("../lib/platform.js");

const REPO = path.resolve(__dirname, "..", "..");
const LIB = path.join(REPO, "scripts", "lib");
const root = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hos-give-way-test-"));
const started = [];
after(() => {
  for (const pid of started) if (P.isAlive(pid)) P.killTree(pid, { force: true });
  fs.rmSync(root, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
});
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
async function until(fn, ms) {
  for (const t = Date.now(); Date.now() - t < ms; await sleep(100)) {
    const v = fn();
    if (v) return v;
  }
  return fn();
}

const THEIRS = "901|HumanityOS.exe|C:\\Humanity\\HumanityOS.exe|C:\\Humanity\\HumanityOS.exe --play";
const HELLDIVERS = "902|helldivers2.exe|D:\\Steam\\helldivers2.exe|helldivers2.exe";
const BASE = "903|HumanityOS.exe|C:\\Humanity\\HumanityOS.exe|C:\\Humanity\\HumanityOS.exe --background";

test("whose game it is: theirs in the world or a listed program, and none of ours", () => {
  const is = (exe, cmd, name = "HumanityOS.exe") => GW.isTheirGame({ pid: 1, name, exe, cmd });
  assert.ok(is("C:\\Humanity\\HumanityOS.exe", "HumanityOS.exe --play"));
  assert.ok(is("C:\\Humanity\\v0.1500.0_HumanityOS.exe", "x --play", "v0.1500.0_HumanityOS.exe"));
  assert.ok(is("C:\\Humanity\\HumanityOS.exe", ""), "a command line we may not read counts");
  assert.ok(is("D:\\Steam\\helldivers2.exe", "", "helldivers2.exe"));
  assert.ok(!is("C:\\Humanity\\HumanityOS.exe", "HumanityOS.exe --background"), "the base service is no game");
  assert.ok(!is("C:\\Humanity\\HumanityOS.exe", "HumanityOS.exe --headless"), "nor is a server");
  for (const ours of ["C:\\Humanity\\.claude\\worktrees\\a\\.probe-rig\\HumanityOS.exe", "C:\\Humanity\\target\\release\\HumanityOS.exe"]) assert.ok(!is(ours, "x --play"), ours);
  assert.ok(!require("../lib/machine-guard.js").isOperatorGame({ name: "HumanityOS.exe", exe: "C:\\HumanityScratch\\run-1\\relay\\HumanityOS.exe" }), "a rig's own server is no game of theirs");
  const procs = [{ pid: 5, name: "helldivers2.exe", exe: "", cmd: "" }, { pid: 6, name: "nms.exe", exe: "", cmd: "" }];
  assert.strictEqual(GW.newcomer(procs, []).pid, 5);
  assert.strictEqual(GW.newcomer(procs, [5]).pid, 6, "one the rig went beside on purpose does not close it, another does");
  assert.strictEqual(GW.newcomer(procs, [5, 6]), null);
});

/** A rig of its own: a folder with "the game" in it, and a program that starts it through spawnGame and then does `body`. */
function rig(name, body, { opts = "{}", procs = BASE } = {}) {
  const dir = path.join(root, name);
  fs.mkdirSync(dir, { recursive: true });
  const exe = path.join(dir, P.EXE_NAME);
  fs.copyFileSync(process.execPath, exe);
  fs.writeFileSync(path.join(dir, "portable.txt"), "");
  const list = path.join(dir, "processes.txt");
  fs.writeFileSync(list, procs);
  const game = `require("fs").mkdirSync("debug", { recursive: true }); require("fs").writeFileSync("debug/low_impact.json", JSON.stringify({ on: true, value: "1" })); setInterval(() => {}, 1000)`;
  const script = `
    const GL = require(${JSON.stringify(path.join(LIB, "game-launch.js"))});
    const P = require(${JSON.stringify(path.join(LIB, "platform.js"))});
    const exe = ${JSON.stringify(exe)};
    const w = GL.spawnGame(exe, ["-e", ${JSON.stringify(game)}, "a-stand-in"], { fresh: { result: { exe, exe_sha256: GL.fileSha256(exe), exe_fingerprint: null } }, rigName: "the-test-rig", cwd: ${JSON.stringify(dir)}, log: () => {}, detached: true, ...${opts} });
    console.log("game " + w.pid);
    ${body}
  `;
  const env = { ...process.env, HUMANITY_MACHINE_GUARD_FAKE: list, HUMANITY_RIG_LOCK: path.join(dir, "boot.lock"), HUMANITY_BOOT_LEDGER_FILE: path.join(dir, "boots.jsonl") };
  delete env.NODE_TEST_CONTEXT;
  const child = spawn(process.execPath, ["-e", script], { env, stdio: ["ignore", "pipe", "pipe"] });
  const r = { dir, out: "", code: null, pid: null, open: (line) => fs.writeFileSync(list, `${procs}\n${line}`) };
  const take = (b) => {
    r.out += b;
    const m = r.out.match(/^game (\d+)/m);
    if (m && !r.pid) started.push((r.pid = Number(m[1])));
  };
  child.stdout.on("data", take);
  child.stderr.on("data", take);
  child.on("exit", (code) => (r.code = code));
  started.push(child.pid);
  return r;
}

describe("a rig and its game, each on its own", { concurrency: true }, () => {
test("the rig's game closes as soon as the operator's opens, and the rig ends neither green nor red", async () => {
  // It runs light beside a game that was open before, and the base service is there all along: neither closes it.
  const r = rig("opens", "setInterval(() => {}, 1000);", { opts: '{ lowImpact: "1" }', procs: `${BASE}\n${HELLDIVERS}` });
  assert.ok(await until(() => r.pid, 30000), `the game started:\n${r.out}`);
  await sleep(2 * GW.LOOK_EVERY_MS + 1000);
  assert.ok(r.code === null && P.isAlive(r.pid), `nothing new opened, and it goes on:\n${r.out}`);
  r.open(THEIRS);
  await until(() => r.code !== null, 4 * GW.LOOK_EVERY_MS);
  assert.strictEqual(r.code, GW.GAVE_WAY_EXIT, `the rig ends by itself: ${r.code === null ? "still running" : r.code}\n${r.out}`);
  assert.ok(await until(() => !P.isAlive(r.pid), 5000), "its game is closed");
  assert.match(r.out, /gave way to the operator's game \(HumanityOS\.exe, seen at .*\): the-test-rig closed its own and judged nothing/);
  assert.match(fs.readFileSync(path.join(r.dir, "boots.jsonl"), "utf8"), /gave way to the operator's game/, "the boot's line says it too");
});

test("a rig that looks at nothing meanwhile, and calls its vanished game a failure, still ends as one that gave way", async () => {
  const r = rig("busy", 'while (P.isAlive(w.pid)) Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 200);\n console.log("FAIL"); process.exit(2);');
  assert.ok(await until(() => r.pid, 30000), `the game started:\n${r.out}`);
  r.open(HELLDIVERS);
  await until(() => r.code !== null, 30000);
  assert.strictEqual(r.code, GW.GAVE_WAY_EXIT, `the rig ends by itself: ${r.code === null ? "still running" : r.code}\n${r.out}`);
  assert.match(r.out, /gave way to the operator's game \(helldivers2\.exe/);
});

test("a game left open by its rig makes way too", async () => {
  const r = rig("kept", "setTimeout(() => process.exit(0), 1500);", { opts: "{ keepOpen: true }" });
  await until(() => r.code !== null, 30000);
  assert.ok(r.code === 0 && P.isAlive(r.pid), `the rig ended and left its game open: ${r.code}\n${r.out}`);
  r.open(THEIRS);
  assert.ok(await until(() => !P.isAlive(r.pid), 4 * GW.LOOK_EVERY_MS), "the game it left is closed");
  assert.strictEqual(GW.gaveWay(r.dir, r.pid).to, "HumanityOS.exe");
});

test("the computer's own process list names each such program, its file and its command line (platform.js watchProcesses)", async () => {
  const dir = path.join(root, "real");
  fs.mkdirSync(dir, { recursive: true });
  const exe = path.join(dir, P.EXE_NAME);
  fs.copyFileSync(process.execPath, exe);
  const game = spawn(exe, ["-e", "setInterval(() => {}, 1000)", "--", "--play"], { stdio: "ignore", windowsHide: true });
  started.push(game.pid);
  const seen = [];
  const stop = P.watchProcesses(["*HumanityOS", "helldivers2.exe"], (procs) => seen.push(...procs), 200);
  const ours = () => seen.filter((p) => p.pid === game.pid);
  try {
    assert.ok(await until(() => ours().length, 30000), `it is named: ${JSON.stringify(seen)}`);
    await sleep(2000);
    if (P.IS_WINDOWS) assert.strictEqual(ours().length, 1, "once: one PowerShell stays and looks");
    assert.strictEqual(path.basename(ours()[0].exe).toLowerCase(), P.EXE_NAME.toLowerCase());
    assert.match(ours()[0].cmd, /--play/);
    assert.ok(seen.every((p) => P.namedOneOf(p.name, ["*HumanityOS", "helldivers2.exe"])), "and nothing else");
  } finally {
    stop();
  }
  assert.ok(P.namedOneOf("v0.1500.0_HumanityOS.exe", ["*HumanityOS"]) && P.namedOneOf("HellDivers2.exe", ["helldivers2.exe"]) && !P.namedOneOf("helldivers2-launcher.exe", ["helldivers2.exe"]));
});
});

test("every rig's boot goes through spawnGame, and the developer's quick boot through the same look", () => {
  const recipe = fs.readFileSync(path.join(REPO, "Justfile"), "utf8").split("\nlaunch-bg:")[1].split("\n\n")[0];
  assert.match(recipe, /give-way\.js --run \S+game_exe\S* --play/);
  assert.ok(GL.spawnGame, "launcher-sandbox.test.js holds every rig to it");
});
