// The build slot (scripts/build-slot/hos-build-slot.rs, scripts/build-slot.js).
//
// What would make it a check that cannot fail: compiles that "queue" only because they never
// overlapped anyway, a retry that is never exercised by a real out-of-memory death, or a health
// check that calls a missing or stale wrapper fine. So:
//   - three compiles started at once, each of which DIES if another runs beside it (a stand-in
//     rustc, scripts/tests/fixtures/build-slot/fake-rustc.js), all succeed through the slot,
//     one after another; with the slot switched off (HUMANITY_BUILD_SLOT=off) the same three
//     die: the red control, run every time, proving the stand-in can tell
//   - a REAL rustc, run by REAL cargo on a tiny crate, capped by a job object on its first
//     attempt so it really runs out of memory, is retried to success; with one attempt allowed
//     the same build FAILS (the red control)
//   - an out-of-memory death retried, an ordinary error not retried and shown
//   - the health check: not installed, missing, stale, a config it did not write, current
//   - sccache (2026-12-20, scripts/build-slot/hos-sccache.rs): REAL cargo and a REAL sccache
//     server of the test's own build a tiny crate with one registry dependency and one workspace
//     member behind the build slot: a second fresh target reads the dependency back (a hit), the
//     member never reaches sccache, and with HUMANITY_NO_SCCACHE=1 or HUMANITY_NO_REUSE=1 sccache
//     sees nothing at all. Both directions in one test, so a wrapper that ignores the switch and a
//     wrapper that never calls sccache each fail it. Seen red when written (2026-12-20): with the
//     wrapper reading HUMANITY_NO_REUSE as never set, "HUMANITY_NO_REUSE=1: sccache saw nothing"
//     failed; with it running every compile directly, "the dependency went through sccache" failed.
//     just sccache-clear empties that server's cache (red with its delete taken out: "the cache
//     folder is empty"). The machine's choice survives a plain install, and the health check
//     names a missing or stale sccache wrapper. The test's server is kept busy while each build
//     runs and every read checks it is still the test's own (2026-12-21, BUG-592: its idle clock
//     ran out mid-build on a busy machine, and sccache reads no server as zero counts).
//   - the operator's games (2026-12-25): a stand-in program with a name of its own (a copy of node)
//     plays the game, never a real one. Each rule seen red when written,
//     on GitHub's Windows and Linux: with no room kept, "neither started beside the game"; with the
//     closed game's memory counted as free, "found a build in its place 191 ms after it closed";
//     with the game's time counted, "it waited for memory a time of its own"; with the waiting
//     one's need counted, the unit test a_build_starts_beside_a_game_when_the_game_keeps_its_room.
//     On Windows: with no limits set, "it has one processor and the lowest disk priority"; with any
//     window as large as the screen taken for a game, the one with a title bar.
// Every test uses a slot folder of its own (HOS_BUILD_SLOT_DIR), fake memory figures
// (HOS_BUILD_SLOT_FAKE_MEM_FILE) and a list of games of its own (HOS_BUILD_SLOT_APPS_FILE, none
// unless the test writes one), so none of them waits on, or is waited on by, a real build or a game
// the operator has open.

"use strict";

const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const net = require("net");
const path = require("path");
const { spawn, spawnSync } = require("child_process");
const RC = require("../lib/rustc-cache.js");
const BS = require("../build-slot.js");

const REPO = path.resolve(__dirname, "..", "..");
const SRC = path.join(REPO, "scripts", "build-slot", "hos-build-slot.rs");
const SCC_SRC = path.join(REPO, "scripts", "build-slot", "hos-sccache.rs");
const FAKE = path.join(__dirname, "fixtures", "build-slot", "fake-rustc.js");
const CACHE = path.join(REPO, "target", "test-cache");
const windows = process.platform === "win32";
// Linux measures memory and process start times from /proc since 2026-11-20 (the slot's header):
// the queue, the line and the retry run there too. The job-object tests stay Windows'.
const measured = windows || process.platform === "linux";
const UNMEASURED = "the slot measures memory on Windows and Linux only (macOS keeps the no-wait stub)";

/** The wrapper, built once per content of its source (cached like the lints). */
function wrapper() {
  const p = RC.plan({
    src: SRC,
    name: "hos-build-slot",
    cacheDir: CACHE,
    args: ["--edition", "2021", "-O", "-A", "warnings", "-C", "debuginfo=0"],
    env: { HOS_BUILD_SLOT_SRC_SHA256: BS.sourceHash(SRC) },
    cwd: REPO,
  });
  const b = RC.buildSync(p);
  assert.ok(b.ok, `the wrapper did not compile:\n${b.stderr}`);
  return b.exe;
}

/** The sccache wrapper, built once per content of its source, the source hash compiled in as
 *  build-slot.js compiles it. */
function sccWrapper() {
  const p = RC.plan({
    src: SCC_SRC,
    name: "hos-sccache",
    cacheDir: CACHE,
    args: ["--edition", "2021", "-O", "-A", "warnings", "-C", "debuginfo=0"],
    env: { HOS_BUILD_SLOT_SRC_SHA256: BS.sourceHash(SCC_SRC) },
    cwd: REPO,
  });
  const b = RC.buildSync(p);
  assert.ok(b.ok, `the sccache wrapper did not compile:\n${b.stderr}`);
  return b.exe;
}

function tmp(prefix) {
  return fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), `hum_build_slot_${prefix}_`));
}

/** Environment for one test: its own slot folder and fake memory. */
function slotEnv(dir, extra = {}) {
  const mem = path.join(dir, "mem.txt");
  if (!fs.existsSync(mem)) fs.writeFileSync(mem, "9000 9000");
  return {
    ...process.env,
    HOS_BUILD_SLOT_DIR: path.join(dir, "slot"),
    HOS_BUILD_SLOT_FAKE_MEM_FILE: mem,
    HOS_BUILD_SLOT_APPS_FILE: path.join(dir, "apps.json"),
    HOS_BUILD_SLOT_POLL_MS: "100",
    HUMANITY_BUILD_SLOT: "",
    ...extra,
  };
}

/** Start the wrapper running the stand-in rustc as a compile of our crate. */
function startFake(exe, env) {
  return new Promise((resolve) => {
    const c = spawn(exe, [process.execPath, FAKE, "--crate-name", "humanity_engine", "--emit=dep-info,link", "--test", "--cfg", 'feature="native"'], { env, windowsHide: true });
    let out = "";
    let err = "";
    c.stdout.on("data", (d) => (out += d));
    c.stderr.on("data", (d) => (err += d));
    c.on("close", (code) => resolve({ code, out, err }));
  });
}

function runsOf(dir) {
  const text = fs.existsSync(path.join(dir, "runs.log")) ? fs.readFileSync(path.join(dir, "runs.log"), "utf8") : "";
  return text.split("\n").filter(Boolean).map((l) => {
    const [what, at, pid] = l.split(" ");
    return { what, at: +at, pid: +pid };
  });
}

test("the wrapper's own unit tests pass (rustc --test on its source)", () => {
  const p = RC.plan({ src: SRC, name: "hos-build-slot-tests", cacheDir: CACHE, args: ["--test", "--edition", "2021", "-A", "warnings"], env: {}, cwd: REPO });
  const b = RC.buildSync(p);
  assert.ok(b.ok, b.stderr);
  const r = spawnSync(b.exe, [], { encoding: "utf8" });
  assert.strictEqual(r.status, 0, r.stdout + r.stderr);
  assert.match(r.stdout, /test result: ok/);
});

test("compiles started together take turns through the slot; with it off they die", { skip: !measured && UNMEASURED }, async () => {
  const exe = wrapper();
  // ON: 9 GB free, each needs 4 GB + 2 GB margin, so only one fits at a time.
  const on = tmp("queue_on");
  try {
    const env = slotEnv(on, { FAKE_RUSTC_DIR: on, HOS_BUILD_SLOT_PEAK_MB: "4000", HOS_BUILD_SLOT_ATTEMPTS: "1" });
    const results = await Promise.all([startFake(exe, env), startFake(exe, env), startFake(exe, env)]);
    for (const r of results) assert.strictEqual(r.code, 0, `a compile died through the slot:\n${r.out}\n${r.err}`);
    const runs = runsOf(on);
    assert.strictEqual(runs.filter((x) => x.what === "end-ok").length, 3, JSON.stringify(runs));
    // One after another: every start comes after the previous run's end.
    const starts = runs.filter((x) => x.what === "start").sort((a, b) => a.at - b.at);
    const ends = runs.filter((x) => x.what === "end-ok").sort((a, b) => a.at - b.at);
    for (let i = 1; i < starts.length; i++) assert.ok(starts[i].at >= ends[i - 1].at, `run ${i} started before run ${i - 1} ended: ${JSON.stringify(runs)}`);
    const said = results.map((r) => r.out).join("\n");
    assert.match(said, /WAITING for memory/, "a compile that queued says so");
    assert.match(said, /room for .* after waiting/);
    // The artifact line reached the wrapper's stderr (cargo needs it as it comes).
    assert.ok(results.every((r) => r.err.includes('"$message_type":"artifact"')), "artifact lines pass through");
    // The slot's records are gone afterwards.
    assert.deepStrictEqual(fs.readdirSync(path.join(on, "slot")).filter((f) => /^(held|wait)-/.test(f)), []);
  } finally {
    fs.rmSync(on, { recursive: true, force: true });
  }
  // OFF: the same three at once, and the stand-in kills the crowd. This is what makes the pass
  // above mean something.
  const off = tmp("queue_off");
  try {
    const env = slotEnv(off, { FAKE_RUSTC_DIR: off, HUMANITY_BUILD_SLOT: "off" });
    const results = await Promise.all([startFake(exe, env), startFake(exe, env), startFake(exe, env)]);
    const died = results.filter((r) => r.code !== 0);
    assert.ok(died.length >= 1, "with the slot off, compiles started together must collide (else this test proves nothing)");
    assert.ok(died.every((r) => r.err.includes("memory allocation of")), "they died the out-of-memory way");
  } finally {
    fs.rmSync(off, { recursive: true, force: true });
  }
});

// The 2026-11-14 deadlock through the real wrapper: a head that needs 14.4 GB + 2 GB margin with
// 16.3 GB free and none of ours running. The stand-in kills a copy that runs beside another, so a
// rule that let the compiles behind it start beside it fails here too.
// RED on the rule before the fix (its wrapper built from the parent commit's source, 2026-11-14):
// nothing started; after 30 s the head was still "WAITING for memory: needs 14.1 GB + 2.0 GB
// margin" with "Running: none of ours", and the two behind it waited with it.
test("with none of ours running, a head the full margin does not fit starts, and the line follows", { skip: !measured && UNMEASURED }, async () => {
  const exe = wrapper();
  const d = tmp("idle_head");
  const kids = [];
  const startTracked = (env) => {
    const p = new Promise((resolve) => {
      const c = spawn(exe, [process.execPath, FAKE, "--crate-name", "humanity_engine", "--emit=dep-info,link", "--test", "--cfg", 'feature="native"'], { env, windowsHide: true });
      kids.push(c);
      let out = "";
      let err = "";
      c.stdout.on("data", (x) => (out += x));
      c.stderr.on("data", (x) => (err += x));
      c.on("close", (code) => resolve({ code, out, err }));
    });
    return p;
  };
  const killer = setTimeout(() => kids.forEach((c) => c.kill()), 30_000);
  try {
    fs.writeFileSync(path.join(d, "mem.txt"), "16300 16300");
    const base = { FAKE_RUSTC_DIR: d, FAKE_RUSTC_MS: "800", HOS_BUILD_SLOT_ATTEMPTS: "1" };
    const head = startTracked(slotEnv(d, { ...base, HOS_BUILD_SLOT_PEAK_MB: "14400" }));
    // The head is first in line: it has decided (held or waiting) before the others arrive.
    const t0 = Date.now();
    while (!fs.existsSync(path.join(d, "slot")) || !fs.readdirSync(path.join(d, "slot")).some((f) => /^(held|wait)-/.test(f))) {
      assert.ok(Date.now() - t0 < 10_000, "the head never decided");
      await new Promise((r) => setTimeout(r, 50));
    }
    // Two behind it, each 8 GB: one fits at a time, and neither beside the head.
    const behind = [startTracked(slotEnv(d, { ...base, HOS_BUILD_SLOT_PEAK_MB: "8000" })), startTracked(slotEnv(d, { ...base, HOS_BUILD_SLOT_PEAK_MB: "8000" }))];
    const results = await Promise.all([head, ...behind]);
    const said = results.map((r) => r.out).join("\n");
    for (const r of results) assert.strictEqual(r.code, 0, `a compile failed or was stopped after 30 s:\n${said}`);
    assert.match(results[0].out, /none of our compiles is running, so it starts with the idle margin \(1\.0 GB\)/);
    const runs = runsOf(d);
    const starts = runs.filter((x) => x.what === "start").sort((a, b) => a.at - b.at);
    const ends = runs.filter((x) => x.what === "end-ok").sort((a, b) => a.at - b.at);
    assert.strictEqual(ends.length, 3, JSON.stringify(runs));
    for (let i = 1; i < starts.length; i++) assert.ok(starts[i].at >= ends[i - 1].at, `run ${i} started beside another: ${JSON.stringify(runs)}`);
  } finally {
    clearTimeout(killer);
    fs.rmSync(d, { recursive: true, force: true });
  }
});

// ── the operator's games ──

const GAME = "hos-stand-in-game.exe";

/** The stand-in: node under a file name of its own, doing nothing until it is stopped. */
async function openGame(dir) {
  const exe = path.join(dir, GAME);
  fs.copyFileSync(process.execPath, exe);
  fs.chmodSync(exe, 0o755);
  const c = spawn(exe, ["-e", "console.log('open'); setInterval(() => {}, 1000)"], { windowsHide: true, stdio: ["ignore", "pipe", "ignore"] });
  await new Promise((resolve, reject) => {
    c.stdout.once("data", resolve);
    c.once("error", reject);
    c.once("exit", (code) => reject(new Error(`the stand-in ended (${code})`)));
  });
  return {
    pid: c.pid,
    close: () =>
      new Promise((resolve) => {
        if (c.exitCode !== null || c.signalCode !== null) return resolve();
        c.once("close", resolve);
        c.kill();
      }),
  };
}

/** A list of the test's own: the stand-in is a game, the program that fills this computer's screen
 *  is not looked for (somebody may be playing), and a closed game is closed at once unless asked. */
const listGames = (dir, builds = {}, lists = { apps: ["another-game.exe", GAME] }) =>
  fs.writeFileSync(
    path.join(dir, "apps.json"),
    JSON.stringify({ ...lists, not_games: [], names: { [GAME]: "Stand-in Game" }, builds: { closed_after_minutes: 0, full_screen_counts: false, ...builds } }),
  );

/** A compile of our crate through the slot that a test can watch while it runs. */
function watchFake(exe, env) {
  const c = spawn(exe, [process.execPath, FAKE, "--crate-name", "humanity_engine", "--emit=dep-info,link", "--test", "--cfg", 'feature="native"'], { env, windowsHide: true });
  const w = { out: "", kill: () => c.kill() };
  c.stdout.on("data", (d) => (w.out += d));
  c.stderr.on("data", () => {});
  w.done = new Promise((resolve) => c.on("close", (code) => resolve(code)));
  return w;
}

async function until(what, fn, ms = 15_000) {
  for (const end = Date.now() + ms; !fn(); ) {
    if (Date.now() > end) throw new Error(`never happened: ${what}`);
    await new Promise((r) => setTimeout(r, 25));
  }
}

/** Compiles in folders of their own beside the stand-in game, all of it ended whatever happens.
 *  Every compile needs 8,000 MB unless it says otherwise, and a game keeps 6 GB (6,144 MB). */
async function withGame(body, { open = true } = {}) {
  const EXE = wrapper();
  const dirs = [];
  const running = [];
  const root = tmp("game");
  const game = { close: async () => {}, open: async () => Object.assign(game, await openGame(root)) };
  if (open) await game.open();
  const watch = (dir, env) => {
    const w = watchFake(EXE, env);
    running.push(w);
    const runs = (what) => runsOf(dir).filter((x) => x.what === what);
    return Object.assign(w, {
      dir,
      env,
      free: (mb) => fs.writeFileSync(path.join(dir, "mem.txt"), `${mb} ${mb}`),
      started: () => runs("start"),
      status: () => spawnSync(EXE, ["--status"], { env, encoding: "utf8", windowsHide: true }).stdout,
      ledger: () => {
        const f = path.join(dir, "slot", "beside-games.txt");
        const lines = fs.existsSync(f) ? fs.readFileSync(f, "utf8").split("\n").filter(Boolean) : [];
        return lines.map((l) => ({ ...Object.fromEntries([...l.split(" game=")[0].matchAll(/(\w+)=(\S+)/g)].map((m) => [m[1], m[2]])), game: l.split(" game=")[1] }));
      },
    });
  };
  const start = ({ free = 12000, builds = {}, lists, ...extra } = {}) => {
    const d = tmp("game_slot");
    dirs.push(d);
    fs.writeFileSync(path.join(d, "mem.txt"), `${free} ${free}`);
    if (builds) listGames(d, builds, lists);
    return watch(d, slotEnv(d, { FAKE_RUSTC_DIR: d, FAKE_RUSTC_MS: "200", HOS_BUILD_SLOT_ATTEMPTS: "1", HOS_BUILD_SLOT_PEAK_MB: "8000", HOS_BUILD_SLOT_GAME_LOOK_MS: "200", ...extra }));
  };
  try {
    await body({ start, game, beside: (w, extra) => watch(w.dir, { ...w.env, ...extra }) });
  } finally {
    for (const w of running) w.kill();
    await game.close();
    await Promise.all(running.map((w) => w.done));
    for (const d of [...dirs, root]) fs.rmSync(d, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
  }
}

// 12,000 MB free: 8,000 fit, but not with the 6,144 the game keeps; 3,000 do.
const WAITS = "waiting: Stand-in Game is open, 11 GB free, this build needs 8 and leaves 6 for it";
const pause = (ms) => new Promise((r) => setTimeout(r, ms));

test("beside a game a build starts only when the game keeps its room, and by itself once it does", { skip: !measured && UNMEASURED }, async () => {
  await withGame(async ({ start, beside }) => {
    const big = start({ FAKE_RUSTC_MS: "1500" });
    // The slot switched off by whoever builds is no way past the operator's game.
    const off = start({ HUMANITY_BUILD_SLOT: "off" });
    for (const w of [big, off]) await until("a build that leaves the game too little says so, in numbers", () => w.out.includes(WAITS) || w.started().length);
    assert.deepStrictEqual([big.started().length, off.started().length], [0, 0], "neither started beside the game");
    // One that leaves the game its room goes past it.
    const small = beside(big, { HOS_BUILD_SLOT_PEAK_MB: "3000", FAKE_RUSTC_MS: "200" });
    assert.strictEqual(await Promise.race([small.done, pause(10_000).then(() => "still waiting")]), 0, small.out);
    assert.doesNotMatch(small.out, /waiting/i, "it passes without a word");
    await pause(1000); // five more looks
    assert.strictEqual(big.started().length, 1, "only the small one has compiled");
    assert.strictEqual(big.out.split("waiting: ").length - 1, 1, `it says so once: ${big.out}`);
    // The game goes on, and now there is room for both of them: a light game holds nobody up.
    big.free(20000);
    await until("it started beside the game", () => big.started().length === 2);
    assert.match(big.out, /going on after 0 min of making way: 19\.5 GB free now/);
    await pause(500);
    big.free(15000);
    assert.strictEqual(await big.done, 0, big.out);
    assert.deepStrictEqual(fs.readdirSync(path.join(big.dir, "slot")).filter((f) => /^(held|wait)-/.test(f)), []);
    // The ledger: what was decided, and the memory before and during.
    const lines = big.ledger();
    const about = (did, need) => lines.filter((l) => l.did === did && l.need_mb === need);
    assert.deepStrictEqual(lines.map((l) => [l.game, l.seen, l.keep_mb, l.processors].join(" ")), Array(5).fill("Stand-in Game list 6144 2"));
    assert.deepStrictEqual(about("waits", "8000").map((l) => l.free_mb), ["12000"]);
    assert.deepStrictEqual(about("goes", "8000").map((l) => l.free_mb), ["20000"]);
    assert.deepStrictEqual(about("ran", "8000").map((l) => [l.free_mb, l.free_low_mb]), [["20000", "15000"]]);
    assert.deepStrictEqual([about("waits", "3000").length, about("goes", "3000").length, about("ran", "3000").length], [0, 1, 1]);
  });
});

// SOMEBODY MEASURES THE GAME (2027-01-01). Seen red that day with the slot not looking at the mark ("no
// other began": 3 had), with a mark that no time ends and with one that its game's closing does not end
// ("still waiting").
test("while somebody measures the game no compile begins, and each does by itself once that is over", { skip: !measured && UNMEASURED }, async () => {
  const EXE = wrapper();
  await withGame(async ({ start, beside, game }) => {
    const file = (w) => path.join(w.dir, "slot", "measuring.txt");
    const ask = (w, ...args) => {
      const r = spawnSync(EXE, ["--measuring", ...args], { env: w.env, encoding: "utf8", windowsHide: true });
      return { code: r.status, text: r.stdout + r.stderr };
    };
    // The games' own rule is left out: nobody's list names the stand-in, so only the measuring holds.
    const free = { builds: null, free: 12000 };
    const waits = (w) => until("it says whom it waits for", () => /waiting: light next is measuring the game until \d\d:\d\d:\d\d/.test(w.out) || w.started().length > 1);

    const ended = (w) => Promise.race([w.done, pause(15_000).then(() => `still waiting: ${w.out}`)]);

    // What compiles already goes on, and whoever measures is told of it.
    const first = start({ ...free, FAKE_RUSTC_MS: "1500" });
    await until("the first compiles", () => first.started().length);
    assert.deepStrictEqual([ask(first).code, ask(first).text.trim()], [1, "nobody is measuring"]);
    const begun = ask(first, "10", "light next");
    assert.strictEqual(begun.code, 0, begun.text);
    assert.match(begun.text, /light next is measuring the game until \d\d:\d\d:\d\d.*: no new compile begins; no game is open[^]*STILL COMPILING, wait for it: humanity_engine/);
    assert.match(ask(first, "5", "another").text, /^light next is measuring the game until .* already/, "one at a time");
    // Whoever measures goes on for as long again, before it ends.
    const ends = () => +fs.readFileSync(file(first), "utf8").split(" ")[1];
    const before = ends();
    assert.strictEqual(ask(first, "30", "light next").code, 0);
    assert.ok(ends() > before + 19 * 60_000, `renewed: ${ends() - before} ms more`);

    // Held, also with the slot switched off; the status says why.
    const next = beside(first, { FAKE_RUSTC_MS: "100" });
    const off = beside(first, { FAKE_RUSTC_MS: "100", HUMANITY_BUILD_SLOT: "off" });
    await Promise.all([waits(next), waits(off)]);
    assert.strictEqual(await first.done, 0, "the one that ran has ended as ever");
    await pause(500);
    assert.strictEqual(first.started().length, 1, "no other began");
    assert.match(first.status(), /^held +light next is measuring the game until /m);
    // Nor does any of them wait longer than the measuring.
    assert.match(ask(first, "off").text, /^ended: light next was measuring/);
    assert.deepStrictEqual([await ended(next), await ended(off)], [0, 0]);
    assert.match(next.out, /nobody measures or plays HumanityOS any more after \d+ s; going on/);

    // At its time it ends by itself.
    const timed = start(free);
    await timed.done;
    ask(timed, "1", "light next");
    const over = Date.now() + 1500;
    fs.writeFileSync(file(timed), fs.readFileSync(file(timed), "utf8").replace(/^(\d+) \d+/, `$1 ${over}`));
    const later = beside(timed);
    assert.strictEqual(await ended(later), 0);
    const [, began] = later.started();
    assert.ok(began.at >= over && began.at < over + 5000, `it began ${began.at - over} ms after the end`);

    // With the game it ends too, long before its time.
    const gone = start(free);
    await gone.done;
    assert.match(ask(gone, "30", "light next", String(game.pid)).text, /it ends sooner when the game closes/);
    const held = beside(gone);
    await waits(held);
    assert.strictEqual(gone.started().length, 1, "held while the game is open");
    await game.close();
    assert.strictEqual(await ended(held), 0);
    assert.strictEqual(gone.started().length, 2);
    assert.match(ask(gone, "30", "light next", String(game.pid)).text, /is not running/);

    for (const no of ["0", "31", "ten"]) assert.strictEqual(ask(gone, no, "x").code, 2, no);
  });
});

test("just measuring names who asks and the open game; lint runs and test batches wait as a compile does", { skip: !measured && UNMEASURED }, () => {
  const exe = wrapper();
  const M = require("../lib/measuring.js");
  const dir = tmp("measuring");
  const before = process.env.HOS_BUILD_SLOT_DIR;
  const write = process.stdout.write;
  process.env.HOS_BUILD_SLOT_DIR = path.join(dir, "slot");
  try {
    const server = { pid: 4, cmd: "HumanityOS.exe --headless" };
    const games = () => [server, { pid: process.pid, cmd: "HumanityOS.exe --play" }];
    let said = "";
    process.stdout.write = (t) => ((said += t), true);
    assert.strictEqual(BS.measuring(["10"], { exe, games }), 0);
    process.stdout.write = write;
    assert.match(said, /it ends sooner when the game closes/);
    const mark = fs.readFileSync(path.join(dir, "slot", "measuring.txt"), "utf8").trim().split(" ");
    assert.deepStrictEqual([mark[2], mark.slice(4).join(" ")], [String(process.pid), path.basename(REPO)]);
    assert.match(M.who(exe), /is measuring the game until/);
    // It waits, says so once, and goes on when that is over.
    const lines = [];
    const until = Date.now() + 1200;
    fs.writeFileSync(path.join(dir, "slot", "measuring.txt"), [mark[0], until, 0, 0, "light next"].join(" "));
    M.wait("run-lints", { slot: exe, everyMs: 100, say: (l) => lines.push(l) });
    assert.ok(Date.now() >= until);
    assert.match(lines.join("|"), /^run-lints: waiting, light next is measuring[^|]*$/);
    assert.strictEqual(M.who(path.join(dir, "no-such-slot.exe")), null, "no slot here: nobody measures");
  } finally {
    process.stdout.write = write;
    if (before === undefined) delete process.env.HOS_BUILD_SLOT_DIR;
    else process.env.HOS_BUILD_SLOT_DIR = before;
    fs.rmSync(dir, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
  }
});

// Seen red 2026-12-26 with `also_make_way` not read: the build started beside it.
test("a build makes way for a recording or a film being cut as for a game", { skip: !measured && UNMEASURED }, async () => {
  await withGame(async ({ start, game }) => {
    const w = start({ lists: { apps: ["another-game.exe"], also_make_way: [GAME] } });
    await until("it waits, and says for what", () => w.out.includes(WAITS) || w.started().length);
    assert.strictEqual(w.started().length, 0, "it started beside it");
    await game.close();
    assert.strictEqual(await w.done, 0, w.out);
  });
});

test("a game counts as closed only after a while, and until then its memory is still its own", { skip: !measured && UNMEASURED }, async () => {
  await withGame(async ({ start, game }) => {
    const w = start({ builds: { closed_after_minutes: 0.05 } }); // 3 seconds
    await until("it waits", () => w.out.includes(WAITS));
    await game.close();
    const closed = Date.now();
    w.free(30000); // what the game held is free, for the moment
    assert.strictEqual(await w.done, 0, w.out);
    const after = w.started()[0].at - closed;
    assert.ok(after >= 2500, `a game that starts again found a build in its place ${after} ms after it closed`);
  });
});

test("the time a game is open counts for neither of the slot's limits", { skip: !measured && UNMEASURED }, async () => {
  await withGame(async ({ start, game }) => {
    // 3 seconds each, and never room: what ends the wait for memory is the limit alone.
    const both = [start({ free: 3000, HOS_BUILD_SLOT_MAX_WAIT_MIN: "0.05" }), start({ free: 3000, HOS_BUILD_SLOT_IDLE_WAIT_MIN: "0.05" })];
    for (const w of both) await until("both make way for the game", () => w.out.includes("waiting: Stand-in Game is open, 2 GB free") || w.started().length);
    await pause(4000); // past both limits
    for (const w of both) assert.strictEqual(w.started().length, 0, `a limit ended the wait beside the game: ${w.out}`);
    await game.close();
    const closed = Date.now();
    for (const w of both) {
      assert.strictEqual(await w.done, 0, w.out);
      const after = w.started()[0].at - closed;
      assert.ok(after >= 2500, `it waited for memory a time of its own (it started ${after} ms after the game closed): ${w.out}`);
    }
    assert.match(both[0].out, /WAITED 0 min, the ceiling/);
    assert.match(both[1].out, /although the machine has no room/);
  });
});

test("with no list, a broken one or the operator's switch off, builds run beside a game as before", { skip: !measured && UNMEASURED }, async () => {
  await withGame(async ({ start }) => {
    const waits = start(); // the control: the same compile, the same game, the list read
    await until("the control waits", () => waits.out.includes(WAITS));
    const none = start({ builds: null });
    fs.writeFileSync(path.join(waits.dir, "broken.json"), `{ "apps": ["${GAME}",] }`);
    const broken = start({ HOS_BUILD_SLOT_APPS_FILE: path.join(waits.dir, "broken.json") });
    const off = start({ builds: { make_way: false } });
    for (const [what, w] of Object.entries({ none, broken, off })) {
      assert.strictEqual(await w.done, 0, w.out);
      assert.doesNotMatch(w.out, /waiting: /, what);
      assert.deepStrictEqual(w.ledger(), [], what);
    }
    assert.strictEqual(waits.started().length, 0, "the control still waits");
    // The switch turned off while a build waits: it goes on, the game still open.
    listGames(waits.dir, { make_way: false });
    assert.strictEqual(await waits.done, 0, waits.out);
  });
});

test("a compile gives a game that opens its processors and the disk, and takes them back after", { skip: !windows && "processors and disk priority are set on Windows only" }, async () => {
  await withGame(async ({ start, game }) => {
    const w = start({ free: 30000, builds: { processors: 1 }, FAKE_RUSTC_MS: "30000" });
    const has = () => (w.status().match(/on (\d+) of \d+ processors, (\w+) disk priority/) || []).slice(1).join(" ");
    await until("it compiles", () => w.started().length);
    const [processors, disk] = has().split(" ");
    assert.ok(Number(processors) >= 2 && ["low", "normal"].includes(disk), w.status()); // GitHub's Windows runs everything at "low"
    await game.open();
    await until(`it has one processor and the lowest disk priority (it has: ${has()})`, () => has() === "1 lowest");
    await until("it says so", () => w.out.includes("Stand-in Game opened: this build goes on beside it, on 1 processor and with the lowest disk priority"));
    // The PC share guard sets every compile's processors every few seconds: it does not undo this.
    const pid = w.started()[0].pid;
    spawnSync("powershell", ["-NoProfile", "-Command", `(Get-Process -Id ${pid}).ProcessorAffinity = 3`], { windowsHide: true });
    assert.strictEqual(has(), "1 lowest", "the share guard's wider setting won");
    await game.close();
    await until("it has the computer back, and the disk as it was", () => Number(has().split(" ")[0]) >= 2 && has().split(" ")[1] === disk);
    await until("it says so", () => w.out.includes("Stand-in Game closed: this build has the computer back"));
    process.kill(pid); // the stand-in compile, long before its time
  }, { open: false });
});

// On GitHub only: anywhere else it would cover the screen of whoever sits at the computer.
test("a program that fills the screen is a game, an ordinary window as large as the screen is not", { skip: !(windows && process.env.GITHUB_ACTIONS) && "a real full-screen window: GitHub's Windows only" }, async () => {
  const exe = wrapper();
  const d = tmp("full_screen");
  const show = async (style, grow) => {
    const ps = `Add-Type -AssemblyName System.Windows.Forms; $f = New-Object Windows.Forms.Form; $f.FormBorderStyle = '${style}'; $f.StartPosition = 'Manual'; $b = [Windows.Forms.Screen]::PrimaryScreen.Bounds; $b.Inflate(${grow}, ${grow}); $f.Bounds = $b; $f.TopMost = $true; $f.Add_Shown({ $f.Activate(); [Console]::Out.WriteLine('shown') }); [Windows.Forms.Application]::Run($f)`;
    const c = spawn("powershell", ["-NoProfile", "-STA", "-Command", ps]);
    await new Promise((r) => c.stdout.once("data", r));
    await pause(1500);
    const games = (list) => {
      fs.writeFileSync(path.join(d, "apps.json"), JSON.stringify(list));
      return spawnSync(exe, ["--games"], { env: slotEnv(d), encoding: "utf8", windowsHide: true }).stdout.split(/\r?\n/).filter((l) => /^(open|fills)/.test(l));
    };
    const said = [games({ not_games: [], names: { "powershell.exe": "A New Game" } }), games({ not_games: ["powershell.exe"] })];
    await new Promise((r) => (c.once("close", r), c.kill()));
    return said;
  };
  try {
    assert.deepStrictEqual(await show("None", 0), [["fills_the_screen=powershell.exe", "open=A New Game\tscreen"], ["fills_the_screen=powershell.exe", "open=none"]]);
    assert.deepStrictEqual(await show("Sizable", 8), [["fills_the_screen=none", "open=none"], ["fills_the_screen=none", "open=none"]]);
  } finally {
    fs.rmSync(d, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
  }
});

test("the slot and the rigs read one list, the one beside the slot's own checkout", () => {
  const exe = wrapper();
  const d = tmp("game_list");
  try {
    const MG = require("../lib/machine-guard.js");
    const env = { ...process.env, HOS_BUILD_SLOT_DIR: path.join(d, "slot") };
    delete env.HOS_BUILD_SLOT_APPS_FILE;
    const copy = path.join(d, ".cargo", path.basename(exe));
    const list = path.join(d, "scripts", "lib", "operator-apps.json");
    for (const f of [copy, list]) fs.mkdirSync(path.dirname(f), { recursive: true });
    fs.copyFileSync(exe, copy);
    const missing = spawnSync(copy, ["--games"], { env, encoding: "utf8", windowsHide: true });
    assert.match(missing.stdout, /cannot be read: builds make way for no game/);
    // An older list, without what is no game: the desktop fills the screen too, so the screen says nothing then.
    fs.writeFileSync(list, JSON.stringify({ apps: [GAME] }));
    assert.match(spawnSync(copy, ["--games"], { env, encoding: "utf8", windowsHide: true }).stdout, /^full_screen_counts=false\r?$/m);
    fs.copyFileSync(path.join(REPO, "scripts", "lib", "operator-apps.json"), list);
    const r = spawnSync(copy, ["--games"], { env, encoding: "utf8", windowsHide: true });
    assert.strictEqual(r.status, 0, r.stdout + r.stderr);
    assert.match(r.stdout, /^make_way=true\r?\nkeep_free_mb=6144\r?\nprocessors=2\r?\nclosed_after_s=120\r?\nfull_screen_counts=true\r?$/m);
    const apps = r.stdout.split(/\r?\n/).filter((l) => l.startsWith("app=")).map((l) => l.slice(4).split("\t"));
    assert.deepStrictEqual(apps.map((a) => a[0]), MG.OPERATOR_APPS);
    const also = r.stdout.split(/\r?\n/).filter((l) => l.startsWith("also=")).map((l) => l.slice(5));
    assert.deepStrictEqual(also, ["obs64.exe\tOBS Studio", "resolve.exe\tDaVinci Resolve"], "for the builds alone, not in the rigs' list");
    for (const [file, name] of apps) assert.ok(name && !name.includes("win64") && name !== file.replace(/\.exe$/, ""), `${file} has no name a person knows it by ("names" in operator-apps.json)`);
  } finally {
    fs.rmSync(d, { recursive: true, force: true });
  }
});

test("an out-of-memory death is retried; an ordinary error is not, and is shown", { skip: !measured && UNMEASURED }, async () => {
  const exe = wrapper();
  const d = tmp("retry");
  try {
    const env = slotEnv(d, { FAKE_RUSTC_DIR: d, FAKE_RUSTC_MODE: "oom-once", HOS_BUILD_SLOT_PEAK_MB: "1000" });
    const r = await startFake(exe, env);
    assert.strictEqual(r.code, 0, r.out + r.err);
    assert.match(r.out, /OUT OF MEMORY on attempt 1 of 3: "LLVM ERROR: out of memory"/);
    assert.match(r.out, /attempt 2 SUCCEEDED/);
    assert.ok(!r.err.includes("LLVM ERROR"), "the dead attempt's error is not passed on to cargo");
    assert.match(fs.readFileSync(path.join(d, "slot", "oom-retries.txt"), "utf8"), /attempt=1 .*LLVM ERROR/);
  } finally {
    fs.rmSync(d, { recursive: true, force: true });
  }
  const e = tmp("typeerror");
  try {
    const env = slotEnv(e, { FAKE_RUSTC_DIR: e, FAKE_RUSTC_MODE: "type-error", HOS_BUILD_SLOT_PEAK_MB: "1000" });
    const r = await startFake(exe, env);
    assert.strictEqual(r.code, 1);
    assert.match(r.err, /mismatched types/, "the held-back error reaches cargo");
    assert.ok(!/OUT OF MEMORY/.test(r.out), "not retried");
    assert.strictEqual(runsOf(e).filter((x) => x.what === "start").length, 1);
  } finally {
    fs.rmSync(e, { recursive: true, force: true });
  }
});

// The physical need is learned from the whole tree's working set (2026-11-14): rustc's own leaves
// out the linker it starts at the end. A bin crate links, so its tree is rustc AND the linker.
// RED with the tree watch switched off (TreeWatch::finish returning 0, so the ledger fell back to
// rustc's own working set), 2026-11-14: "the tree's working set (73 MB) counts the linker beside
// rustc's own (73 MB)" failed; with the watch on, 133 MB against 70 MB.
//
// IT FAILED UNDER LOAD, AND THE WATCH WAS WRONG (2026-11-15): twice in loaded runs, passing alone.
// The watch only LISTED the job's processes every 200 ms, and this tiny bin's whole link takes less
// than that, so whenever the link fell between two listings it was never seen: reproduced the same
// day, "working set 77 MB (rustc alone 77 MB)" in 1 of 5 builds beside another compile, and 1 of 10
// on a quiet machine. The watch now opens each process the moment the job's notice says it joined
// (TreeWatch in hos-build-slot.rs), and this test stretches the listing to 10 minutes
// (HOS_BUILD_SLOT_TREE_LIST_MS), so only the notices can count the linker: the event itself, not a
// race between a link and a poll. 10 of 10 builds counted it (134 MB against 74 MB). RED with the
// notices switched off (no port, the listing alone), 3 of 3 builds: "working set 76 MB (rustc alone
// 76 MB)"; and RED again with TreeWatch::finish returning 0 (the evidence above), 2026-11-15: "the
// tree's working set (75 MB) counts the linker beside rustc's own (75 MB)".
test("real cargo, real rustc: a linked crate's ledger line counts the linker's working set too", { skip: !windows && "Windows job objects: /proc is looked at every 200 ms and a tiny link can end between two looks" }, () => {
  const exe = wrapper();
  const d = tmp("cargo_ws");
  try {
    const crate = path.join(d, "tinybin");
    fs.mkdirSync(path.join(crate, "src"), { recursive: true });
    fs.writeFileSync(path.join(crate, "Cargo.toml"), '[package]\nname = "tinybin"\nversion = "0.1.0"\nedition = "2021"\n\n[workspace]\n');
    fs.writeFileSync(path.join(crate, "src", "main.rs"), 'fn main() {\n    let v: Vec<String> = (0..1000).map(|i| format!("{i}")).collect();\n    println!("{}", v.len());\n}\n');
    const env = slotEnv(d, { CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER: exe, CARGO_TARGET_DIR: path.join(d, "t"), HOS_BUILD_SLOT_TREE_LIST_MS: "600000" });
    const r = spawnSync("cargo", ["build"], { cwd: crate, encoding: "utf8", env });
    assert.strictEqual(r.status, 0, r.stdout + r.stderr);
    const log = fs.readFileSync(path.join(d, "slot", "build-slot.log"), "utf8");
    const m = /done tinybin \(other-build-none\) .* working set (\d+) MB \(rustc alone (\d+) MB\)/.exec(log);
    assert.ok(m, log);
    const [tree, own] = [Number(m[1]), Number(m[2])];
    assert.ok(own > 0 && tree > own, `the tree's working set (${tree} MB) counts the linker beside rustc's own (${own} MB)`);
    const line = fs.readFileSync(path.join(d, "slot", "peaks.txt"), "utf8").trim().split(" ");
    assert.strictEqual(Number(line[4]), tree, "the ledger keeps the tree's working set");
  } finally {
    fs.rmSync(d, { recursive: true, force: true });
  }
});

test("real cargo, real rustc: a compile capped into running out of memory is retried to success", { skip: !windows && "job objects are Windows" }, () => {
  const exe = wrapper();
  const d = tmp("cargo_oom");
  try {
    const crate = path.join(d, "tiny");
    fs.mkdirSync(path.join(crate, "src"), { recursive: true });
    fs.writeFileSync(path.join(crate, "Cargo.toml"), '[package]\nname = "tiny"\nversion = "0.1.0"\nedition = "2021"\n\n[workspace]\n');
    fs.writeFileSync(path.join(crate, "src", "lib.rs"), "pub fn add(a: u32, b: u32) -> u32 { a + b }\n");
    const build = (attempts, target) =>
      spawnSync("cargo", ["build"], {
        cwd: crate,
        encoding: "utf8",
        env: slotEnv(d, {
          CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER: exe,
          CARGO_TARGET_DIR: path.join(d, target),
          HOS_BUILD_SLOT_PEAK_MB: "500",
          HOS_BUILD_SLOT_TEST_OOM_MB: "40",
          HOS_BUILD_SLOT_ATTEMPTS: String(attempts),
        }),
      });
    // Red control: one attempt, and the capped rustc's death is the build's.
    const red = build(1, "t1");
    assert.notStrictEqual(red.status, 0, "a rustc capped at 40 MB must fail, or this test proves nothing:\n" + red.stdout + red.stderr);
    assert.match(red.stderr + red.stdout, /E0786|only metadata stub found|os error 1455|memory allocation of/);
    // Through the slot with retries: the same build succeeds.
    const green = build(3, "t3");
    assert.strictEqual(green.status, 0, green.stdout + green.stderr);
    assert.match(green.stdout, /OUT OF MEMORY on attempt 1 of 3/);
    assert.match(green.stdout, /attempt 2 SUCCEEDED/);
  } finally {
    fs.rmSync(d, { recursive: true, force: true });
  }
});

test("the health check names a missing, stale or foreign wrapper and says the fix", () => {
  const exe = wrapper();
  const root = tmp("health");
  try {
    const P = BS.paths(root);
    fs.mkdirSync(path.dirname(P.src), { recursive: true });
    fs.copyFileSync(SRC, P.src);
    let v = BS.verdict(BS.inspect(root));
    assert.strictEqual(v.state, "not-installed");
    fs.mkdirSync(P.dir, { recursive: true });
    fs.writeFileSync(P.config, "[build]\njobs = 4\n");
    v = BS.verdict(BS.inspect(root));
    assert.strictEqual(v.state, "foreign-config");
    fs.writeFileSync(P.config, BS.configText());
    v = BS.verdict(BS.inspect(root));
    assert.strictEqual(v.state, "missing");
    assert.match(v.lines.join("\n"), /BUILD SLOT MISSING[\s\S]*just build-slot/);
    fs.copyFileSync(exe, P.exe);
    v = BS.verdict(BS.inspect(root));
    assert.strictEqual(v.state, "ok", v.lines.join("\n"));
    fs.appendFileSync(P.src, "\n// a change to the source after the exe was built\n");
    v = BS.verdict(BS.inspect(root));
    assert.strictEqual(v.state, "stale");
    assert.match(v.lines.join("\n"), /BUILD SLOT STALE[\s\S]*just build-slot/);
    // Line endings alone are not a change (a CRLF checkout and an LF one agree).
    const lf = fs.readFileSync(SRC, "utf8").replace(/\r\n/g, "\n");
    fs.writeFileSync(P.src, lf.replace(/\n/g, "\r\n"));
    assert.strictEqual(BS.verdict(BS.inspect(root)).state, "ok");
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test("the sccache wrapper's own unit tests pass (rustc --test on its source)", () => {
  const p = RC.plan({ src: SCC_SRC, name: "hos-sccache-tests", cacheDir: CACHE, args: ["--test", "--edition", "2021", "-A", "warnings"], env: {}, cwd: REPO });
  const b = RC.buildSync(p);
  assert.ok(b.ok, b.stderr);
  const r = spawnSync(b.exe, [], { encoding: "utf8" });
  assert.strictEqual(r.status, 0, r.stdout + r.stderr);
  assert.match(r.stdout, /test result: ok/);
});

test("the config names the sccache wrapper only when chosen, under [build], and a plain install keeps the choice", () => {
  const on = BS.configText({ sccache: true });
  const off = BS.configText();
  assert.ok(on.includes(BS.SCCACHE_LINE) && !off.includes(BS.SCCACHE_LINE));
  assert.ok(on.indexOf(BS.SCCACHE_LINE) > on.indexOf("[build]"), "the line sits in the [build] table");
  assert.ok(!/^\[(?!build\])/m.test(on), "no other table comes between [build] and the line");
  // install's choice, with a stand-in for the compile (a copy of the cached builds).
  const slotExe = wrapper();
  const sccExe = sccWrapper();
  const root = tmp("choice");
  try {
    const P = BS.paths(root);
    fs.mkdirSync(path.dirname(P.src), { recursive: true });
    fs.copyFileSync(SRC, P.src);
    fs.copyFileSync(SCC_SRC, P.sccacheSrc);
    const compileFn = (src, out) => {
      fs.mkdirSync(path.dirname(out), { recursive: true });
      fs.copyFileSync(src === P.src ? slotExe : sccExe, out);
      return BS.sourceHash(src);
    };
    const cfg = () => fs.readFileSync(P.config, "utf8");
    const log = console.log;
    console.log = () => {};
    try {
      BS.install(root, { compileFn });
      assert.ok(!cfg().includes(BS.SCCACHE_LINE), "off unless chosen");
      BS.install(root, { compileFn, sccache: true });
      assert.ok(cfg().includes(BS.SCCACHE_LINE));
      assert.ok(fs.existsSync(P.sccacheExe), "the wrapper exists before the config names it");
      BS.install(root, { compileFn });
      assert.ok(cfg().includes(BS.SCCACHE_LINE), "a plain install (and so ensure) keeps the machine's choice");
      BS.install(root, { compileFn, sccache: false });
      assert.ok(!cfg().includes(BS.SCCACHE_LINE), "--no-sccache takes it out");
      assert.strictEqual(JSON.parse(fs.readFileSync(P.info, "utf8")).sccache, false);
    } finally {
      console.log = log;
    }
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test("the health check names a missing or stale sccache wrapper, and says when sccache is off", () => {
  const exe = wrapper();
  const scc = sccWrapper();
  const root = tmp("scchealth");
  try {
    const P = BS.paths(root);
    fs.mkdirSync(path.dirname(P.src), { recursive: true });
    fs.copyFileSync(SRC, P.src);
    fs.copyFileSync(SCC_SRC, P.sccacheSrc);
    fs.mkdirSync(P.dir, { recursive: true });
    fs.copyFileSync(exe, P.exe);
    fs.writeFileSync(P.config, BS.configText());
    let v = BS.verdict(BS.inspect(root));
    assert.strictEqual(v.state, "ok", v.lines.join("\n"));
    assert.match(v.lines.join("\n"), /sccache: off for this machine/);
    fs.writeFileSync(P.config, BS.configText({ sccache: true }));
    v = BS.verdict(BS.inspect(root));
    assert.strictEqual(v.state, "missing");
    assert.match(v.lines.join("\n"), /SCCACHE WRAPPER MISSING[\s\S]*could not execute process[\s\S]*just build-slot[\s\S]*--no-sccache/);
    fs.copyFileSync(scc, P.sccacheExe);
    v = BS.verdict(BS.inspect(root));
    assert.strictEqual(v.state, "ok", v.lines.join("\n"));
    assert.match(v.lines.join("\n"), /sccache: (on for the dependency crates|wired, but no sccache on PATH)/);
    fs.appendFileSync(P.sccacheSrc, "\n// a change after the exe was built\n");
    v = BS.verdict(BS.inspect(root));
    assert.strictEqual(v.state, "stale");
    assert.match(v.lines.join("\n"), /SCCACHE WRAPPER STALE[\s\S]*just build-slot/);
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

const HAS_SCCACHE = spawnSync(process.env.HOS_SCCACHE || "sccache", ["--version"], { encoding: "utf8" }).status === 0;

/** A port nothing listens on now, chosen by the system. A random one from a fixed range could be in
 *  use by another program or another session's run of this test. */
function freePort() {
  return new Promise((resolve, reject) => {
    const s = net.createServer();
    s.on("error", reject);
    s.listen(0, "127.0.0.1", () => {
      const { port } = s.address();
      s.close(() => resolve(port));
    });
  });
}

// The test's sccache server lives as long as the test needs it, not as long as a clock allows
// (BUG-592, 2026-12-21). sccache stops a server that has had no request for SCCACHE_IDLE_TIMEOUT
// seconds, and in client-side mode a build sends it requests only around each dependency compile:
// none while rustc runs, none while our crates wait and compile in the slot. With about seven
// sessions compiling and the whole rig suite beside it, a build spent more than the test's 60 s
// after its one dependency compile, the server stopped, and the last read came back all zeros:
// `sccache --show-stats` with no server prints zero counts and exits 0. So:
//   - while cargo runs, one stats request every 10 s (any request restarts the idle clock), so no
//     build however slow outlives the server; a server left by a killed run still stops by itself
//     2 minutes after its last request;
//   - counts() refuses to read a server that is not there, and says why from the server's own log;
//   - the builds name a cache folder of their own (in client-side mode a build's sccache uses the
//     server's cache, so it is never written), and counts() refuses a server whose cache is that
//     folder: the test's server stopped and a build's sccache started another, whose counts begin
//     again at zero (the folder is never made, the last check);
//   - the port is one the system says is free, and the server reads the test's own config (none of
//     the machine's sccache settings, and 2 minutes to start on a busy machine instead of 10 s).
// Seen red before the fix, the field failure reproduced: with the member held 75 s in the slot after
// itoa compiled (its fake memory), "after the clear itoa is compiled again, not read back:
// {"executed":0,"hits":0,"misses":0,"notCached":0}" in 4 runs of 5. Seen after the fix: the member
// held 150 s, beyond the 120 s idle timeout, passes; the same hold with the stats requests taken out
// fails with "the test's sccache server on port N is gone" (its log: stopped 121 s after it started);
// the server stopped by hand before the last read fails the same way; the server stopped after the
// first build fails with "the server answering on port N is not the test's own".
test("real cargo, real sccache: a dependency is read back, our crate never reaches it, and either switch turns it off", { skip: !HAS_SCCACHE && "no sccache on PATH (CI has none)" }, async (t) => {
  const slot = wrapper();
  const scc = sccWrapper();
  const d = tmp("sccache");
  const port = String(await freePort());
  const conf = path.join(d, "sccache.conf");
  fs.writeFileSync(conf, "server_startup_timeout_ms = 120000\n");
  const serverLog = path.join(d, "sccache-server.log");
  const sccEnv = { SCCACHE_CONF: conf, SCCACHE_DIR: path.join(d, "cache"), SCCACHE_SERVER_PORT: port, SCCACHE_IDLE_TIMEOUT: "120", SCCACHE_CACHE_SIZE: "1G" };
  // The cache folder a server started by a build's own sccache would use: never the test's.
  const strayCache = path.join(d, "cache-of-a-server-a-build-started");
  const SCC = process.env.HOS_SCCACHE || "sccache";
  const sccache = (args, extra = {}) => spawnSync(SCC, args, { encoding: "utf8", windowsHide: true, env: { ...process.env, ...sccEnv, ...extra } });
  // The server's last lines (it logs its start, its stop and why), colours taken out.
  const serverSaid = () => (fs.existsSync(serverLog) ? fs.readFileSync(serverLog, "utf8").replace(/\x1b\[[0-9;]*m/g, "").trim().split("\n").slice(-6).join("\n") : "(the server wrote no log)");
  // The log is the server's alone: the builds' own sccache processes stay quiet, because cargo
  // reads their output as the compiler's.
  const startServer = () => {
    const r = sccache(["--start-server"], { SCCACHE_LOG: "info", SCCACHE_ERROR_LOG: serverLog });
    assert.strictEqual(r.status, 0, `the test's own sccache server starts on port ${port}:\n${r.stdout}${r.stderr}`);
    assert.strictEqual(BS.sccacheServerUp(port), true, `sccache --start-server returned, but nothing answers on port ${port}. The server's log:\n${serverSaid()}`);
  };
  const counts = () => {
    assert.strictEqual(
      BS.sccacheServerUp(port),
      true,
      `the test's sccache server on port ${port} is gone, so its counts cannot be read (sccache --show-stats would print zeros, as if it had seen nothing). It stops by itself after ${sccEnv.SCCACHE_IDLE_TIMEOUT} s with no request, which the request every 10 s during a build prevents; a stop sooner than that after its last activity came from outside (sccache --stop-server on this port, or a crash). The last lines of its log:\n${serverSaid()}`,
    );
    const j = JSON.parse(sccache(["--show-stats", "--stats-format", "json"]).stdout);
    const m = /^Local disk: "(.*)"$/.exec(j.cache_location || "");
    const at = m ? path.resolve(m[1].replace(/\\\\/g, "\\")).toLowerCase() : "";
    assert.strictEqual(at, path.resolve(sccEnv.SCCACHE_DIR).toLowerCase(), `the server answering on port ${port} is not the test's own (its cache: ${j.cache_location}): the test's server stopped and a build's sccache started another, whose counts begin again at zero. The test server's log:\n${serverSaid()}`);
    const s = j.stats;
    const rust = (c) => (c && c.counts && c.counts.Rust) || 0;
    return { executed: s.requests_executed, hits: rust(s.cache_hits), misses: rust(s.cache_misses), notCached: Object.values(s.not_cached || {}).reduce((a, b) => a + b, 0) };
  };
  // Cargo's own options, never CARGO_* variables: sccache hashes every CARGO_* variable it sees.
  // Started, not run to the end in one call, so the server gets its stats request every 10 s while
  // cargo runs; the result comes once cargo and the last request are both done.
  const build = (target, extra = {}) =>
    new Promise((resolve) => {
      const args = ["build", "--offline", "--target-dir", path.join(d, target), "--config", `build.rustc-wrapper='${scc.replace(/\\/g, "/")}'`, "--config", `build.rustc-workspace-wrapper='${slot.replace(/\\/g, "/")}'`];
      const c = spawn("cargo", args, { cwd: ws, windowsHide: true, env: { ...slotEnv(d), ...sccEnv, SCCACHE_DIR: strayCache, HUMANITY_NO_REUSE: "", HUMANITY_NO_SCCACHE: "", ...extra } });
      let stdout = "";
      let stderr = "";
      c.stdout.on("data", (x) => (stdout += x));
      c.stderr.on("data", (x) => (stderr += x));
      let ping = null;
      const keepAlive = setInterval(() => {
        if (ping) return;
        ping = new Promise((done) => {
          const p = spawn(SCC, ["--show-stats"], { windowsHide: true, stdio: "ignore", env: { ...process.env, ...sccEnv } });
          p.on("error", done);
          p.on("close", done);
        }).then(() => (ping = null));
      }, 10_000);
      let settled = false;
      const finish = (status, err) => {
        if (settled) return;
        settled = true;
        clearInterval(keepAlive);
        Promise.resolve(ping).then(() => resolve({ status, stdout, stderr: err ? `${stderr}\ncould not start cargo: ${err.message}` : stderr }));
      };
      c.on("error", (e) => finish(null, e));
      c.on("close", (code) => finish(code));
    });
  // A workspace of two: the root, and a member it depends on; both use itoa from the registry.
  const ws = path.join(d, "ws");
  try {
    fs.mkdirSync(path.join(ws, "src"), { recursive: true });
    fs.mkdirSync(path.join(ws, "member", "src"), { recursive: true });
    fs.writeFileSync(path.join(ws, "Cargo.toml"), '[package]\nname = "sccroot"\nversion = "0.1.0"\nedition = "2021"\n\n[dependencies]\nitoa = "1"\nsccmember = { path = "member" }\n\n[workspace]\nmembers = [".", "member"]\n');
    fs.writeFileSync(path.join(ws, "member", "Cargo.toml"), '[package]\nname = "sccmember"\nversion = "0.1.0"\nedition = "2021"\n\n[dependencies]\nitoa = "1"\n');
    fs.writeFileSync(path.join(ws, "member", "src", "lib.rs"), "pub fn f(n: u32) -> String { itoa::Buffer::new().format(n).to_string() }\n");
    fs.writeFileSync(path.join(ws, "src", "lib.rs"), "pub fn g() -> String { sccmember::f(7) }\n");
    startServer();
    const first = await build("t1");
    if (first.status !== 0 && /offline|no matching package|failed to select|could not find|not found in registry/i.test(first.stderr)) {
      t.skip("itoa is not in this machine's cargo registry (the build is --offline)");
      return;
    }
    assert.strictEqual(first.status, 0, first.stdout + first.stderr);
    const a = counts();
    assert.ok(a.misses + a.hits >= 1, `the dependency went through sccache: ${JSON.stringify(a)}`);
    const second = await build("t2");
    assert.strictEqual(second.status, 0, second.stderr);
    const b = counts();
    assert.strictEqual(b.hits - a.hits, 1, `a fresh target reads itoa back: ${JSON.stringify(a)} -> ${JSON.stringify(b)}`);
    assert.strictEqual(b.misses, a.misses, "and compiles nothing through sccache");
    assert.strictEqual(a.notCached + b.notCached, 0, "our two crates never reached sccache (the slot's compiles pass straight on)");
    const slotLog = fs.readFileSync(path.join(d, "slot", "build-slot.log"), "utf8");
    assert.match(slotLog, /done sccmember/, "the member still took its turn in the slot");
    for (const sw of ["HUMANITY_NO_SCCACHE", "HUMANITY_NO_REUSE"]) {
      const before = counts();
      const r = await build(`t-${sw}`, { [sw]: "1" });
      assert.strictEqual(r.status, 0, r.stderr);
      assert.deepStrictEqual(counts(), before, `${sw}=1: sccache saw nothing`);
    }
    // just sccache-clear empties the cache this server uses (its SCCACHE_DIR), and the next build
    // compiles the dependency again.
    const saved = {};
    for (const k of Object.keys(sccEnv)) {
      saved[k] = process.env[k];
      process.env[k] = sccEnv[k];
    }
    const log = console.log;
    console.log = () => {};
    let cleared;
    try {
      cleared = BS.sccacheClear();
    } finally {
      console.log = log;
      for (const [k, v] of Object.entries(saved)) {
        if (v === undefined) delete process.env[k];
        else process.env[k] = v;
      }
    }
    assert.strictEqual(cleared, 0, "sccache-clear succeeded");
    assert.strictEqual(BS.sccacheServerUp(port), false, `sccache-clear stopped the server: nothing answers on port ${port} once it returns`);
    const left = fs.existsSync(sccEnv.SCCACHE_DIR) ? fs.readdirSync(sccEnv.SCCACHE_DIR) : [];
    assert.deepStrictEqual(left, [], "the cache folder is empty");
    startServer();
    const again = await build("t-after-clear");
    assert.strictEqual(again.status, 0, again.stderr);
    const c = counts();
    assert.ok(c.misses >= 1 && c.hits === 0, `after the clear itoa is compiled again, not read back: ${JSON.stringify(c)}`);
    assert.ok(!fs.existsSync(strayCache), "no build's sccache started a server of its own (its cache folder was never made)");
  } finally {
    sccache(["--stop-server"]);
    BS.sccacheWaitStopped(port); // it lets go of its log file, which is in the folder deleted next
    fs.rmSync(d, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
  }
});

// THE OPERATOR PLAYS HUMANITYOS ITSELF (2027-01-01): compiles of three sessions took that game down to 10 pictures a second. Seen
// red with `held_by` not asking for it ("no other began": 3 had).
test("while the operator plays HumanityOS no compile begins, and its base service holds none up", { skip: !measured && UNMEASURED }, async () => {
  await withGame(async ({ start, beside }) => {
    const dir = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hos-own-game-"));
    const own = path.join(dir, process.platform === "win32" ? "HumanityOS.exe" : "HumanityOS");
    fs.copyFileSync(process.execPath, own);
    fs.chmodSync(own, 0o755);
    const play = async (mb) => {
      const child = spawn(own, ["-e", `const held = Buffer.alloc(${mb} * 1048576, 1); console.log("up", held.length); setTimeout(() => {}, 120000)`], { stdio: ["ignore", "pipe", "ignore"], windowsHide: true });
      const closed = new Promise((ok) => child.on("exit", ok));
      await new Promise((ok) => child.stdout.once("data", ok));
      return () => { child.kill(); return closed; };
    };
    const env = { builds: null, free: 12000, HOS_BUILD_SLOT_OWN_GAME: own };
    const first = start(env);
    const closeService = await play(1);
    assert.strictEqual(await first.done, 0, "the base service holds nothing up");
    const closeGame = await play(400);
    const next = beside(first);
    const off = beside(first, { HUMANITY_BUILD_SLOT: "off" });
    await Promise.all([next, off].map((w) => until("it waits for the player", () => /waiting: HumanityOS is open, and its player comes first/.test(w.out) || w.started().length > 1)));
    await pause(500);
    assert.strictEqual(first.started().length, 1, "no other began");
    assert.match(first.status(), /^held +HumanityOS is open/m);
    await closeGame();
    assert.deepStrictEqual(await Promise.all([next.done, off.done]), [0, 0], "each begins by itself once it is closed");
    await closeService();
    fs.rmSync(dir, { recursive: true, force: true, maxRetries: 5 });
  });
});
