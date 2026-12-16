// The Windows PC takes each new release by itself (2026-12-15): what one scheduled run decides,
// and the two plain HTTPS requests it makes.
//
// WHY: once development runs on the Linux laptop (docs/ai/linux-dev-box.md), the Windows PC no
// longer compiles, so the copy the operator launches changes only when a release is delivered
// there. A delivery that waits for someone to remember it is the gap that left him 174 files
// behind on 2026-12-12 (operator: "What can we do to prevent this desync from happening?"). So an
// hourly, hidden task on the PC (scripts/install-pc-release-pickup.ps1) runs
// `node scripts/archive-build.js --from-release --when-idle`, and this file decides what that run
// does. It never closes anything: a game running from the checkout means "the next run".
//
// Plain public HTTPS, no sign-in: the repo is public, and the hidden task (Task Scheduler's S4U
// logon, the only one that flashes no window) cannot read gh's stored GitHub sign-in. A run that
// finds nothing new makes one request, the newest release's tag (GitHub allows 60 unsigned API
// requests an hour from one address). The User-Agent names the tool, nothing about the person.
//
// Tests: scripts/tests/release-pickup.test.js.

"use strict";

const fs = require("fs");
const os = require("os");
const path = require("path");
const { Readable } = require("stream");
const { pipeline } = require("stream/promises");

const USER_AGENT = "HumanityOS-archive-build";
const TAG = /^v\d+\.\d+\.\d+$/;

/** "0.1589.10" (a leading v allowed) as three numbers, or null for anything else. PURE. */
function parseVersion(v) {
  const m = String(v == null ? "" : v).replace(/^v/, "").match(/^(\d+)\.(\d+)\.(\d+)$/);
  return m ? m.slice(1).map(Number) : null;
}

/** Negative when a is older than b, 0 when the same, positive when newer. Number by number, so
 *  0.1589.10 is newer than 0.1589.9. Throws on anything that is not a version. PURE. */
function compareVersions(a, b) {
  const x = parseVersion(a);
  const y = parseVersion(b);
  if (!x || !y) throw new Error(`not a version: ${JSON.stringify(x ? b : a)}`);
  for (let i = 0; i < 3; i++) if (x[i] !== y[i]) return x[i] - y[i];
  return 0;
}

/** The names a delivered HumanityOS has in the checkout: the stable copy and the archives. */
const OUR_NAME = /^(v\d+\.\d+\.\d+_)?humanityos(\.exe)?$/i;

/** The HumanityOS GAMES running from the checkout at `bindir`: the stable copy or an archived
 *  v<version> copy. The base service (`--background`: no world, no GPU) is no game and is left out.
 *  A copy of ours whose path could not be read counts as running from here: when unsure, wait.
 *  PURE (the caller passes PLAT.listProcesses()). */
function runningGames(list, bindir) {
  const slash = (p) => String(p).replace(/\\/g, "/");
  const norm = (p) => slash(p).replace(/\/+$/, "").toLowerCase();
  const root = norm(bindir);
  return (list || []).filter((p) => {
    const exe = slash(p.exe || "");
    const name = exe ? exe.split("/").pop() : String(p.name || "");
    if (!OUR_NAME.test(name)) return false;
    if (exe && norm(path.posix.dirname(exe)) !== root) return false;
    return !/(^|\s)--background(\s|$)/.test(String(p.cmd || ""));
  });
}

/** What one scheduled run does. PURE.
 *   same          the operator's copy already is this release
 *   newer-here    his copy is newer (a build delivered since the release): left as it is
 *   unknown       the list of running programs could not be read: the next run tries again
 *   game-running  a game runs from the checkout: nothing is closed, the next run tries again
 *   deliver       pull, download and archive the release
 *  A copy with no readable version (no stamp) is treated as older. */
function pickupDecision({ have, want, games = [], listed = true }) {
  if (parseVersion(have)) {
    const c = compareVersions(have, want);
    if (c === 0) return "same";
    if (c > 0) return "newer-here";
  }
  if (!listed) return "unknown";
  if (games.length) return "game-running";
  return "deliver";
}

/** owner/name from a GitHub remote URL (the https or the ssh form); null for any other host. PURE. */
function githubRepo(url) {
  const m = String(url || "").trim().match(/github\.com[/:]([\w.-]+)\/([\w.-]+?)(?:\.git)?\/?$/i);
  return m ? `${m[1]}/${m[2]}` : null;
}

/** The newest release's tag (GitHub's "latest release"), from its public API. */
async function newestReleaseTag(repo, fetchImpl = globalThis.fetch) {
  const res = await fetchImpl(`https://api.github.com/repos/${repo}/releases/latest`, {
    headers: { "User-Agent": USER_AGENT, Accept: "application/vnd.github+json" },
  });
  if (!res.ok) throw new Error(`GitHub answered ${res.status} when asked for the newest release of ${repo}`);
  const body = await res.json();
  const tag = body && body.tag_name;
  if (!TAG.test(String(tag))) throw new Error(`the newest release of ${repo} has no tag like v0.1589.0 (${JSON.stringify(tag)})`);
  return tag;
}

/** Download one release asset to `file`, streamed through `file`.part and renamed only when whole
 *  (a broken download never looks like a finished one). false when the release has no such asset
 *  yet (404: the tag's Build Desktop run has not uploaded it). */
async function downloadAsset({ repo, tag, asset, file, fetchImpl = globalThis.fetch }) {
  const res = await fetchImpl(`https://github.com/${repo}/releases/download/${tag}/${asset}`, {
    headers: { "User-Agent": USER_AGENT },
    redirect: "follow",
  });
  if (res.status === 404) return false;
  if (!res.ok || !res.body) throw new Error(`GitHub answered ${res.status} for ${asset} of ${tag}`);
  const part = file + ".part";
  try {
    await pipeline(Readable.fromWeb(res.body), fs.createWriteStream(part));
    const want = Number(res.headers && res.headers.get && res.headers.get("content-length"));
    const got = fs.statSync(part).size;
    if (want > 0 && got !== want) throw new Error(`${asset} arrived with ${got} of its ${want} bytes`);
    fs.renameSync(part, file);
  } finally {
    fs.rmSync(part, { force: true });
  }
  return true;
}

/** The scheduled run's log: one line a run, in the folder the disk guard and the boot ledger use
 *  (%LOCALAPPDATA%\HumanityOS, ~/AppData/Local/HumanityOS where there is none). */
function logFile(env = process.env, home = os.homedir()) {
  return path.join(env.LOCALAPPDATA || path.join(home, "AppData", "Local"), "HumanityOS", "release-pickup.log");
}

/** Append one dated line. Past 256 KB the oldest half goes, so an hourly task never grows it
 *  without end. A log that cannot be written never stops a delivery. */
function appendLog(line, file = logFile()) {
  try {
    fs.mkdirSync(path.dirname(file), { recursive: true });
    if (fs.existsSync(file) && fs.statSync(file).size > 256 * 1024) {
      const lines = fs.readFileSync(file, "utf8").split("\n");
      fs.writeFileSync(file, lines.slice(Math.floor(lines.length / 2)).join("\n"));
    }
    fs.appendFileSync(file, `${new Date().toISOString()} ${line}\n`);
  } catch {
    /* a log is never worth a failed run */
  }
}

module.exports = {
  USER_AGENT,
  parseVersion,
  compareVersions,
  runningGames,
  pickupDecision,
  githubRepo,
  newestReleaseTag,
  downloadAsset,
  logFile,
  appendLog,
};
