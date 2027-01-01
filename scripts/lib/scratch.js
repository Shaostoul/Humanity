'use strict';
/**
 * WHERE A RUN MAY WRITE WHAT IT NEEDS ONLY WHILE IT RUNS: one folder of its own, outside the system's temp folder, deleted when it ends,
 * however it ends (docs/ai/builds.md, "Nothing stays in Temp").
 *
 * WHY: on 2026-12-31 the operator's temp folder held 1.25 million files of ours. Windows reads that folder when it loads a profile, and
 * theirs took 274 seconds; with most of them gone it took 53. Every test and rig deleted its own files, except the one that failed, was
 * killed, or started a browser or a game that left some.
 *
 * So nobody uses `os.tmpdir()` here (scripts/tests/scratch.test.js). `dir()` gives the run's folder, and makes it the temp folder of
 * everything the run starts: node's own, Rust's `std::env::temp_dir`, cargo, a browser, the game. A run started by another shares its folder.
 * A folder whose run was killed is deleted by the next one.
 *
 * THE PLACE is `C:\HumanityScratch` (on the drive the checkout is on), `~/.cache/humanity-scratch` off Windows, or HUMANITY_SCRATCH.
 *
 * `node scripts/lib/scratch.js <program> [arguments]` runs a program so, and fails where it left something in the temp folder.
 */
const fs = require('fs');
const os = require('os');
const path = require('path');

const ON = 'HUMANITY_SCRATCH_RUN';
const TEMP = ['TMP', 'TEMP', 'TMPDIR'];
const NAME = /^run-(\d+)-[0-9a-z]+$/;
/** The system's own temp folder, whatever it is set to later. */
const SYSTEM = path.resolve(os.tmpdir());
const WAS = Object.fromEntries(TEMP.map((name) => [name, process.env[name]]));
/** What of ours may turn up in it on a person's computer, where other programs write there too. */
const OURS = /^(hum|hos|HeadlessEdge|headless|obj2gltf|scoped_dir|playwright|cargo|rustc)/i;

/** The folder all runs have theirs in. What is kept between runs (a cache) goes beside them, under a name of its own. */
function root() {
  const given = process.env.HUMANITY_SCRATCH;
  if (given) return path.resolve(given);
  return process.platform === 'win32' ? path.join(path.parse(__dirname).root, 'HumanityScratch') : path.join(os.homedir(), '.cache', 'humanity-scratch');
}

function alive(pid) {
  try {
    process.kill(pid, 0);
    return true;
  } catch (e) {
    return e.code === 'EPERM';
  }
}

/** Delete the folders of runs that were killed. */
function sweep() {
  for (const name of fs.readdirSync(root())) {
    const m = NAME.exec(name);
    if (m && !alive(Number(m[1]))) remove(path.join(root(), name));
  }
}

/** Delete `folder`; what could not be deleted, as paths in it. */
function remove(folder) {
  try {
    // A database or a browser may need a moment to let go of its files.
    fs.rmSync(folder, { recursive: true, force: true, maxRetries: 8, retryDelay: 150 });
    return [];
  } catch {
    return fs.existsSync(folder) ? fs.readdirSync(folder, { recursive: true }).slice(0, 20).map(String) : [];
  }
}

/** This run's folder. */
function dir() {
  if (process.env[ON] && fs.existsSync(process.env[ON])) return process.env[ON];
  fs.mkdirSync(root(), { recursive: true });
  sweep();
  const folder = path.join(root(), `run-${process.pid}-${Date.now().toString(36)}`);
  fs.mkdirSync(folder);
  for (const name of [ON, ...TEMP]) process.env[name] = folder;
  process.on('exit', () => {
    const left = remove(folder);
    if (left.length) fail(`scratch: still open at the end, for the next run to delete: ${folder}: ${left.join(', ')}`);
  });
  for (const [signal, code] of [['SIGINT', 130], ['SIGTERM', 143], ['SIGHUP', 129]]) {
    // A script with an ending of its own for this signal ends by itself.
    process.on(signal, () => process.listenerCount(signal) > 1 || process.exit(code));
  }
  return folder;
}

/** Say what a run left. On GitHub, where nobody else works, that fails it; on a person's computer older checkouts write there too. */
function fail(what) {
  console.error(what);
  if (process.env.CI) process.exitCode = process.exitCode || 1;
}

/** `env` with the run's folder as its temp folder, for a program started with an environment made earlier. */
function env(given) {
  const folder = dir();
  return { ...given, [ON]: folder, ...Object.fromEntries(TEMP.map((name) => [name, folder])) };
}

/** The environment as it was before, for a program that goes on when this run is over. */
function without(given) {
  const before = { ...given };
  delete before[ON];
  for (const name of TEMP) {
    if (WAS[name] === undefined) delete before[name];
    else before[name] = WAS[name];
  }
  return before;
}

/** What is in the system's temp folder now, for `leftIn`. */
function look() {
  try {
    return new Set(fs.readdirSync(SYSTEM));
  } catch {
    return new Set();
  }
}

/** The system's own there, on GitHub's computers too: a service that starts while the tests run gets a folder (2027-01-01: one turned a
 *  landing's check red). */
const THE_SYSTEMS = /^systemd-private-/;

/** What came into the system's temp folder since `before`: everything where nobody else works (CI), else what has a name of ours. */
function leftIn(before) {
  return [...look()].filter((name) => !before.has(name) && !THE_SYSTEMS.test(name) && (process.env.CI || OURS.test(name)));
}

/** For what runs tests: `dir()`, and when this process ends, what the run left in the system's temp folder all the same. */
function strict(who) {
  if (process.env[ON]) return dir(); // a run within a run: the outer one looks
  const before = look();
  process.on('exit', () => {
    const left = leftIn(before);
    if (left.length) fail(`${who}: ${left.length} left in ${SYSTEM}, which nothing of ours may write to (scripts/lib/scratch.js): ${left.slice(0, 20).join(', ')}`);
  });
  return dir();
}

module.exports = { root, dir, env, without, strict, ON, TEMP };

if (require.main === module) {
  const [program, ...args] = process.argv.slice(2);
  strict(path.basename(program));
  const r = require('child_process').spawnSync(program, args, { stdio: 'inherit' });
  if (r.error) console.error(`scratch: could not start ${program}: ${r.error.message}`);
  process.exit(r.status === null ? 1 : r.status);
}
