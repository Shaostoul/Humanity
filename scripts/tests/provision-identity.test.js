// provision-vps.sh ASSUMES NOTHING ABOUT THE PROJECT'S OWN SERVER (2026-11-28). Until then every
// setting defaulted to united-humanity.us, so a self-hoster who followed the guide without a
// node.env got that domain in their relay's settings and the project operator's mail address on
// their certificate, and on EVERY machine section 5 ran
//   install -m 600 "$REPO/ops/vps/operator-pubkeys.txt" /root/.ssh/authorized_keys
// which gave the project operator root SSH and deleted the owner's own keys. Now the domain and the
// mail address are required, root's keys are touched only when HUMANITY_SSH_KEYS names a file (and
// then only ADDED to), and password login goes off only once root has a key. The project's own
// servers keep their settings in ops/vps/node.env.<server>.
//
// Run: node --test scripts/tests/provision-identity.test.js
//
// The script provisions a whole machine, so it is never run whole here. Two parts of it run for
// real under bash: its opening (settings and checks, everything before section 1, which changes
// nothing) with `id` answering 0, and section 5 (SSH) with /root/.ssh and /etc/ssh pointed into a
// scratch folder and systemctl logging instead of acting. HOS_PROVISION_SCRIPT points the checks at
// another copy of the script: each was seen red on the script as it was (HEAD before this change),
// the failure written beside it. Needs bash (Git for Windows' on Windows). Runs in `just rig-tests`.

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { spawnSync } = require("node:child_process");

const ROOT = path.resolve(__dirname, "..", "..");
const SCRIPT = process.env.HOS_PROVISION_SCRIPT || path.join(ROOT, "scripts", "provision-vps.sh");
const STUBS = path.join(__dirname, "fixtures", "relay-follow");
const WINDOWS = process.platform === "win32";
const lf = (s) => s.replace(/\r\n/g, "\n");
const sh = lf(fs.readFileSync(SCRIPT, "utf8"));

function bashPath() {
  if (!WINDOWS) return "bash";
  for (const p of ["C:/Program Files/Git/bin/bash.exe", "C:/Program Files/Git/usr/bin/bash.exe"]) {
    if (fs.existsSync(p)) return p;
  }
  return "bash";
}
const px = (p) => (WINDOWS ? p.replace(/\\/g, "/").replace(/^([A-Za-z]):/, (_, d) => `/${d.toLowerCase()}`) : p);

// Scratch folders, removed at the end.
const scratch = [];
test.after(() => {
  for (const d of scratch) fs.rmSync(d, { recursive: true, force: true });
});
function tmp(prefix) {
  const d = fs.mkdtempSync(path.join(os.tmpdir(), prefix));
  scratch.push(d);
  return d;
}

// Stand-ins first on PATH: uname and getconf (an x86-64, 64-bit machine), id (root), systemctl
// (logs what it was asked) and install (below).
const stubDir = tmp("hos-prov-stubs-");
for (const f of ["uname", "getconf"]) {
  fs.writeFileSync(path.join(stubDir, f), lf(fs.readFileSync(path.join(STUBS, f), "utf8")));
}
fs.writeFileSync(path.join(stubDir, "id"), '#!/bin/bash\nif [ "$*" = "-u" ]; then echo 0; exit 0; fi\nreal="$(type -P -a id | grep -vF "$STUB_DIR/" | head -n 1)"\nexec "$real" "$@"\n');
fs.writeFileSync(path.join(stubDir, "systemctl"), '#!/bin/bash\necho "systemctl $*" >> "$STUB_LOG"\n');
// install: the real one, except that a folder mode Windows cannot set (`install -d -m 700` on NTFS
// says "Permission denied") is not a failure when the folder is there, as on Linux it would be.
fs.writeFileSync(
  path.join(stubDir, "install"),
  '#!/bin/bash\nreal="$(type -P -a install | grep -vF "$STUB_DIR/" | head -n 1)"\n"$real" "$@" 2>/dev/null && exit 0\nrc=$?\nif [ "$1" = -d ] && [ -d "${!#}" ]; then exit 0; fi\n"$real" "$@"\nexit $rc\n',
);
for (const f of fs.readdirSync(stubDir)) fs.chmodSync(path.join(stubDir, f), 0o755);

/** Run bash code with the stand-ins, no HUMANITY_* setting inherited, and `env` added. The code
 *  goes in a scratch file, not a `-c` argument: on Windows that argument was cut off at about 8,191
 *  characters with no error (2026-12-08, once the opening grew past it), so the script's opening
 *  ended early and "passed" having checked nothing. */
function run(code, env = {}) {
  const clean = Object.fromEntries(Object.entries(process.env).filter(([k]) => !k.startsWith("HUMANITY_")));
  const dir = tmp("hos-prov-log-");
  const log = path.join(dir, "stub.log");
  const file = path.join(dir, "run.sh");
  fs.writeFileSync(file, 'export PATH="$STUB_DIR:$PATH"; ' + code);
  const r = spawnSync(bashPath(), [px(file)], {
    encoding: "utf8",
    env: { ...clean, STUB_DIR: px(stubDir), STUB_LOG: px(log), ...env },
  });
  return { code: r.status, out: `${r.stdout || ""}${r.stderr || ""}`, log: fs.existsSync(log) ? fs.readFileSync(log, "utf8") : "" };
}

/** A scratch checkout: a .git folder, the operator key file the repo carries, and `files`. */
function scratchRepo(files = {}) {
  const repo = tmp("hos-prov-repo-");
  fs.mkdirSync(path.join(repo, ".git"));
  fs.mkdirSync(path.join(repo, "ops", "vps"), { recursive: true });
  fs.copyFileSync(path.join(ROOT, "ops", "vps", "operator-pubkeys.txt"), path.join(repo, "ops", "vps", "operator-pubkeys.txt"));
  for (const [rel, text] of Object.entries(files)) {
    fs.mkdirSync(path.dirname(path.join(repo, rel)), { recursive: true });
    fs.writeFileSync(path.join(repo, rel), text);
  }
  return repo;
}

// The script's opening: everything before section 1 (settings, the machine check, the identity
// checks). It changes nothing on the machine, so it runs whole; then it says what it settled on.
const opening = sh.slice(0, sh.indexOf("# ── 1. Base packages"));
assert.ok(opening.length > 0 && opening.length < sh.length, "the script has its section 1 marker");
const settled = '\necho "SETTLED domain=$DOMAIN mail=$CERT_MAIL keys=${SSH_KEYS:-}"\n';
function runOpening(repo, env = {}) {
  return run(opening + settled, { HUMANITY_REPO: px(repo), ...env });
}

// Section 5, SSH, with root's and sshd's folders in a scratch "machine" folder.
const section5 = (() => {
  const at = sh.indexOf("# ── 5.");
  const end = sh.indexOf("# ── 6.");
  assert.ok(at > 0 && end > at, "the script has its sections 5 and 6");
  return sh.slice(at, end).split("/root/.ssh").join("$MACHINE/root/.ssh").split("/etc/ssh/").join("$MACHINE/etc/ssh/");
})();
// The opening's lines that turn HUMANITY_SSH_KEYS into a path (none in the script as it was).
const keysSetting = (/^SSH_KEYS=.*\ncase "\$SSH_KEYS".*$/m.exec(sh) || [""])[0];
function runSection5(repo, machine, env = {}) {
  return run(`set -euo pipefail\nsay() { echo "=== $* ==="; }\nREPO="${px(repo)}"\n${keysSetting}\n${section5}`, { MACHINE: px(machine), ...env });
}
function scratchMachine(authorizedKeys) {
  const m = tmp("hos-prov-machine-");
  fs.mkdirSync(path.join(m, "etc", "ssh", "sshd_config.d"), { recursive: true });
  if (authorizedKeys !== undefined) {
    fs.mkdirSync(path.join(m, "root", ".ssh"), { recursive: true });
    fs.writeFileSync(path.join(m, "root", ".ssh", "authorized_keys"), authorizedKeys);
  }
  return m;
}
const OWNER_KEY = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOwnerOwnerOwnerOwnerOwnerOwnerOwnerOwner owner@home";
const EXTRA_KEY = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIExtraExtraExtraExtraExtraExtraExtraExtra admin@laptop";
const keysOf = (m) => fs.readFileSync(path.join(m, "root", ".ssh", "authorized_keys"), "utf8");
const harden = (m) => path.join(m, "etc", "ssh", "sshd_config.d", "harden.conf");

// ── The opening: no identity is assumed ─────────────────────────────────────────────────────────

// Seen red on the script as it was: the run went on, "SETTLED domain=united-humanity.us mail=..."
// with the project operator's own address.
test("without a node.env the script refuses before changing anything, naming the setting", () => {
  const r = runOpening(scratchRepo());
  assert.strictEqual(r.code, 1, r.out);
  assert.match(r.out, /!! no domain: set HUMANITY_DOMAIN/);
  assert.ok(!r.out.includes("SETTLED"), `it went on: ${r.out}`);

  const noMail = runOpening(scratchRepo({ "node.env": "HUMANITY_DOMAIN=example.org\n" }));
  assert.strictEqual(noMail.code, 1, noMail.out);
  assert.match(noMail.out, /!! no mail address: set HUMANITY_CERT_MAIL/);

  const badKeys = runOpening(scratchRepo({ "node.env": "HUMANITY_DOMAIN=example.org\nHUMANITY_CERT_MAIL=me@example.org\nHUMANITY_SSH_KEYS=keys/none.pub\n", "keys/none.pub": "# no key here\n" }));
  assert.strictEqual(badKeys.code, 1, badKeys.out);
  assert.match(badKeys.out, /HUMANITY_SSH_KEYS names \S+keys\/none\.pub, which holds no SSH public key/);
});

// Seen red on the script as it was: "SETTLED domain=example.org ... keys=" (no key setting at all).
test("a node's own node.env is what it runs on, its key file read from inside the repo", () => {
  const repo = scratchRepo({ "node.env": `HUMANITY_DOMAIN=example.org\nHUMANITY_CERT_MAIL=me@example.org\nHUMANITY_SSH_KEYS=keys/mine.pub\n`, "keys/mine.pub": `${EXTRA_KEY}\n` });
  const r = runOpening(repo);
  assert.strictEqual(r.code, 0, r.out);
  assert.match(r.out, new RegExp(`SETTLED domain=example\\.org mail=me@example\\.org keys=${px(repo).replace(/[.]/g, "\\.")}/keys/mine\\.pub`));
});

// The project's own servers keep working: each one's settings are in the repo and name its domain
// and the operator's key file, but NOT the certificate mail address (a personal address never goes
// into the repo: it is added on the server by hand, as each file's header says), and the opening
// runs on them once that line is added. Seen red with the two files moved away: "the project's
// servers keep their settings in ops/vps/node.env.<server>".
test("the project's own servers' settings are in the repo, and the script runs on them", () => {
  const profiles = fs.readdirSync(path.join(ROOT, "ops", "vps")).filter((f) => f.startsWith("node.env."));
  assert.deepStrictEqual(profiles.sort(), ["node.env.public.guide", "node.env.united-humanity.us"], "the project's servers keep their settings in ops/vps/node.env.<server>");
  for (const p of profiles) {
    const text = lf(fs.readFileSync(path.join(ROOT, "ops", "vps", p), "utf8"));
    const server = p.slice("node.env.".length);
    assert.match(text, new RegExp(`^HUMANITY_DOMAIN=${server.replace(/[.]/g, "\\.")}$`, "m"), `${p} names its own domain`);
    assert.ok(!/^HUMANITY_CERT_MAIL=/m.test(text) && !/[\w.+-]+@[\w-]+\.[a-z]{2,}/i.test(text), `${p} holds no mail address (it is set on the server by hand)`);
    assert.match(text, /^#.*echo 'HUMANITY_CERT_MAIL=<[^>]+>' >> \/opt\/Humanity\/node\.env$/m, `${p} says how to add the mail line by hand`);
    assert.match(text, /^HUMANITY_SSH_KEYS=ops\/vps\/operator-pubkeys\.txt$/m, `${p} asks for the operator's keys`);
    const without = runOpening(scratchRepo({ "node.env": text }));
    assert.strictEqual(without.code, 1, `${p} alone is refused until the mail line is added: ${without.out}`);
    assert.match(without.out, /!! no mail address: set HUMANITY_CERT_MAIL/);
    const r = runOpening(scratchRepo({ "node.env": `${text}HUMANITY_CERT_MAIL=ops@example.org\n` }));
    assert.strictEqual(r.code, 0, `${p}: ${r.out}`);
    assert.match(r.out, new RegExp(`SETTLED domain=${server.replace(/[.]/g, "\\.")} `));
  }
});

// Seen red on the script as it was: "the domain has no default" failed on
// DOMAIN="${HUMANITY_DOMAIN:-united-humanity.us}".
test("nothing the script runs names the project's server, its operator or their keys", () => {
  assert.match(sh, /^DOMAIN="\$\{HUMANITY_DOMAIN:-\}"$/m, "the domain has no default");
  assert.match(sh, /^CERT_MAIL="\$\{HUMANITY_CERT_MAIL:-\}"$/m, "the mail address has no default");
  const commands = sh.split("\n").filter((l) => !/^\s*#/.test(l));
  for (const l of commands) {
    // A mail address in a command (a systemd unit name such as getty@tty1.service is not one).
    const bare = l.replace(/https?:\/\/\S+/g, "").replace(/[\w-]+@[\w*.-]*\.service(\.d)?/g, "");
    assert.ok(!/[\w.+-]+@[\w-]+\.[a-z]{2,}/i.test(bare), `the script names a person's mail address: ${l.trim()}`);
    assert.ok(!l.includes("operator-pubkeys"), `the script installs the operator's keys by itself: ${l.trim()}`);
  }
  // united-humanity.us appears only where the shipped nginx configs' own names are replaced by this
  // node's (the site, and since 2026-12-08 the port-443 front door, humanity-stream.conf).
  const named = commands.filter((l) => l.includes("united-humanity"));
  assert.ok(named.length > 0, "the shipped nginx config's names are replaced");
  for (const l of named) {
    assert.ok(/^sed -i "s\/[^"]*united-humanity\\\.us\/\$[A-Z_]+\/g/.test(l.trim()), `the project's domain appears outside the nginx substitution: ${l.trim()}`);
  }
});

// ── Section 5: root's keys are the owner's ──────────────────────────────────────────────────────

// THE DEFECT. Seen red on the script as it was: "root's authorized_keys is untouched" failed, the
// file held the two keys of ops/vps/operator-pubkeys.txt, and the owner's was gone.
test("without HUMANITY_SSH_KEYS, root's authorized_keys is left exactly as it is", () => {
  const before = `${OWNER_KEY}\n# my note\n`;
  const m = scratchMachine(before);
  const r = runSection5(scratchRepo(), m);
  assert.strictEqual(r.code, 0, r.out);
  assert.strictEqual(keysOf(m), before, "root's authorized_keys is untouched");
  // Root has a key, so password login goes off.
  assert.match(fs.readFileSync(harden(m), "utf8"), /^PasswordAuthentication no$/m);
  assert.match(r.log, /^systemctl reload ssh$/m);
});

// Seen red on the script as it was: "the owner's own key is kept" failed (the file was replaced).
test("HUMANITY_SSH_KEYS adds its keys, keeps every key already there, and adds none twice", () => {
  const before = `${OWNER_KEY}\n`;
  const m = scratchMachine(before);
  const repo = scratchRepo({ "keys/team.pub": `# the team's keys\r\n${EXTRA_KEY}\r\n\r\n${OWNER_KEY}\r\n` });
  const r = runSection5(repo, m, { HUMANITY_SSH_KEYS: "keys/team.pub" });
  assert.strictEqual(r.code, 0, r.out);
  assert.ok(keysOf(m).startsWith(before), "the owner's own key is kept, first, as it was");
  assert.strictEqual(keysOf(m), `${OWNER_KEY}\n${EXTRA_KEY}\n`, "the new key is added once, the owner's not twice, no comment or blank line copied");
  assert.match(r.out, /added 1 SSH key\(s\) from \S+keys\/team\.pub to \S+authorized_keys \(none removed\)/);
  const again = runSection5(repo, m, { HUMANITY_SSH_KEYS: "keys/team.pub" });
  assert.strictEqual(again.code, 0, again.out);
  assert.strictEqual(keysOf(m), `${OWNER_KEY}\n${EXTRA_KEY}\n`, "a second run adds nothing");

  // A fresh machine (no /root/.ssh yet) given a key file gets exactly those keys, then key-only login.
  const fresh = scratchMachine(undefined);
  const r2 = runSection5(repo, fresh, { HUMANITY_SSH_KEYS: "keys/team.pub" });
  assert.strictEqual(r2.code, 0, r2.out);
  assert.strictEqual(keysOf(fresh), `${EXTRA_KEY}\n${OWNER_KEY}\n`, "the file's keys, in its order");
  assert.match(fs.readFileSync(harden(fresh), "utf8"), /^PermitRootLogin prohibit-password$/m);
});

// NEVER A LOCKOUT. A machine whose root logs in with a password (no key at all): the script must not
// turn passwords off. Seen red on the script as it was: "no authorized_keys was made" (it wrote the
// operator's keys there, then turned root's password login off).
test("while root has no key, password login is left on and the script says why", () => {
  const m = scratchMachine(undefined);
  const r = runSection5(scratchRepo(), m);
  assert.strictEqual(r.code, 0, r.out);
  assert.ok(!fs.existsSync(path.join(m, "root", ".ssh", "authorized_keys")), "no authorized_keys was made");
  assert.ok(!fs.existsSync(harden(m)), "password login was not turned off");
  assert.ok(!/reload ssh/.test(r.log), "sshd was not reloaded");
  assert.match(r.out, /root has no SSH key in \S+authorized_keys, so password login is left as it is \(turning it off now would lock you out\)/);
});

// ── Section 4: the system log is kept 14 days (operator, 2026-12-09) ───────────────────────────
// The journal holds the relay's log; it had only a size cap, so it kept whatever it held with no time
// limit, for anyone who reads the disk (a court order included). Section 4 now installs a journald
// drop-in with a 14-day limit, writes it only when it says something else, and restarts journald;
// section 13 fails a provision whose system log has no such limit. Run here with /etc/systemd and
// /var/log/journal pointed into a scratch "machine" folder. Seen red on the script as it was (HEAD,
// through HOS_PROVISION_SCRIPT): "the drop-in is written" (no such file).
const section4 = (() => {
  const at = sh.indexOf("# ── 4.");
  const end = sh.indexOf("# ── 5.");
  assert.ok(at > 0 && end > at, "the script has its sections 4 and 5");
  return sh.slice(at, end).split("/etc/systemd/").join("$MACHINE/etc/systemd/").split("/var/log/journal").join("$MACHINE/var/log/journal");
})();
const runSection4 = (m) => run(`set -euo pipefail\nsay() { echo "=== $* ==="; }\n${section4}`, { MACHINE: px(m) });
test("section 4 keeps the system log 14 days with a journald drop-in, idempotently, and section 13 checks it", () => {
  const m = tmp("hos-prov-journal-");
  const dropIn = path.join(m, "etc", "systemd", "journald.conf.d", "90-humanity-retention.conf");
  const want = "[Journal]\nMaxRetentionSec=14day\n";
  const once = runSection4(m);
  assert.strictEqual(once.code, 0, once.out);
  assert.ok(fs.existsSync(dropIn), "the drop-in is written");
  assert.strictEqual(fs.readFileSync(dropIn, "utf8"), want, "exactly a 14-day limit");
  assert.match(once.log, /^systemctl restart systemd-journald$/m, "journald restarted to take it");
  assert.match(once.out, /the system log is now kept 14 days/);
  const again = runSection4(m);
  assert.strictEqual(again.code, 0, again.out);
  assert.ok(!/now kept 14 days/.test(again.out), "a second run leaves the drop-in as it is");
  assert.strictEqual(fs.readFileSync(dropIn, "utf8"), want);
  // A drop-in that says something else is put right.
  fs.writeFileSync(dropIn, "[Journal]\nMaxRetentionSec=1year\n");
  const fixed = runSection4(m);
  assert.strictEqual(fixed.code, 0, fixed.out);
  assert.strictEqual(fs.readFileSync(dropIn, "utf8"), want, "a different limit is replaced");
  const assertions = sh.slice(sh.indexOf("# ── 13."));
  assert.ok(
    assertions.split("\n").some((l) => l.includes("grep -qx 'MaxRetentionSec=14day' /etc/systemd/journald.conf.d/90-humanity-retention.conf") && l.includes("fail=1")),
    "section 13 fails a provision without the limit",
  );
});
