// What a server sets outside the relay (scripts/server-settings.sh), 2026-12-31: that the check names each setting a server lacks, that `apply`
// writes what the two project servers run, and that an nginx too old for `http2 on;` is not given it.
//
// Run: node --test scripts/tests/server-settings.test.js (in `just rig-tests`). The real script under bash, with stand-ins for the commands it asks
// (sysctl, sshd, ss, nginx). The red of the check is the test itself: a server that lacks one, for each of them in turn.

"use strict";
const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const scratch = require("../lib/scratch.js");
const path = require("node:path");
const { spawnSync } = require("node:child_process");

const ROOT = path.join(__dirname, "..", "..");
const SCRIPT = path.join(ROOT, "scripts", "server-settings.sh");
const { judgeSettings } = require("../lib/server-files.js");
const read = (...p) => fs.readFileSync(path.join(ROOT, ...p), "utf8").replace(/\r\n/g, "\n");
const posix = (p) => (process.platform === "win32" ? p.replace(/\\/g, "/").replace(/^([A-Za-z]):/, (_, d) => "/" + d.toLowerCase()) : p);
const bash = process.platform !== "win32" ? "bash" : ["C:/Program Files/Git/bin/bash.exe", "C:/Program Files/Git/usr/bin/bash.exe"].find((p) => fs.existsSync(p)) || "bash";

// A server as it should be, each answer a line of its own to change.
const GOOD = {
  "net.ipv4.tcp_congestion_control": "bbr",
  "net.core.default_qdisc": "fq",
  "net.ipv4.tcp_max_syn_backlog": "4096",
  "net.core.somaxconn": "4096",
  door: "4096",
  door6: "4096",
  inner: "4096",
  maxauthtries: "3",
  x11forwarding: "no",
  worker_connections: "16384",
  http2: "http2 on;",
  nginx: "1.26.3",
};

function server(t, has) {
  const s = { ...GOOD, ...has };
  const dir = fs.mkdtempSync(path.join(scratch.dir(), "hos-settings-"));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  const cmd = (name, body) => fs.writeFileSync(path.join(dir, name), `#!/usr/bin/env bash\n${body}\n`, { mode: 0o755 });
  const sysctls = Object.entries(s).filter(([k]) => k.startsWith("net.")).map(([k, v]) => `"${k}") echo "${v}";;`).join(" ");
  cmd("sysctl", `[ "$1" = -n ] && case "$2" in ${sysctls} esac; exit 0`);
  cmd("sshd", `[ "$1" = -t ] && exit ${s.sshd_refuses ? 1 : 0}; printf 'port 22\\nmaxauthtries ${s.maxauthtries}\\nx11forwarding ${s.x11forwarding}\\n'`);
  const inner = s.inner ? `LISTEN 0 ${s.inner} 127.0.0.1:8443 0.0.0.0:*\\n` : "";
  cmd("ss", `printf 'LISTEN 0 128 0.0.0.0:22 0.0.0.0:*\\n${inner}LISTEN 0 ${s.door} 0.0.0.0:443 0.0.0.0:*\\nLISTEN 0 ${s.door6} [::]:443 [::]:*\\n'`);
  cmd("nginx", `[ "$1" = -v ] && { echo "nginx version: nginx/${s.nginx}" >&2; exit 0; }; printf 'events {\\n\\tworker_connections ${s.worker_connections};\\n}\\n${s.http2}\\n'`);
  cmd("systemctl", "exit 0");
  cmd("modprobe", "exit 0");
  const run = (what) => spawnSync(bash, ["-c", `PATH="${posix(dir)}:$PATH" ETC="${posix(path.join(dir, "etc"))}" bash "${posix(SCRIPT)}" ${what}`], { encoding: "utf8", timeout: 60000 });
  return { run, etc: (p) => path.join(dir, "etc", p) };
}

test("a server with every setting passes, and each one it lacks is named", async (t) => {
  const ok = server(t, {}).run("check");
  assert.strictEqual(ok.stdout.trim(), "SETTINGS OK", ok.stderr);
  assert.strictEqual(ok.status, 0);
  // Without an inner door (public.guide), and with an nginx that has no `http2 on;`, nothing is asked about them.
  assert.strictEqual(server(t, { inner: "" }).run("check").status, 0);
  assert.strictEqual(server(t, { nginx: "1.22.1", http2: "" }).run("check").status, 0);
  for (const [lacking, word] of [
    [{ "net.ipv4.tcp_congestion_control": "cubic" }, "tcp_congestion_control"],
    [{ "net.core.default_qdisc": "pfifo_fast" }, "default_qdisc"],
    [{ "net.ipv4.tcp_max_syn_backlog": "512" }, "tcp_max_syn_backlog"],
    [{ "net.core.somaxconn": "128" }, "somaxconn"],
    [{ door: "511" }, "port 443"],
    [{ door6: "511" }, "port 443"],
    [{ inner: "511" }, "port 8443"],
    [{ maxauthtries: "6" }, "MaxAuthTries"],
    [{ x11forwarding: "yes" }, "X11Forwarding"],
    [{ worker_connections: "768" }, "worker_connections"],
    [{ http2: "" }, "http2"],
  ]) {
    const r = server(t, lacking).run("check");
    const said = r.stdout.trim().split("\n");
    assert.ok(r.status === 1 && said.length === 1 && said[0].startsWith("LACKS ") && said[0].includes(word), `${JSON.stringify(lacking)}: ${r.status} ${r.stdout}`);
    const told = judgeSettings({ name: "a server" }, { out: r.stdout, err: "" });
    assert.ok(!told.ok && told.line.includes(word), told.line);
  }
});

test("what the check says over ssh is read, and no answer is not a pass", () => {
  assert.ok(judgeSettings({ name: "x" }, { out: "SETTINGS OK\n", err: "" }).ok);
  const none = judgeSettings({ name: "x" }, { out: "", err: "ssh: connect to host x port 22: timed out" });
  assert.ok(!none.ok && /^UNREACHABLE: x: .*timed out/.test(none.line), none.line);
});

test("apply writes the settings, leaves http2 out where nginx is too old, and takes back what sshd refuses", (t) => {
  const s = server(t, {});
  const r = s.run("apply");
  assert.strictEqual(r.status, 0, r.stderr);
  const at = (p) => fs.readFileSync(s.etc(p), "utf8");
  assert.match(at("sysctl.d/90-humanity-net.conf"), /^net\.core\.default_qdisc = fq\nnet\.ipv4\.tcp_congestion_control = bbr\nnet\.ipv4\.tcp_max_syn_backlog = 4096\n/m);
  assert.strictEqual(at("modules-load.d/humanity-bbr.conf"), "tcp_bbr\n");
  assert.strictEqual(at("ssh/sshd_config.d/10-humanity.conf"), "MaxAuthTries 3\nX11Forwarding no\n");
  assert.match(at("nginx/conf.d/humanity-defaults.conf"), /^http2 on;$/m);
  const old = server(t, { nginx: "1.22.1", http2: "" });
  assert.strictEqual(old.run("apply").status, 0);
  assert.ok(!fs.existsSync(old.etc("nginx/conf.d/humanity-defaults.conf")), "nginx 1.22 would not start with `http2 on;`");
  const refuses = server(t, { sshd_refuses: true });
  assert.strictEqual(refuses.run("apply").status, 0);
  assert.ok(!fs.existsSync(refuses.etc("ssh/sshd_config.d/10-humanity.conf")), "a file sshd does not take would keep it from starting");
});

test("a new server gets them: the setup script applies them, and the site's files ask for the room", () => {
  const setup = read("scripts", "provision-vps.sh");
  const [apply, test_] = [setup.indexOf('server-settings.sh" apply'), setup.indexOf("\nnginx -t\n")];
  assert.ok(apply > 0 && apply < test_, "applied before nginx checks its files");
  assert.match(read("scripts", "nginx", "humanity-stream.conf"), /^ *listen 443 backlog=4096;\n *listen \[::\]:443 backlog=4096;$/m);
  const inner = [...read("scripts", "nginx", "humanity.conf").matchAll(/^ *listen 127\.0\.0\.1:8443[^;\n]*;/gm)].map((m) => m[0].includes("backlog=4096"));
  assert.deepStrictEqual(inner, [true, false, false], "said once for the address: nginx refuses it said twice");
});
