// A test's game makes way for the operator's (2027-01-01: a two-player check ran beside the operator's own game for three minutes and
// held it at 3 to 6 frames a second, where it ran at 23 to 28 once the check had ended).
//
// Every rig asked whether one of their games was open BEFORE it started its own, and nothing looked again. Now, while a rig's game runs,
// a small program beside it (`watch`, started by spawnGame for every rig's game and by `just launch-bg`) looks every few seconds. The
// moment one of the operator's games opens it writes `gave_way.json` in the rig's debug folder and closes the rig's game; the rig then
// says "gave way to the operator's game" and ends with GAVE_WAY_EXIT: nothing was judged, which is neither a pass nor a failure.
//
// It is a program of its own, not a timer in the rig, because a game can outlive its rig (`--keep-open`, the MCP's game_boot).
//
// WHAT IS ONE OF THEIR GAMES: a program of scripts/lib/operator-apps.json, or their own HumanityOS in the world (`--play`) from anywhere
// that is no development folder (machine-guard.js isOperatorGame). The base service (`--background`), a server (`--headless`) and the
// short programs are none. A game that was already open when a rig went beside it on purpose, in low impact, is `known` and does not
// close it; any other does, whatever the rig's graphics.

const fs = require("node:fs");
const path = require("node:path");
const { spawn } = require("node:child_process");
const MG = require("./machine-guard.js");
const P = require("./platform.js");

/** How a rig that gave way ends: not 0 (passed), 1 (refused), 2 (failed) or 3 (could not be judged). "Try again later" (EX_TEMPFAIL). */
const GAVE_WAY_EXIT = 75;
/** How often it looks, milliseconds. */
const LOOK_EVERY_MS = 3000;

/** Whether this process is a game the operator plays. A HumanityOS whose command line we may not read counts as one. */
const isTheirGame = (p) => MG.isOperatorApp(p.name) || (MG.isOperatorGame(p) && (!p.cmd || /(^|\s)--play(\s|$)/.test(p.cmd)));

/** The first of the operator's games among `procs` that was not open when the rig went beside it. Pure. */
const newcomer = (procs, known = []) => procs.find((p) => isTheirGame(p) && !known.includes(p.pid)) || null;

/** The operator's games that are open now: what a rig that runs light beside them knows of. */
const open = () => MG.listProcs().filter(isTheirGame);

/** Where the word is left that the game of the rig in `dir` gave way. */
const markerPath = (dir) => path.join(dir, "debug", "gave_way.json");

/** What was written there for the game `pid` (any game without one), or null. */
function gaveWay(dir, pid = null) {
  try {
    const m = JSON.parse(fs.readFileSync(markerPath(dir), "utf8"));
    return pid === null || m.game === pid ? m : null;
  } catch {
    return null;
  }
}

/** The rig's last words. */
const words = (m, rig) =>
  `gave way to the operator's game (${m.to}, seen at ${new Date(m.at).toLocaleTimeString("en-GB")}): ${rig} closed its own and judged nothing. ` +
  "This is no pass and no failure: run it again when their game has been closed for a few minutes.";

/**
 * Start looking for the rig's game `pid`, which runs from `exe` in the folder `dir`. `known`: the process ids of the operator's games the
 * rig knowingly runs beside. `owner`: for a launch whose own process ends at once (the game is another's child), the rig's process id:
 * look for as long as that one runs.
 */
function start({ pid, exe, dir, known = [], owner = 0, env = process.env }) {
  fs.rmSync(markerPath(dir), { force: true });
  const args = [__filename, "--watch", String(pid), "--exe", path.resolve(exe), "--dir", path.resolve(dir), "--known", known.join(","), "--owner", String(owner)];
  const w = spawn(process.execPath, args, { detached: true, stdio: "ignore", windowsHide: true, env });
  w.on("error", () => {});
  w.unref();
  return w.pid;
}

/** Call `found(procs)` with the programs that could be a game, again and again: from the computer's process list, or from the one a test
 *  hands in (HUMANITY_MACHINE_GUARD_FAKE). */
function look(found, everyMs = LOOK_EVERY_MS) {
  if (process.env.HUMANITY_MACHINE_GUARD_FAKE) {
    setInterval(() => found(MG.listProcs()), everyMs);
    return found(MG.listProcs());
  }
  P.watchProcesses(["*HumanityOS", ...MG.OPERATOR_APPS], found, everyMs);
}

/** Close the rig's game as the rigs close it themselves, and what else runs from the rig's own copy: one a launcher handed it to, and
 *  its base service. A sandbox has nothing to save. */
function closeGame(pid, exe) {
  P.killTree(pid, { force: true });
  if (MG.isGameName(path.basename(exe))) P.killByExe(exe);
}

function watch(pid, { exe, dir, known, owner }) {
  const alive = () => P.isAlive(pid) || (owner > 0 && P.isAlive(owner));
  setInterval(() => alive() || process.exit(0), 1000);
  look((procs) => {
    const their = newcomer(procs, known);
    if (!their || !alive()) return;
    // The word first, so that the rig, which sees its game end, finds it there.
    fs.mkdirSync(path.dirname(markerPath(dir)), { recursive: true });
    fs.writeFileSync(markerPath(dir), JSON.stringify({ game: pid, to: their.name, pid: their.pid, at: Date.now() }));
    closeGame(pid, exe);
    process.exit(0);
  });
}

/** `--run <exe> [args]`: a game started by hand for a look (`just launch-bg`), which makes way too. */
function run(exe, args) {
  const dir = process.env.HUMANITY_DATA_DIR || path.dirname(path.resolve(exe));
  const game = spawn(exe, args, { stdio: "inherit" });
  game.on("error", (e) => {
    console.error(`could not start ${exe}: ${e.message}`);
    process.exit(1);
  });
  if (game.pid) start({ pid: game.pid, exe, dir });
  game.on("exit", (code) => {
    const m = gaveWay(dir, game.pid);
    if (m) console.log(words(m, "this launch"));
    process.exit(m ? GAVE_WAY_EXIT : code === null ? 1 : code);
  });
}

if (require.main === module) {
  const argv = process.argv.slice(2);
  const opt = (name) => argv[argv.indexOf(name) + 1] || "";
  if (argv[0] === "--watch") watch(Number(argv[1]), { exe: opt("--exe"), dir: opt("--dir"), known: opt("--known").split(",").filter(Boolean).map(Number), owner: Number(opt("--owner")) });
  else if (argv[0] === "--run" && argv[1]) run(argv[1], argv.slice(2));
  else {
    console.error("usage: node scripts/lib/give-way.js --run <exe> [its arguments]");
    process.exit(2);
  }
}

module.exports = { GAVE_WAY_EXIT, LOOK_EVERY_MS, isTheirGame, newcomer, open, markerPath, gaveWay, words, start };
