#!/usr/bin/env node
// Archive the release build to <repo>/v{version}_HumanityOS.exe (v{version}_HumanityOS off
// Windows) and refresh the stable copy beside it, the one the operator launches.
// Keeps last 5 versioned exes, purges oldest when a 6th is created.
//
// On Windows the stable copy is in two parts, as a release's program is (2026-12-24, lib/two-parts.js;
// docs/design/updater.md): the small program that starts first, with the rest packed behind it. A build's
// archive stays the plain program: in two parts an older one, started by hand, would run the version that
// is already on this computer.
//
// Usage:
//   node archive-build.js             — archive only (kill running, copy exe)
//   node archive-build.js --launch    — archive then launch
//   node archive-build.js --launch-only — launch latest without archiving
//   node archive-build.js --from-release [vX.Y.Z]
//                                     — no compile: fast-forward this checkout, then archive the
//                                       release's own build for this platform (the newest release
//                                       when no tag is given), downloaded over plain HTTPS
//   node archive-build.js --from-release --when-idle
//                                     — the same, as the Windows PC's hourly task runs it: only when
//                                       the release is newer than the operator's copy and no game
//                                       runs from this folder; it never closes anything
//
// Off Windows too since 2026-12-09 (docs/ai/linux-dev-box.md): when development runs on the
// Linux laptop, `just deliver` there archives the laptop's own build the same way, and the
// Windows PC, which no longer compiles, takes each release's Windows exe with --from-release
// (`just deliver-release`), which the tag's Build Desktop workflow uploads. Since 2026-12-15 the
// PC's hourly task (`just install-release-pickup`) does that by itself, with --when-idle.

const fs = require("fs");
const path = require("path");
const { execSync, execFileSync, spawn, spawnSync } = require("child_process");
const PLAT = require("./lib/platform.js");
const PICKUP = require("./lib/release-pickup.js");
const TWO = require("./lib/two-parts.js");

const IS_WINDOWS = process.platform === "win32";
// Repo root — exe lives next to data/ so no duplication
const BINDIR = path.join(__dirname, "..");
// "HumanityOS.exe" on Windows, "HumanityOS" elsewhere: the name cargo gives the program.
const EXE = PLAT.EXE_NAME;
const EXE_PATTERN = IS_WINDOWS ? /^v(\d+)\.(\d+)\.(\d+)_HumanityOS\.exe$/ : /^v(\d+)\.(\d+)\.(\d+)_HumanityOS$/;
const MAX_VERSIONS = 5;
// Stable, unversioned copy in the repo root. The operator pins THIS to the
// Windows taskbar once; every build refreshes it in place so the shortcut
// always launches the latest build, and purgeOld never touches it (it does not
// match EXE_PATTERN). gitignored (/HumanityOS.exe, /HumanityOS). (v0.476)
const STABLE_EXE = path.join(BINDIR, EXE);

// Semver-aware comparison for filenames like "v0.105.1_HumanityOS.exe".
// Lexicographic sort is wrong for multi-digit components: "v0.105.1" < "v0.97.0"
// alphabetically because '1' < '9'. Compare numeric components instead.
function compareSemverDesc(a, b) {
  const ma = a.match(EXE_PATTERN);
  const mb = b.match(EXE_PATTERN);
  if (!ma || !mb) return a < b ? 1 : a > b ? -1 : 0;
  for (let i = 1; i <= 3; i++) {
    const da = parseInt(ma[i], 10);
    const db = parseInt(mb[i], 10);
    if (da !== db) return db - da; // newest first
  }
  return 0;
}

function getVersion() {
  const cargo = fs.readFileSync(path.join(BINDIR, "Cargo.toml"), "utf8");
  const match = cargo.match(/^version = "(.+)"/m);
  if (!match) throw new Error("Could not read version from Cargo.toml");
  return match[1];
}

function listExes() {
  return fs
    .readdirSync(BINDIR)
    .filter((f) => EXE_PATTERN.test(f))
    .sort(compareSemverDesc); // newest first by semver, not lexicographic
}

// What a launch starts: the operator's own copy, unless a newer archive stands beside it.
function getLatestExe() {
  const [newest] = listExes();
  const have = fs.existsSync(STABLE_EXE) ? stableVersion() : null;
  if (have && (!newest || compareSemverDesc(`v${have}_${EXE}`, newest) <= 0)) return STABLE_EXE;
  return newest ? path.join(BINDIR, newest) : null;
}

function killRunning() {
  // Off Windows nothing needs stopping: refreshStable renames the new file over the old one,
  // which a running program may keep using (it holds the old file open until it exits).
  if (!IS_WINDOWS) return;
  // Kill any running build whose exe we are about to overwrite: the versioned
  // archives (v*HumanityOS*) AND the stable taskbar copy (HumanityOS.exe in the
  // root). Without releasing the stable one, a build can't refresh it while the
  // operator has it open from the taskbar. target/release/HumanityOS.exe is NOT
  // matched (the build owns that; cargo handles its own lock).
  const stableForPs = STABLE_EXE.replace(/'/g, "''"); // PS single-quote escape
  try {
    execSync(
      `powershell -Command "Get-Process | Where-Object { $_.Path -like 'C:\\Humanity\\v*HumanityOS*' -or $_.Path -eq '${stableForPs}' } | Stop-Process -Force -ErrorAction SilentlyContinue"`,
      { stdio: "ignore" }
    );
  } catch (e) {
    // no process to kill
  }
  // Brief pause so Windows releases the file lock
  execSync("ping -n 2 127.0.0.1 > nul", { stdio: "ignore" });
}

// Record WHAT the taskbar exe actually is.
//
// The delivery failure this guards against is silent by construction: the repo,
// GitHub, the tag and `just brief` can all agree at v0.1331 while the
// HumanityOS.exe on the operator taskbar is still v0.1326, because nothing on
// the git side ever looks at the binary. Five releases shipped that way before
// the operator noticed he had been testing none of them.
//
// Written only from refreshStable, and only after the copy succeeded, so the
// stamp can never claim a delivery that did not happen.
function writeStamp(ver, head = null) {
  if (!head) {
    try {
      head = execSync("git rev-parse --short HEAD", { cwd: BINDIR, encoding: "utf8" }).trim();
    } catch (e) {
      /* not a checkout, or no git on PATH */
    }
  }
  const stamp = { version: ver, archived_at: new Date().toISOString(), git_head: head };
  try {
    fs.writeFileSync(STABLE_EXE + ".build.json", JSON.stringify(stamp, null, 2) + "\n");
  } catch (e) {
    console.warn(`  Could not write build stamp: ${e.message}`);
  }
}
// Refresh the stable, unversioned HumanityOS.exe (+ its signature sidecar) so
// the operator's pinned taskbar shortcut always points at the latest build.
// Best-effort: a lock (exe still running) is warned, not fatal. Whether it is refreshed.
function refreshStable(dest, ver, head = null) {
  if (!IS_WINDOWS) {
    // A new file beside it, renamed over it: atomic, and a running copy keeps its old file.
    try {
      const fresh = STABLE_EXE + ".new";
      fs.copyFileSync(dest, fresh);
      fs.chmodSync(fresh, 0o755);
      fs.renameSync(fresh, STABLE_EXE);
      writeStamp(ver, head);
      console.log(`  Stable: ${EXE} refreshed to v${ver}`);
      return true;
    } catch (e) {
      console.warn(`  Could not refresh ${EXE}: ${e.message}`);
      return false;
    }
  }
  try {
    // killRunning() above already stopped a running stable copy, so the fast
    // path normally works. Fallback for a still-locked target: a running exe on
    // Windows can be RENAMED even while locked, so move it aside to
    // HumanityOS.old.exe (gitignored: *.old.exe) and copy the new one in. The
    // old instance keeps running off the renamed file until the user closes it.
    if (fs.existsSync(STABLE_EXE) && TWO.inTwoParts(dest) && !TWO.inTwoParts(STABLE_EXE)) {
      // The first copy in two parts: the one it replaces stays, as the version to go back to.
      const before = stableVersion();
      TWO.changeOver(STABLE_EXE, dest, { version: ver, before });
      console.log(`  Kept: ${before ? "v" + before : "the copy before"} as ${EXE}.old, to go back to`);
    } else {
      try {
        fs.copyFileSync(dest, STABLE_EXE);
      } catch (lockErr) {
        const old = STABLE_EXE.replace(/\.exe$/, ".old.exe");
        try {
          fs.unlinkSync(old);
        } catch (e) {
          /* none */
        }
        fs.renameSync(STABLE_EXE, old);
        fs.copyFileSync(dest, STABLE_EXE);
      }
    }
    // Carry the signature sidecar so the stable copy is trusted by the updater
    // too (the sig is over file content, which the copy preserves byte-for-byte).
    const sidecar = dest + ".sig.json";
    if (fs.existsSync(sidecar)) {
      fs.copyFileSync(sidecar, STABLE_EXE + ".sig.json");
    } else {
      // No signature for this build - drop any stale sidecar so the stable copy
      // isn't paired with an old, now-invalid signature.
      try {
        fs.unlinkSync(STABLE_EXE + ".sig.json");
      } catch (e) {
        /* none */
      }
    }
    writeStamp(ver, head);
    console.log(`  Stable: HumanityOS.exe refreshed to v${ver} (pin this to your taskbar)`);
    return true;
  } catch (e) {
    console.warn(
      `  Could not refresh HumanityOS.exe (is it still running?): ${e.message}`
    );
    return false;
  }
}

function purgeOld() {
  const exes = listExes(); // newest first
  if (exes.length <= MAX_VERSIONS) return;
  const toDelete = exes.slice(MAX_VERSIONS);
  for (const name of toDelete) {
    const full = path.join(BINDIR, name);
    try {
      fs.unlinkSync(full);
      console.log(`  Purged: ${name}`);
    } catch (e) {
      console.warn(`  Could not purge ${name}: ${e.message}`);
    }
    // Remove the orphaned signature sidecar too, if present.
    try {
      fs.unlinkSync(full + ".sig.json");
    } catch (e) {
      /* no sidecar */
    }
  }
}

// Sign the archived build so the local launcher (find_newer_exe) will trust it
// (audit 2026-06-12). Opt-in + zero-friction: only signs when the operator's
// encrypted signing key is present AND HUMANITY_SIGNING_PASSPHRASE is set in
// the environment. Unsigned builds still launch directly via `just launch`;
// they just won't be auto-delegated-to from an older running build.
function signArchive(dest, program = dest) {
  const keyFile = path.join(BINDIR, "release-signing-key.enc");
  if (!fs.existsSync(keyFile)) return; // signing not provisioned; nothing to do
  if (!process.env.HUMANITY_SIGNING_PASSPHRASE) {
    console.log("  (unsigned — set HUMANITY_SIGNING_PASSPHRASE to sign this build)");
    return;
  }
  try {
    execSync(`"${program}" --sign-file "${dest}" "${keyFile}"`, { stdio: "ignore" });
    if (fs.existsSync(dest + ".sig.json")) {
      console.log(`  Signed: ${path.basename(dest)}.sig.json`);
    } else {
      console.warn("  Signing produced no sidecar (wrong passphrase?)");
    }
  } catch (e) {
    console.warn(`  Could not sign build: ${e.message}`);
  }
}

// keepRunning (the PC's hourly task, --when-idle): nothing is stopped. The versioned copy is a new
// file, and refreshStable renames a stable copy that is in use aside, so a base service running
// from it keeps going on the old file until it next starts. killRunning's Stop-Process -Force would
// end a running program without letting it save.
// Answers the program to launch: the stable copy, or the archive when that could not be refreshed.
function archive({ src = null, ver = getVersion(), head = null, keepRunning = false } = {}) {
  const dest = path.join(BINDIR, `v${ver}_${EXE}`);
  const built = !src;
  if (built) src = path.join(BINDIR, "target", "release", EXE);

  if (!fs.existsSync(src)) {
    console.error(
      `ERROR: ${src} not found. Run 'cargo build --features native --release' first.`
    );
    process.exit(1);
  }

  // Before anything is stopped or replaced: a build that fails leaves the operator's copy as it is.
  let joined = null;
  if (built && IS_WINDOWS) {
    try {
      joined = TWO.build(BINDIR, ver);
    } catch (e) {
      console.error(`ERROR: ${e.message}\n  Nothing was archived or delivered.`);
      process.exit(1);
    }
  }

  if (!keepRunning) killRunning();
  fs.copyFileSync(src, dest);
  if (!IS_WINDOWS) fs.chmodSync(dest, 0o755);

  // DXC shader compiler DLLs (v0.865): the exe prefers DXC when
  // dxcompiler.dll + dxil.dll sit beside it (boot drops from ~25 s to ~5 s;
  // FXC fallback otherwise). Keep the repo-root copies fresh so the taskbar
  // exe gets the fast path too. Sourced from target/release (put there from
  // the Windows SDK bin dir or a DirectXShaderCompiler release).
  for (const dll of ["dxcompiler.dll", "dxil.dll"]) {
    const dsrc = path.join(BINDIR, "target", "release", dll);
    if (fs.existsSync(dsrc)) {
      try {
        fs.copyFileSync(dsrc, path.join(BINDIR, dll));
      } catch (e) {
        console.warn(`(warn) could not refresh ${dll}: ${e.message}`);
      }
    }
  }

  const mb = (fs.statSync(dest).size / 1048576).toFixed(1);
  console.log(`Archived: ${dest} (${mb} MB)`);

  signArchive(dest);
  if (joined) signArchive(joined, dest);
  const refreshed = refreshStable(joined || dest, ver, head);
  purgeOld();
  return refreshed ? STABLE_EXE : dest;
}

// The release asset holding this platform's program, as .github/workflows/build-desktop.yml
// names it (HumanityOS-windows-x64.exe, HumanityOS-linux-x64, HumanityOS-macos-arm64, ...).
function releaseAsset() {
  const arch = process.arch === "arm64" ? "arm64" : "x64";
  if (IS_WINDOWS) return `HumanityOS-windows-${arch}.exe`;
  if (process.platform === "darwin") return `HumanityOS-macos-${arch}`;
  return `HumanityOS-linux-${arch}`;
}

// The version the stable copy was last refreshed to, from its stamp; null without one.
function stableVersion() {
  try {
    return JSON.parse(fs.readFileSync(STABLE_EXE + ".build.json", "utf8")).version || null;
  } catch (e) {
    return null;
  }
}

// --from-release: put a RELEASE's own build in the operator's hands, compiling nothing. For a
// machine that no longer builds (the Windows PC once development moved to the Linux laptop,
// docs/ai/linux-dev-box.md). The checkout is fast-forwarded first so data/ is at least the
// release's (the program reads the data/ beside it); a checkout that cannot fast-forward is
// left alone, never reset, and nothing is delivered.
//
// Plain public HTTPS since 2026-12-15, not gh (scripts/lib/release-pickup.js): no sign-in, so the
// PC's hidden hourly task can run it too. whenIdle is that task: it first asks whether the newest
// release is newer than the operator's copy and whether a game runs from this folder, and does
// nothing (one line in the log) unless the answer is "newer, and no game". It asks BEFORE it
// pulls, so an hour with nothing new never touches git, and a running game never has its data/
// changed under it (the app reloads data files while it runs). It never closes a program.
async function fromRelease(tagArg, whenIdle = false) {
  const say = (line) => {
    console.log(line);
    if (whenIdle) PICKUP.appendLog(line);
  };
  const fail = (line, code = 1) => {
    console.error(`archive-build: ${line}`);
    if (whenIdle) PICKUP.appendLog(`not delivered: ${line}`);
    process.exit(code);
  };
  if (tagArg && !/^v\d+\.\d+\.\d+$/.test(tagArg)) fail(`${JSON.stringify(tagArg)} is not a release tag like v0.1589.0`, 2);
  let origin = "";
  try {
    origin = execFileSync("git", ["config", "--get", "remote.origin.url"], { cwd: BINDIR, encoding: "utf8" }).trim();
  } catch (e) {
    /* no origin: said below */
  }
  const repo = PICKUP.githubRepo(origin);
  if (!repo) fail(`this checkout's origin (${origin || "none"}) is not a GitHub repository, so there is no release to take.`);
  let tag = tagArg;
  if (!tag) {
    try {
      tag = await PICKUP.newestReleaseTag(repo);
    } catch (e) {
      fail(`could not ask GitHub for the newest release: ${e.message}`);
    }
  }
  const ver = tag.slice(1);
  const have = stableVersion();
  if (whenIdle) {
    const list = PLAT.listProcesses();
    const games = PICKUP.runningGames(list, BINDIR);
    const decision = PICKUP.pickupDecision({ have, want: ver, games, listed: list.length > 0 });
    const waiting = {
      same: `Up to date: ${EXE} is already ${tag}.`,
      "newer-here": `Up to date: ${EXE} is v${have}, newer than the newest release ${tag}; left as it is.`,
      unknown: `${tag} is waiting: the list of running programs could not be read, so whether a game runs is unknown. The next run tries again.`,
      "game-running": `${tag} is waiting: a HumanityOS game is running from this folder (pid ${games.map((g) => g.pid).join(", ")}). Nothing was closed; the next run tries again.`,
    }[decision];
    if (waiting) {
      say(waiting);
      return null;
    }
  } else if (have === ver) {
    console.log(`Already delivered: ${EXE} is ${tag}.`);
    return STABLE_EXE;
  }
  // Ten minutes at most: a network that hangs must not hold the hourly task (or a person) forever.
  const pull = spawnSync("git", ["pull", "--ff-only"], { cwd: BINDIR, encoding: "utf8", timeout: 10 * 60 * 1000 });
  if (!whenIdle) process.stdout.write((pull.stdout || "") + (pull.stderr || ""));
  if (pull.status !== 0) {
    // git's own reason is its "fatal:" or "error:" line; the lines after it are advice.
    const lines = String(pull.stderr || pull.stdout || "").trim().split(/\r?\n/);
    const why = pull.error ? pull.error.message : (lines.find((l) => /^(fatal|error):/.test(l)) || lines.pop() || "no reason given").replace(/^(fatal|error):\s*/, "");
    fail(`this checkout could not fast-forward (git: ${why}). Nothing was delivered.`);
  }
  let head = null;
  try {
    head = execSync(`git rev-parse --short "${tag}^{commit}"`, { cwd: BINDIR, encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }).trim();
  } catch (e) {
    /* the tag is not fetched here; the stamp falls back to HEAD */
  }
  const asset = releaseAsset();
  const tmp = fs.mkdtempSync(path.join(require("./lib/scratch.js").dir(), "hos-release-"));
  const clean = () => fs.rmSync(tmp, { recursive: true, force: true });
  let got = false;
  try {
    got = await PICKUP.downloadAsset({ repo, tag, asset, file: path.join(tmp, asset) });
  } catch (e) {
    clean(); // process.exit skips any finally
    fail(`could not download ${asset} from ${tag}: ${e.message}`);
  }
  if (!got) {
    clean();
    const later = `${tag} has no ${asset} yet. The tag's Build Desktop run uploads it once it finishes (gh run list --workflow build-desktop.yml)`;
    if (whenIdle) {
      say(`${later}; the next run tries again.`);
      return null;
    }
    fail(`${later}; try again then.`);
  }
  try {
    say(`Downloaded ${asset} from ${tag}`);
    const dest = archive({ src: path.join(tmp, asset), ver, head, keepRunning: whenIdle });
    if (whenIdle) PICKUP.appendLog(`delivered ${tag} (the copy was ${have ? "v" + have : "of no known version"})`);
    return dest;
  } finally {
    clean();
  }
}

function launch(exePath) {
  if (!exePath) {
    exePath = getLatestExe();
  }
  if (!exePath || !fs.existsSync(exePath)) {
    console.error("No builds found. Run: just deliver");
    process.exit(1);
  }
  console.log(`Launching ${path.basename(exePath)}`);
  // It goes on when this is over, so its temp folder is the system's, not this run's.
  const env = require("./lib/scratch.js").without(process.env);
  if (IS_WINDOWS) {
    // No pipe of ours: the base service it starts would keep one open, and this would wait for its end.
    execSync(`start "" "${exePath}"`, { shell: true, stdio: "ignore", env });
  } else {
    spawn(exePath, [], { cwd: BINDIR, detached: true, stdio: "ignore", env }).unref();
  }
}

// CLI
//
// Unknown flags are REJECTED rather than ignored. The no-flag branch archives,
// and archiving kills any running HumanityOS so it can overwrite the exe, so a
// typo like `--help` used to shut the game down and silently re-archive.
const args = process.argv.slice(2);
const KNOWN = new Set(["--launch", "--launch-only", "--from-release", "--when-idle"]);
// --from-release may take one tag after it.
const fromAt = args.indexOf("--from-release");
const releaseTag = fromAt >= 0 && args[fromAt + 1] && !args[fromAt + 1].startsWith("--") ? args[fromAt + 1] : null;
const unknown = args.filter((a, i) => !KNOWN.has(a) && !(releaseTag && i === fromAt + 1));
if (unknown.length) {
  console.error(`archive-build: unknown argument(s): ${unknown.join(" ")}`);
  console.error("");
  console.error("usage: node scripts/archive-build.js [--launch | --launch-only | --from-release [vX.Y.Z] [--when-idle]]");
  console.error("  (no flag)      archive target/release -> v<version>_HumanityOS.exe, refresh HumanityOS.exe (on Windows both parts are linked first)");
  console.error("  --from-release fast-forward, then archive a release's own build (the newest without a tag); no compile");
  console.error("  --when-idle    with --from-release: only if newer than the operator's copy and no game runs; closes nothing");
  console.error("  --launch       archive, then launch the build just archived");
  console.error("  --launch-only  launch the newest delivered build, building and archiving nothing");
  process.exit(2);
}
if (args.includes("--when-idle") && fromAt < 0) {
  console.error("archive-build: --when-idle goes with --from-release (the PC's hourly task: --from-release --when-idle)");
  process.exit(2);
}
if (fromAt >= 0) {
  fromRelease(releaseTag, args.includes("--when-idle")).catch((e) => {
    console.error(`archive-build: ${e.message}`);
    process.exit(1);
  });
} else if (args.includes("--launch-only")) {
  launch();
} else if (args.includes("--launch")) {
  launch(archive());
} else {
  archive();
}
