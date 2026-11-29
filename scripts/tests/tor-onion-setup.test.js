// tor-onion-setup.sh KEEPS EVERY TORRC LINE IT DID NOT WRITE, AND REFUSES A PORT THE RELAY USES
// (2026-11-29, the review of the onion door; docs/admin/tor-onion-service.md).
//
// The first version of the script dropped every `HiddenService` line after its mark and appended a
// fresh block, so a torrc with the operator's own `HiddenServicePoWDefensesEnabled 1` and
// `HiddenServiceMaxStreams 50` for this service, and a second onion service after it, came out with
// only `SocksPort 0` left, and `tor --verify-config` passed, so nothing was put back. It also wrote
// ONION_PORT without looking at the relay's PORT and OWNER_PORT, and a clash keeps the relay down at
// its next start (src/relay/onion.rs `port_setting` refuses to start).
//
// Run: node --test scripts/tests/tor-onion-setup.test.js   (in `just rig-tests`)
//
// The whole script runs for real under bash (Git for Windows' bash on Windows), with stand-ins
// first on PATH for `id` (root), `tor` (installed; --verify-config passes) and `systemctl` (logs),
// and its two test seams pointing into a scratch folder: HOS_TORRC (the torrc) and HOS_TOR_HOSTNAME
// (the onion address Tor writes); HUMANITY_REPO names the folder holding the relay's .env.
// HOS_TOR_SETUP_SCRIPT runs the checks against another copy of the script: each was seen red on
// the first version (with only the two seams added), the failure written beside it.

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { spawnSync } = require("node:child_process");

const ROOT = path.resolve(__dirname, "..", "..");
const SCRIPT = process.env.HOS_TOR_SETUP_SCRIPT || path.join(ROOT, "scripts", "tor-onion-setup.sh");
const FIXTURE = path.join(__dirname, "fixtures", "tor-onion", "torrc-review");
const WINDOWS = process.platform === "win32";
const lf = (s) => s.replace(/\r\n/g, "\n");

function bashPath() {
  if (!WINDOWS) return "bash";
  for (const p of ["C:/Program Files/Git/bin/bash.exe", "C:/Program Files/Git/usr/bin/bash.exe"]) {
    if (fs.existsSync(p)) return p;
  }
  return "bash";
}
const px = (p) => (WINDOWS ? p.replace(/\\/g, "/").replace(/^([A-Za-z]):/, (_, d) => `/${d.toLowerCase()}`) : p);

const scratch = [];
test.after(() => {
  for (const d of scratch) fs.rmSync(d, { recursive: true, force: true });
});
function tmp(prefix) {
  const d = fs.mkdtempSync(path.join(os.tmpdir(), prefix));
  scratch.push(d);
  return d;
}

// The stand-ins: root, an installed tor whose check passes, a systemctl that only logs.
const stubDir = tmp("hos-tor-stubs-");
fs.writeFileSync(path.join(stubDir, "id"), '#!/bin/bash\nif [ "$1" = "-u" ]; then echo 0; exit 0; fi\nexit 1\n');
fs.writeFileSync(path.join(stubDir, "tor"), "#!/bin/bash\nexit 0\n");
fs.writeFileSync(path.join(stubDir, "systemctl"), '#!/bin/bash\necho "systemctl $*" >> "$STUB_LOG"\n');
for (const f of ["id", "tor", "systemctl"]) fs.chmodSync(path.join(stubDir, f), 0o755);
const script = path.join(stubDir, "tor-onion-setup.sh");
fs.writeFileSync(script, lf(fs.readFileSync(SCRIPT, "utf8")));

/// One run of the script as root, on a torrc holding `torrc` and a .env holding `env` (or none):
/// the exit code, what it said, the torrc and .env afterwards, and the scratch folder's file names.
function run({ torrc, env, args = [], dir = null }) {
  const d = dir || tmp("hos-tor-run-");
  const torrcPath = path.join(d, "torrc");
  if (!dir) {
    fs.writeFileSync(torrcPath, torrc);
    fs.writeFileSync(path.join(d, "hostname"), "abcdefghijklmnopqrstuvwxyz234567abcdefghijklmnopqrstuv.onion\n");
    if (env !== undefined) fs.writeFileSync(path.join(d, ".env"), env);
  }
  // The stand-ins go first on PATH inside bash (Git for Windows' bash turns a Windows PATH into its
  // own form as it starts, so it is added there, as provision-identity.test.js does).
  const r = spawnSync(bashPath(), ["-c", 'export PATH="$STUB_DIR:$PATH"; exec bash "$SETUP_SCRIPT" "$@"', "tor-onion-setup", ...args], {
    encoding: "utf8",
    env: {
      ...process.env,
      STUB_DIR: px(stubDir),
      SETUP_SCRIPT: px(script),
      HOS_TORRC: px(torrcPath),
      HOS_TOR_HOSTNAME: px(path.join(d, "hostname")),
      HUMANITY_REPO: px(d),
      STUB_LOG: px(path.join(d, "stub.log")),
    },
  });
  const envPath = path.join(d, ".env");
  return {
    code: r.status,
    said: (r.stdout || "") + (r.stderr || ""),
    torrc: lf(fs.readFileSync(torrcPath, "utf8")),
    env: fs.existsSync(envPath) ? lf(fs.readFileSync(envPath, "utf8")) : null,
    files: fs.readdirSync(d),
    dir: d,
  };
}

const lines = (text) => text.split("\n").filter((l) => l.trim() !== "");

// THE REVIEW'S TORRC KEEPS EVERY LINE THE SCRIPT DID NOT WRITE: the operator's own options for this
// service stay in its section, the second onion service is untouched, this service's port line now
// points at the new onion door, and a second run changes nothing.
// Seen red 2026-11-29 on the first version: "the operator's own lines are kept: HiddenServicePoWDefensesEnabled 1".
test("the review's torrc keeps every line the script did not write", () => {
  const first = run({ torrc: lf(fs.readFileSync(FIXTURE, "utf8")), env: "PORT=3210\n", args: ["3213"] });
  assert.strictEqual(first.code, 0, first.said);
  const got = lines(first.torrc);
  for (const kept of ["SocksPort 0", "HiddenServicePoWDefensesEnabled 1", "HiddenServiceMaxStreams 50", "HiddenServiceDir /var/lib/tor/other/", "HiddenServicePort 80 127.0.0.1:9000"]) {
    assert.ok(got.includes(kept), `the operator's own lines are kept: ${kept}\n${first.torrc}`);
  }
  // This service's section: its directory, then the script's three lines, then the operator's own.
  const at = got.indexOf("HiddenServiceDir /var/lib/tor/humanity/");
  assert.deepStrictEqual(got.slice(at, at + 6), [
    "HiddenServiceDir /var/lib/tor/humanity/",
    "HiddenServicePort 80 127.0.0.1:3213",
    "HiddenServiceVersion 3",
    "HiddenServiceExportCircuitID haproxy",
    "HiddenServicePoWDefensesEnabled 1",
    "HiddenServiceMaxStreams 50",
  ], first.torrc);
  assert.strictEqual(got.filter((l) => l.startsWith("HiddenServicePort 80 ")).length, 2, "one port-80 line per service, never two targets for one");
  assert.strictEqual(got.filter((l) => l.startsWith("HiddenServiceExportCircuitID")).length, 1, "the circuit line once, in this service only");
  // Running it again over its own result changes nothing.
  const again = run({ dir: first.dir, args: ["3213"] });
  assert.strictEqual(again.code, 0, again.said);
  assert.strictEqual(again.torrc, first.torrc, "a second run changes nothing");
});

// AN OLD BLOCK IS UPDATED IN PLACE, AND A TORRC WITHOUT THE SERVICE GETS ITS BLOCK AT THE END.
// Seen red 2026-11-29 on the first version: "an option after the old block stays in the service's
// section", the operator's HiddenServiceMaxStreams 20 deleted with the old block.
test("an old block is updated in place and a missing one is added", () => {
  const old = "SocksPort 0\n\n# HumanityOS relay onion service (scripts/tor-onion-setup.sh)\nHiddenServiceDir /var/lib/tor/humanity/\nHiddenServicePort 80 127.0.0.1:3210\nHiddenServiceVersion 3\nHiddenServiceMaxStreams 20\n\nLog notice file /var/log/tor/notices.log\n";
  const updated = run({ torrc: old, env: "PORT=3210\n" });
  assert.strictEqual(updated.code, 0, updated.said);
  const got = lines(updated.torrc);
  const at = got.indexOf("HiddenServiceDir /var/lib/tor/humanity/");
  assert.deepStrictEqual(got.slice(at + 1, at + 5), ["HiddenServicePort 80 127.0.0.1:3212", "HiddenServiceVersion 3", "HiddenServiceExportCircuitID haproxy", "HiddenServiceMaxStreams 20"], `an option after the old block stays in the service's section\n${updated.torrc}`);
  assert.ok(!updated.torrc.includes("127.0.0.1:3210"), "the old target (the relay's own port) is gone");
  assert.ok(got.includes("Log notice file /var/log/tor/notices.log"), "the lines after it are kept");

  const fresh = run({ torrc: "SocksPort 0\n", env: "PORT=3210\n" });
  assert.strictEqual(fresh.code, 0, fresh.said);
  assert.deepStrictEqual(lines(fresh.torrc), [
    "SocksPort 0",
    "# HumanityOS relay onion service (scripts/tor-onion-setup.sh)",
    "HiddenServiceDir /var/lib/tor/humanity/",
    "HiddenServicePort 80 127.0.0.1:3212",
    "HiddenServiceVersion 3",
    "HiddenServiceExportCircuitID haproxy",
  ]);
  assert.ok(fresh.env.includes("ONION_PORT=3212") && fresh.env.includes("PUBLIC_HOSTS="), `the .env gets the door and the name: ${fresh.env}`);
});

// A PORT THE RELAY ALREADY USES IS REFUSED BEFORE ANYTHING CHANGES: the relay's PORT (3210 when the
// .env does not set it, and read past a "# comment") and its OWNER_PORT. The torrc and the .env are
// byte for byte as they were, no backup was made, and tor was not restarted.
// Seen red 2026-11-29 on the first version: "PORT=3212 is refused: Onion-service block written to ...
// actual: 0, expected: 4" (it wrote the torrc and the .env, a backup beside them).
test("a port the relay already uses is refused before anything changes", () => {
  const torrc = "SocksPort 0\n";
  for (const [env, args, what] of [
    ["PORT=3212\n", [], "PORT=3212"],
    ["PORT=4000   # the relay's port\nOWNER_PORT=\"3212\"\n", [], "OWNER_PORT=3212"],
    ["OWNER_PORT=3211\n", ["3210"], "no PORT line, so 3210"],
  ]) {
    const r = run({ torrc, env, args });
    assert.strictEqual(r.code, 4, `${what} is refused: ${r.said}`);
    assert.match(r.said, /Nothing was changed/, what);
    assert.strictEqual(r.torrc, torrc, `${what}: the torrc is as it was`);
    assert.strictEqual(r.env, env, `${what}: the .env is as it was`);
    assert.ok(!r.files.some((f) => f.includes(".bak.")) && !r.files.includes("stub.log"), `${what}: no backup, no restart: ${r.files}`);
  }
  const ok = run({ torrc, env: "PORT=3210   # the relay's port\nOWNER_PORT=3211\n" });
  assert.strictEqual(ok.code, 0, `3212 beside 3210 and 3211 is fine: ${ok.said}`);
});
