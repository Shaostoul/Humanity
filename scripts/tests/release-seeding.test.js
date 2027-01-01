// RELEASE SEEDING, rung 1 (2026-12-19, GitHub issue 6; docs/admin/torrent-infrastructure.md):
// scripts/vps/regen-releases-manifest seeds a server's release files over BitTorrent only while the
// server's own switch is on (Server settings, Services; the relay's /api/server-info says
// `release_seeding`), seeds them in place with a WebSeed, hands transmission its password through
// the environment and never on a command line, follows the rules in scripts/vps/release-seeding.json,
// and lets a release the disk guard deleted leave the daemon. Off, or with the relay silent, nothing
// is seeded and the manifest offers no torrent.
//
// The real script runs on a scratch release folder (HUMANITY_RELEASES_DIR). transmission's three
// commands are a stand-in (HUMANITY_TRANSMISSION_STUB): a small Python script, written below, that
// keeps the daemon's torrents in a JSON file and logs every call with the TR_AUTH it was given. The
// relay is a stand-in HTTP server on 127.0.0.1. Needs Python 3.9 or newer (python3 or python; HOS_PYTHON
// names another). About 5 s.
//
// Each test was seen red once on purpose; its comment says which break and what the red run showed.

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const http = require("node:http");
const os = require("node:os");
const path = require("node:path");
const { spawn, spawnSync } = require("node:child_process");

const ROOT = path.join(__dirname, "..", "..");
const REGEN = process.env.HOS_REGEN_SCRIPT || path.join(ROOT, "scripts", "vps", "regen-releases-manifest");
const RULES = process.env.HOS_SEEDING_RULES || path.join(ROOT, "scripts", "vps", "release-seeding.json");
const WINDOWS = process.platform === "win32";
const BASE = "https://united-humanity.us/releases";
const PASSWORD = "pw-made-on-the-server";

function findPython() {
  const names = process.env.HOS_PYTHON ? [process.env.HOS_PYTHON] : WINDOWS ? ["python", "python3"] : ["python3", "python"];
  for (const name of names) {
    const r = spawnSync(name, ["-c", "import sys; print(sys.executable); print(sys.version_info >= (3, 9))"], { encoding: "utf8" });
    if (r.status === 0) {
      const [exe, ok] = r.stdout.trim().split(/\r?\n/);
      if (ok === "True") return exe;
    }
  }
  throw new Error("these tests need Python 3.9 or newer (python3 or python on PATH, or HOS_PYTHON)");
}
const PYTHON = findPython();

// The stand-in for transmission-create, transmission-remote and transmission-show. argv[1] is the
// command's name; the daemon's torrents live in STATE, every call is appended to LOG.
const STUB = String.raw`
import hashlib, json, os, sys
state_path, log_path = os.environ["STUB_STATE"], os.environ["STUB_LOG"]
cmd, args = sys.argv[1], sys.argv[2:]
with open(log_path, "a") as f:
    f.write(json.dumps({"cmd": cmd, "args": args, "tr_auth": os.environ.get("TR_AUTH")}) + "\n")
def load():
    try:
        return json.load(open(state_path))
    except FileNotFoundError:
        return []
def save(t):
    json.dump(t, open(state_path, "w"))
if cmd == "transmission-create":
    out, web, trackers, comment = None, None, [], None
    i = 0
    while i < len(args) - 1:
        a = args[i]
        if a == "-o": out = args[i + 1]; i += 2
        elif a == "-w": web = args[i + 1]; i += 2
        elif a == "-t": trackers.append(args[i + 1]); i += 2
        elif a == "-c": comment = args[i + 1]; i += 2
        else: sys.exit("unexpected " + a)
    name = os.path.basename(args[-1])
    json.dump({"name": name, "webseed": web, "trackers": trackers, "comment": comment}, open(out, "w"))
elif cmd == "transmission-remote":
    # The password comes through TR_AUTH with -ne; -n user:password, the other form
    # transmission-remote takes, is accepted too, so a script that uses it is caught by the
    # test's check of the command lines rather than by an unknown option.
    assert args[0] == "127.0.0.1:9091", args
    rest = args[2:] if args[1] == "-ne" else args[3:] if args[1] == "-n" else sys.exit("no auth: " + " ".join(args))
    torrents = load()
    if rest == ["-t", "all", "-i"]:
        for n, t in enumerate(torrents, 1):
            print("NAME\n  Id: %d\n  Name: %s\n  Hash: %s\n\nTRANSFER\n  State: Seeding\n  Location: %s\n" % (n, t["name"], t["hash"], t["location"]))
    elif rest[0] == "--add":
        meta = json.load(open(rest[1]))
        loc = rest[rest.index("--download-dir") + 1]
        h = hashlib.sha1((loc + "/" + meta["name"]).encode()).hexdigest()
        if not any(t["hash"] == h for t in torrents):
            torrents.append({"hash": h, "name": meta["name"], "location": loc})
        save(torrents)
        print('127.0.0.1:9091/transmission/rpc/ responded: "success"')
    elif rest[0] == "-t" and rest[2] in ("--remove", "--remove-and-delete"):
        save([t for t in torrents if t["hash"] != rest[1]])
    else:
        sys.exit("unexpected " + " ".join(rest))
elif cmd == "transmission-show":
    meta = json.load(open(args[1]))
    print("magnet:?xt=urn:btih:" + hashlib.sha1(meta["name"].encode()).hexdigest() + "&dn=" + meta["name"])
`;

// A scratch world: a release folder, the stand-in's state and log, the password file, the rules.
// Each is removed when the run ends.
const scratch = [];
test.after(() => { for (const d of scratch) fs.rmSync(d, { recursive: true, force: true }); });
function world(rules) {
  const dir = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hos-seed-"));
  scratch.push(dir);
  const w = {
    dir,
    releases: path.join(dir, "releases"),
    state: path.join(dir, "daemon.json"),
    log: path.join(dir, "calls.jsonl"),
    pass: path.join(dir, "rpc-password"),
    rules: path.join(dir, "release-seeding.json"),
    stub: path.join(dir, "transmission-stub.py"),
  };
  fs.mkdirSync(w.releases);
  fs.writeFileSync(w.stub, STUB);
  fs.writeFileSync(w.pass, PASSWORD + "\n");
  fs.writeFileSync(w.rules, rules ? JSON.stringify(rules) : fs.readFileSync(RULES));
  return w;
}

function release(w, tag, names) {
  const d = path.join(w.releases, tag);
  fs.mkdirSync(d, { recursive: true });
  for (const n of names) fs.writeFileSync(path.join(d, n), `${tag}/${n}`);
  return d;
}

// The stand-in relay: answers /api/server-info with the switch, or is absent (port 1).
async function relay(seeding) {
  const server = http.createServer((req, res) => {
    res.setHeader("content-type", "application/json");
    res.end(JSON.stringify(req.url === "/api/server-info" ? { name: "test", release_seeding: seeding } : {}));
  });
  await new Promise((r) => server.listen(0, "127.0.0.1", r));
  return { url: `http://127.0.0.1:${server.address().port}`, close: () => new Promise((r) => server.close(r)) };
}

// Run the real script. `relayUrl` null means nothing answers; `transmission` false leaves the
// stand-in out, so the real (absent) commands are looked for.
function regen(w, relayUrl, transmission = true) {
  const env = {
    ...process.env,
    HUMANITY_RELEASES_DIR: w.releases,
    HUMANITY_SEEDING_CONF: w.rules,
    HUMANITY_RELAY_URL: relayUrl || "http://127.0.0.1:1",
    HUMANITY_TRANSMISSION_PASS_FILE: w.pass,
    STUB_STATE: w.state,
    STUB_LOG: w.log,
  };
  if (transmission) env.HUMANITY_TRANSMISSION_STUB = `'${PYTHON}' '${w.stub}'`;
  else delete env.HUMANITY_TRANSMISSION_STUB;
  return new Promise((resolve) => {
    const p = spawn(PYTHON, [REGEN], { env });
    let out = "";
    p.stdout.on("data", (d) => (out += d));
    p.stderr.on("data", (d) => (out += d));
    p.on("close", (code) => resolve({ code, out }));
  });
}

// Every call to the stand-in; a transmission-remote call also carries `rest`, its words after the
// address and the password option (-ne, or -n user:password).
const calls = (w) =>
  (fs.existsSync(w.log) ? fs.readFileSync(w.log, "utf8").trim().split("\n").filter(Boolean).map((l) => JSON.parse(l)) : []).map((c) =>
    c.cmd === "transmission-remote" ? { ...c, rest: c.args.slice(c.args[1] === "-n" ? 3 : 2) } : c,
  );
const daemon = (w) => (fs.existsSync(w.state) ? JSON.parse(fs.readFileSync(w.state, "utf8")) : []);
const manifest = (w) => JSON.parse(fs.readFileSync(path.join(w.releases, "manifest.json"), "utf8"));
const assets = (w) => manifest(w).releases.flatMap((r) => r.assets.map((a) => ({ tag: r.tag, ...a })));
const made = (w) => calls(w).filter((c) => c.cmd === "transmission-create");
const added = (w) => calls(w).filter((c) => c.cmd === "transmission-remote" && c.rest[0] === "--add");
const removals = (w) => calls(w).filter((c) => c.cmd === "transmission-remote" && c.rest[0] === "-t" && c.rest[1] !== "all");

/// SWITCHED ON, EACH ARCHIVE IS SEEDED IN PLACE WITH ITS WEBSEED, THE PASSWORD NEVER ON A COMMAND
/// LINE: the rules' archives get a .torrent beside them (made whole, then named), announced to the
/// rules' trackers, with the file's own HTTPS address as its WebSeed; the daemon gets each with its
/// release folder as the download folder; a half-fetched folder is left alone; the manifest lists
/// the torrents and a magnet per archive; a second run makes and adds nothing.
/// Seen red 2026-12-19 with the password passed on the command line (`-n humanity:<password>`)
/// instead of through TR_AUTH: "transmission-remote has the password through TR_AUTH".
test("switched on, each archive is seeded in place with its WebSeed, the password never on a command line", async () => {
  const w = world();
  const v9 = release(w, "v0.9.0", ["HumanityOS-linux-x64.tar.gz", "HumanityOS-linux-x64.zip", "HumanityOS-windows-x64.exe"]);
  const v10 = release(w, "v0.10.0", ["HumanityOS-linux-x64.tar.gz", "HumanityOS-data-v0.10.0.tar.gz"]);
  release(w, ".v0.11.0.partial", ["HumanityOS-linux-x64.tar.gz"]);
  const r = await relay(true);
  try {
    const run = await regen(w, r.url);
    assert.strictEqual(run.code, 0, run.out);
    const trackers = JSON.parse(fs.readFileSync(RULES, "utf8")).trackers;
    const want = [
      [v9, "v0.9.0", "HumanityOS-linux-x64.tar.gz"],
      [v10, "v0.10.0", "HumanityOS-data-v0.10.0.tar.gz"],
      [v10, "v0.10.0", "HumanityOS-linux-x64.tar.gz"],
    ];
    assert.strictEqual(made(w).length, want.length, `one torrent per archive, none for the .zip, the .exe or the half-fetched folder: ${run.out}`);
    for (const [dir, tag, name] of want) {
      const t = JSON.parse(fs.readFileSync(path.join(dir, name + ".torrent"), "utf8"));
      assert.strictEqual(t.webseed, `${BASE}/${tag}/${name}`, `${tag}/${name}'s WebSeed is its own HTTPS address`);
      assert.deepStrictEqual(t.trackers, trackers, "announced to the rules' trackers");
      assert.ok(!fs.existsSync(path.join(dir, name + ".torrent.part")), "no half-made torrent is left");
      assert.ok(added(w).some((c) => c.rest[1] === path.join(dir, name + ".torrent") && c.rest[3] === dir), `${tag}/${name} is seeded in place, from its release folder`);
    }
    assert.ok(!trackers.some((t) => t.includes("openbittorrent")), "the tracker offline for years is not announced");
    for (const c of calls(w)) {
      if (c.cmd !== "transmission-remote") continue;
      assert.strictEqual(c.tr_auth, `humanity:${PASSWORD}`, "transmission-remote has the password through TR_AUTH");
    }
    assert.ok(!calls(w).some((c) => c.args.join(" ").includes(PASSWORD)), "the password is on no command line");
    const listed = assets(w);
    for (const [, tag, name] of want) {
      const a = listed.find((x) => x.tag === tag && x.name === name);
      assert.match(a.magnet || "", /^magnet:\?xt=urn:btih:/, `${tag}/${name} has its magnet link`);
      assert.ok(listed.some((x) => x.tag === tag && x.name === name + ".torrent"), `${tag}/${name}.torrent is listed`);
    }
    assert.ok(!listed.find((x) => x.name === "HumanityOS-linux-x64.zip").magnet, "a file the rules do not name has no magnet");
    assert.ok(!manifest(w).releases.some((x) => x.tag.includes("partial")), "the half-fetched folder is not listed");

    const before = calls(w).length;
    const again = await regen(w, r.url);
    assert.strictEqual(again.code, 0, again.out);
    const second = calls(w).slice(before);
    assert.ok(!second.some((c) => c.cmd === "transmission-create" || (c.rest && c.rest[0] === "--add")), `a second run makes and adds nothing: ${JSON.stringify(second)}`);
  } finally {
    await r.close();
  }
});

/// SWITCHED OFF, NOTHING IS SEEDED AND THE MANIFEST OFFERS NO TORRENT: no torrent is made, every
/// torrent of a release file leaves the daemon (its data kept: never --remove-and-delete), a torrent
/// of something else stays, and the manifest lists neither the .torrent files nor any magnet.
/// Seen red 2026-12-19 with the switch's check taken out (seeding whenever transmission is
/// installed): "the release's torrent left the daemon; another kept" (its .torrent already existed,
/// so nothing new was made; the torrent simply stayed). The silent-relay test below went red too.
test("switched off, nothing is seeded and the manifest offers no torrent", async () => {
  const w = world();
  const v9 = release(w, "v0.9.0", ["HumanityOS-linux-x64.tar.gz", "HumanityOS-linux-x64.tar.gz.torrent"]);
  fs.writeFileSync(path.join(v9, "HumanityOS-linux-x64.tar.gz.torrent"), JSON.stringify({ name: "HumanityOS-linux-x64.tar.gz" }));
  fs.writeFileSync(w.state, JSON.stringify([
    { hash: "a".repeat(40), name: "HumanityOS-linux-x64.tar.gz", location: v9 },
    { hash: "b".repeat(40), name: "something-else.iso", location: path.join(w.dir, "elsewhere") },
  ]));
  const r = await relay(false);
  try {
    const run = await regen(w, r.url);
    assert.strictEqual(run.code, 0, run.out);
    assert.strictEqual(made(w).length, 0, `nothing is made while switched off: ${run.out}`);
    assert.strictEqual(added(w).length, 0, "nothing is handed to the daemon");
    assert.deepStrictEqual(daemon(w).map((t) => t.hash), ["b".repeat(40)], "the release's torrent left the daemon; another kept");
    assert.ok(removals(w).every((c) => c.rest[2] === "--remove"), "the data is never deleted with the torrent");
    assert.ok(!assets(w).some((a) => a.magnet || a.name.endsWith(".torrent")), "the manifest offers no torrent");
    assert.match(run.out, /switched off/);
  } finally {
    await r.close();
  }
});

/// A RELAY THAT DOES NOT ANSWER COUNTS AS OFF: never seed on a guess.
/// Seen red 2026-12-19 with a failed question read as on: "nothing is made when the relay is silent".
test("a relay that does not answer counts as off", async () => {
  const w = world();
  release(w, "v0.9.0", ["HumanityOS-linux-x64.tar.gz"]);
  const run = await regen(w, null);
  assert.strictEqual(run.code, 0, run.out);
  assert.strictEqual(made(w).length, 0, `nothing is made when the relay is silent: ${run.out}`);
  assert.ok(!assets(w).some((a) => a.magnet), "no magnet");
  assert.match(run.out, /treated as off/);
});

/// A RELEASE THE DISK GUARD DELETED LEAVES THE DAEMON: the guard keeps ten releases and runs this
/// script after it deletes one; that release's torrents are taken out (data untouched: it is gone),
/// the others stay.
/// Seen red 2026-12-19 with the removal of torrents whose file is gone taken out: "the deleted
/// release's torrent left the daemon".
test("a release the disk guard deleted leaves the daemon", async () => {
  const w = world();
  const v9 = release(w, "v0.9.0", ["HumanityOS-linux-x64.tar.gz"]);
  release(w, "v0.10.0", ["HumanityOS-linux-x64.tar.gz"]);
  const r = await relay(true);
  try {
    assert.strictEqual((await regen(w, r.url)).code, 0);
    assert.strictEqual(daemon(w).length, 2, "both releases seeded");
    fs.rmSync(v9, { recursive: true });
    const run = await regen(w, r.url);
    assert.strictEqual(run.code, 0, run.out);
    assert.deepStrictEqual(daemon(w).map((t) => path.basename(t.location)), ["v0.10.0"], `the deleted release's torrent left the daemon: ${run.out}`);
    assert.ok(removals(w).every((c) => c.rest[2] === "--remove"), "removed with --remove only");
  } finally {
    await r.close();
  }
});

/// THE RULES FILE DECIDES WHICH FILES ARE SEEDED: a person adds ".zip" with a text editor and the
/// next run seeds the .zip too (moddable with a text editor, CLAUDE.md); takes it out again and the
/// next run stops seeding it and lists its torrent no more.
/// Seen red 2026-12-19 with the suffixes fixed in the script as ".tar.gz": "the .zip is seeded once
/// the rules name it"; and with the removal of torrents the rules no longer name taken out: "the
/// .zip leaves the daemon once the rules drop it".
test("the rules file decides which files are seeded", async () => {
  const w = world({ seed_suffixes: [".tar.gz", ".zip"], trackers: [] });
  const v9 = release(w, "v0.9.0", ["HumanityOS-linux-x64.tar.gz", "HumanityOS-linux-x64.zip", "HumanityOS-windows-x64.exe"]);
  const r = await relay(true);
  try {
    const run = await regen(w, r.url);
    assert.strictEqual(run.code, 0, run.out);
    assert.ok(fs.existsSync(path.join(v9, "HumanityOS-linux-x64.zip.torrent")), `the .zip is seeded once the rules name it: ${run.out}`);
    assert.ok(!fs.existsSync(path.join(v9, "HumanityOS-windows-x64.exe.torrent")), "a file they do not name is not");
    assert.ok(assets(w).some((a) => a.name === "HumanityOS-linux-x64.zip.torrent"), "its torrent is listed");

    fs.writeFileSync(w.rules, JSON.stringify({ seed_suffixes: [".tar.gz"], trackers: [] }));
    const again = await regen(w, r.url);
    assert.strictEqual(again.code, 0, again.out);
    assert.deepStrictEqual(daemon(w).map((t) => t.name), ["HumanityOS-linux-x64.tar.gz"], `the .zip leaves the daemon once the rules drop it: ${again.out}`);
    assert.ok(!assets(w).some((a) => a.name === "HumanityOS-linux-x64.zip.torrent"), "and its torrent is listed no more");
    assert.ok(assets(w).some((a) => a.name === "HumanityOS-linux-x64.tar.gz.torrent"), "the archive's still is");
  } finally {
    await r.close();
  }
});

/// WITHOUT TRANSMISSION IT IS THE HTTPS-ONLY MANIFEST, as on every server today: no magnet, no
/// .torrent listed, even with the switch on.
test("without transmission it is the HTTPS-only manifest", async () => {
  const w = world();
  release(w, "v0.9.0", ["HumanityOS-linux-x64.tar.gz"]);
  const r = await relay(true);
  try {
    const run = await regen(w, r.url, false);
    assert.strictEqual(run.code, 0, run.out);
    assert.match(run.out, /transmission not installed/);
    assert.deepStrictEqual(assets(w).map((a) => a.name), ["HumanityOS-linux-x64.tar.gz"]);
    assert.ok(!assets(w)[0].magnet);
  } finally {
    await r.close();
  }
});

// ── Provisioning: scripts/provision-vps.sh installs the seeder only when chosen ─────────────────

const PROVISION = process.env.HOS_PROVISION_SCRIPT || path.join(ROOT, "scripts", "provision-vps.sh");
const provision = () => fs.readFileSync(PROVISION, "utf8").replace(/\r\n/g, "\n");
function bashPath() {
  if (!WINDOWS) return "bash";
  for (const p of ["C:/Program Files/Git/bin/bash.exe", "C:/Program Files/Git/usr/bin/bash.exe"]) {
    if (fs.existsSync(p)) return p;
  }
  return "bash";
}
const px = (p) => (WINDOWS ? p.replace(/\\/g, "/").replace(/^([A-Za-z]):/, (_, d) => `/${d.toLowerCase()}`) : p);

/// PROVISIONING WRITES TRANSMISSION'S SETTINGS SAFE: the script's own settings writer (section 10b),
/// run on a scratch settings.json that starts as the package leaves it, open to the world: the
/// control port ends on loopback only, behind a password read from the root-only file, with DHT,
/// uTP, local discovery and router port mapping off, the rules' port and upload cap, and other
/// settings kept.
/// Seen red 2026-12-19 with "rpc-bind-address" written as "0.0.0.0": "the control port listens on
/// loopback only".
test("provisioning writes transmission's settings: control on loopback behind the password, TCP only, the rules' cap", () => {
  const sh = provision();
  const section = sh.indexOf("# ── 10b.");
  assert.ok(section > 0, "provision-vps.sh has the seeder's section");
  const start = sh.indexOf("<<'PY'\n", section);
  const end = sh.indexOf("\nPY\n", start);
  assert.ok(start > section && end > start, "with its settings writer");
  const code = sh.slice(start + "<<'PY'\n".length, end);
  assert.ok(!/\$\(cat [^)]*password/.test(sh.slice(section, end)), "the password is not expanded onto a command line");
  const w = world();
  const settings = path.join(w.dir, "settings.json");
  fs.writeFileSync(settings, JSON.stringify({ "rpc-bind-address": "0.0.0.0", "rpc-whitelist-enabled": false, "dht-enabled": true, "utp-enabled": true, "rpc-authentication-required": false, "umask": 18 }));
  const rules = JSON.parse(fs.readFileSync(RULES, "utf8"));
  const r = spawnSync(PYTHON, ["-", settings, w.pass, String(rules.peer_port), String(rules.upload_kb_per_s)], { input: code, encoding: "utf8" });
  assert.strictEqual(r.status, 0, r.stderr);
  const got = JSON.parse(fs.readFileSync(settings, "utf8"));
  assert.strictEqual(got["rpc-bind-address"], "127.0.0.1", "the control port listens on loopback only");
  assert.strictEqual(got["rpc-whitelist-enabled"], true, "and answers loopback only");
  assert.strictEqual(got["rpc-whitelist"], "127.0.0.1");
  assert.strictEqual(got["rpc-authentication-required"], true, "behind a password");
  assert.strictEqual(got["rpc-username"], "humanity");
  assert.strictEqual(got["rpc-password"], PASSWORD, "read from the root-only file");
  for (const key of ["dht-enabled", "utp-enabled", "lpd-enabled", "port-forwarding-enabled", "peer-port-random-on-start"]) {
    assert.strictEqual(got[key], false, `${key} is off: no public UDP port, no router mapping`);
  }
  assert.strictEqual(got["peer-port"], rules.peer_port, "the rules' peer port");
  assert.strictEqual(got["speed-limit-up"], rules.upload_kb_per_s, "the rules' upload cap");
  assert.strictEqual(got["speed-limit-up-enabled"], true, "and the cap is on");
  assert.strictEqual(got["umask"], 18, "settings it does not own are kept");
});

/// PROVISIONING OPENS THE SEEDER'S PORT ONLY WHEN CHOSEN, AND TCP ONLY: the firewall lines run with
/// HUMANITY_SEED_RELEASES unset and set, reading the port from the rules file as the script does.
/// Seen red 2026-12-19 with the rule built outside its `if`: "no seeding port unless chosen".
test("provisioning opens the seeder's port only when chosen, and TCP only", () => {
  const sh = provision();
  const fnLine = sh.split("\n").find((l) => l.startsWith("seed_setting() {"));
  assert.ok(fnLine, "provision-vps.sh reads the rules with seed_setting");
  const start = sh.indexOf('SEED_RULE=""');
  const end = sh.indexOf("\nfi\n", start);
  assert.ok(start > 0 && end > start, "provision-vps.sh builds the seeding rule");
  assert.ok(/\n    \$CALL_RULE\n    \$SEED_RULE\n/.test(sh), "the ruleset carries it");
  assert.ok(sh.indexOf('if [ "$SEED_RELEASES" = 1 ]; then\n  say "release seeder (transmission)"') > 0, "the daemon is installed only when chosen");
  const run = (flag) => {
    const script = `set -euo pipefail\nSEED_CONF='${px(RULES)}'\n${fnLine.replace("python3", `'${px(PYTHON)}'`)}\nSEED_RELEASES='${flag}'\n${sh.slice(start, end)}\nfi\nprintf '%s' "$SEED_RULE"`;
    const r = spawnSync(bashPath(), ["-c", script], { encoding: "utf8" });
    assert.strictEqual(r.status, 0, r.stderr);
    return r.stdout;
  };
  assert.strictEqual(run("0"), "", "no seeding port unless chosen");
  const port = JSON.parse(fs.readFileSync(RULES, "utf8")).peer_port;
  assert.strictEqual(run("1"), `tcp dport ${port} accept`, "chosen: the rules' port, TCP only");
});
