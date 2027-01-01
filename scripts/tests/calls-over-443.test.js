// Calls over TLS on port 443 (2026-12-08): the server half of the village pilot's "calls over
// TCP/TLS 443" (docs/design/mobile-pilot.md C3; docs/reference/research/2026-12-08-calls-over-443/).
//
// Run: node --test scripts/tests/calls-over-443.test.js   (in `just rig-tests`)
//
// Port 443 is shared by the website and calls relayed over TLS: nginx's stream block
// (scripts/nginx/humanity-stream.conf) reads each TLS hello's name and passes the connection on,
// turn.<domain> to nginx's own TLS ending and from there to the relay's loopback TURN listener,
// everything else to the http blocks, which now listen on 127.0.0.1:8443. Every hop carries a PROXY
// header naming the caller. A mistake in any of it either takes the website down (two listeners on
// 443, or an http block that does not expect the PROXY header) or makes every visitor look like
// 127.0.0.1 (the relay's per-address limits and fail2ban then see one visitor). There is no nginx
// on a developer's machine, so `nginx -t` on the server is the last word; this test holds the
// files to the shape that works, and runs the provisioning script's part that installs the front
// door (under bash, into a scratch folder) for a node with a TURN name and one without.
//
// What it proves:
//  1. The front door: a stream block listening on 443 (IPv4 and IPv6) that reads the name without
//     decrypting (ssl_preread), passes turn.<domain> to 127.0.0.1:5349 and everything else to
//     127.0.0.1:8443, with a PROXY header; the TLS ending on 127.0.0.1:5349 believes the front's
//     header (realip from 127.0.0.1) and passes the plain stream to the relay's 127.0.0.1:3478 with
//     its own; the relay's TCP listener defaults to the call port (3478) and loopback.
//  2. Every https server block (humanity.conf's two, the git mirror's) listens on 127.0.0.1:8443 with
//     proxy_protocol, takes the visitor's address from the header (realip from 127.0.0.1) and writes
//     no port into its own redirects; none listens on 443 itself.
//  3. provision-vps.sh, for a node with HUMANITY_TURN_TLS_DOMAIN: the installed stream file names
//     the node's TURN name, its certificate and its call port; nginx.conf includes it once however
//     often the script runs. Without the setting: no turn route at all, everything to the website.
//
// HOS_NGINX_DIR and HOS_PROVISION_SCRIPT point the test at other copies (each check seen red so).
// Red first, 2026-12-08: humanity.conf as it was (listen 443 ssl): 2 "humanity.conf's block 1
// listens on 127.0.0.1:8443 with the PROXY header"; the front's `proxy_protocol on;` taken out: 1
// "the front door names the caller to the inside listeners"; the provisioning script without its
// `sed -i '/# humanity-turn-route$/d'` line: 3 "a node without a TURN name has no turn route".

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const { spawnSync } = require("node:child_process");

const ROOT = path.resolve(__dirname, "..", "..");
const NGINX = process.env.HOS_NGINX_DIR || path.join(ROOT, "scripts", "nginx");
const SCRIPT = process.env.HOS_PROVISION_SCRIPT || path.join(ROOT, "scripts", "provision-vps.sh");
const lf = (s) => s.replace(/\r\n/g, "\n");
const read = (p) => lf(fs.readFileSync(p, "utf8"));
// The lines of a config without its comments.
const directives = (text) => text.split("\n").map((l) => l.replace(/#.*$/, "").trim().replace(/\s+/g, " ")).filter(Boolean);

// The server blocks of an nginx file (top-level or inside one block such as stream), each as its
// directive lines, found by brace depth.
function serverBlocks(text) {
  const out = [];
  let depth = 0;
  let current = null;
  let currentDepth = -1;
  for (const line of directives(text)) {
    if (/^server\s*\{$/.test(line)) {
      current = [];
      currentDepth = depth;
    } else if (current) {
      current.push(line);
    }
    depth += (line.match(/\{/g) || []).length - (line.match(/\}/g) || []).length;
    if (current && depth === currentDepth) {
      current.pop(); // its closing brace
      out.push(current);
      current = null;
    }
  }
  assert.strictEqual(depth, 0, "the braces balance");
  return out;
}

test("the front door on 443: the TLS hello's name decides, and every hop names the caller", () => {
  const conf = read(path.join(NGINX, "humanity-stream.conf"));
  const lines = directives(conf);
  assert.strictEqual(lines[0], "stream {", "one stream block, for nginx's top level");
  const servers = serverBlocks(conf);
  const front = servers.find((s) => s.includes("listen 443 backlog=4096;"));
  assert.ok(front, "a server listens on 443");
  assert.ok(front.includes("listen [::]:443 backlog=4096;"), "and on IPv6");
  assert.ok(front.includes("ssl_preread on;"), "it reads the name without decrypting");
  assert.ok(front.includes("proxy_pass $humanity_tls_route;"), "and passes by the map");
  assert.ok(front.includes("proxy_protocol on;"), "the front door names the caller to the inside listeners");
  assert.ok(!front.some((l) => /^ssl_certificate/.test(l)), "it never ends the TLS itself");
  const map = conf.slice(conf.indexOf("map $ssl_preread_server_name $humanity_tls_route {"));
  const mapBody = directives(map.slice(0, map.indexOf("}")));
  assert.ok(mapBody.includes("turn.united-humanity.us 127.0.0.1:5349;"), "the TURN name to the TLS ending");
  assert.ok(mapBody.includes("default 127.0.0.1:8443;"), "everything else to the website");
  assert.ok(conf.includes("turn.united-humanity.us 127.0.0.1:5349;  # humanity-turn-route"), "the turn line carries the mark the provisioning script deletes it by");

  const ending = servers.find((s) => s.some((l) => /^listen 127\.0\.0\.1:5349 /.test(l)));
  assert.ok(ending, "the TLS ending listens on 127.0.0.1:5349");
  assert.ok(ending.includes("listen 127.0.0.1:5349 ssl proxy_protocol;"), "with TLS, expecting the front's PROXY header");
  assert.ok(ending.includes("set_real_ip_from 127.0.0.1;"), "believing it from the front only");
  assert.ok(ending.includes("ssl_certificate /etc/letsencrypt/live/united-humanity.us/fullchain.pem;"), "the node's certificate");
  assert.ok(ending.includes("proxy_pass 127.0.0.1:3478;"), "to the relay's TURN listener");
  assert.ok(ending.includes("proxy_protocol on;"), "naming the caller to the relay");

  // The relay's side of the same agreement (src/relay/call_forwarder.rs, call_stream.rs).
  const fwd = read(path.join(ROOT, "src", "relay", "call_forwarder.rs"));
  assert.match(fwd, /TURN_TCP_PORT/, "the relay reads TURN_TCP_PORT");
  assert.match(fwd, /port_of\("TURN_TCP_PORT", port\)/, "which defaults to the call port");
  const stream = read(path.join(ROOT, "src", "relay", "call_stream.rs"));
  assert.match(stream, /TcpListener::bind\(\(Ipv4Addr::LOCALHOST, port\)\)/, "and listens on loopback only");
});

test("every https block listens behind the front door and takes the visitor's address from it", () => {
  for (const name of ["humanity.conf", "git.united-humanity.us.conf"]) {
    const conf = read(path.join(NGINX, name));
    const https = serverBlocks(conf).filter((s) => s.some((l) => /^ssl_certificate /.test(l)));
    assert.ok(https.length > 0, `${name} has https blocks`);
    https.forEach((s, i) => {
      const at = `${name}'s block ${i + 1}`;
      assert.ok(s.some((l) => /^listen 127\.0\.0\.1:8443 ssl proxy_protocol( backlog=4096)?;$/.test(l)), `${at} listens on 127.0.0.1:8443 with the PROXY header`);
      assert.ok(s.includes("set_real_ip_from 127.0.0.1;") && s.includes("real_ip_header proxy_protocol;"), `${at} takes the visitor's address from it`);
      assert.ok(s.includes("port_in_redirect off;"), `${at} writes no inside port into its redirects`);
    });
    const own443 = directives(conf).filter((l) => /^listen\s+(\S+:)?443\b/.test(l));
    assert.deepStrictEqual(own443, [], `no block in ${name} listens on 443 itself`);
  }
});

// ── 3. The provisioning script's part that installs the front door, run for real ──

function bashPath() {
  if (process.platform !== "win32") return "bash";
  for (const p of ["C:/Program Files/Git/bin/bash.exe", "C:/Program Files/Git/usr/bin/bash.exe"]) {
    if (fs.existsSync(p)) return p;
  }
  return "bash";
}
const px = (p) => (process.platform === "win32" ? p.replace(/\\/g, "/").replace(/^([A-Za-z]):/, (_, d) => `/${d.toLowerCase()}`) : p);

const scratch = [];
test.after(() => { for (const d of scratch) fs.rmSync(d, { recursive: true, force: true }); });

/** Run the script's front-door lines with /etc/nginx in a scratch folder; the folder. */
function installFrontDoor(env, times = 1) {
  const sh = read(SCRIPT);
  const start = sh.indexOf('install -m 644 "$REPO/scripts/nginx/humanity-stream.conf" /etc/nginx/humanity-stream.conf');
  assert.ok(start > 0, "provision-vps.sh installs the front door");
  const end = sh.indexOf("\nnginx -t\n", start);
  assert.ok(end > start, "before its nginx -t");
  const etc = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hos-front-door-"));
  scratch.push(etc);
  fs.writeFileSync(path.join(etc, "nginx.conf"), "user www-data;\nevents {\n\tworker_connections 768;\n}\nhttp {\n    include /etc/nginx/sites-enabled/*;\n}\n");
  // The repo the script installs from: this copy of the nginx files.
  const repo = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hos-front-door-repo-"));
  scratch.push(repo);
  fs.mkdirSync(path.join(repo, "scripts", "nginx"), { recursive: true });
  for (const f of ["humanity-stream.conf", "room.sh"]) fs.copyFileSync(path.join(NGINX, f), path.join(repo, "scripts", "nginx", f));
  const part = sh.slice(start, end).split("/etc/nginx/").join(px(etc) + "/");
  for (let i = 0; i < times; i++) {
    const r = spawnSync(bashPath(), ["-c", "set -euo pipefail\n" + part], { env: { ...process.env, REPO: px(repo), ...env }, encoding: "utf8" });
    assert.strictEqual(r.status, 0, `the front-door lines ran: ${r.stderr}`);
  }
  return etc;
}

test("provisioning installs the front door with the node's names, and without a TURN name passes everything to the website", () => {
  const withTurn = installFrontDoor({ TURN_TLS_DOMAIN: "turn.example.org", DOMAIN: "example.org", CALL_PORT: "3479" }, 2);
  const conf = read(path.join(withTurn, "humanity-stream.conf"));
  assert.ok(directives(conf).includes("turn.example.org 127.0.0.1:5349;"), "the node's TURN name to the TLS ending");
  assert.ok(!conf.includes("united-humanity.us"), "nothing of the project's own server is left");
  assert.ok(conf.includes("ssl_certificate /etc/letsencrypt/live/example.org/fullchain.pem;"), "the node's certificate");
  assert.ok(conf.includes("proxy_pass 127.0.0.1:3479;"), "the node's call port");
  const main = read(path.join(withTurn, "nginx.conf"));
  const includes = main.split("\n").filter((l) => l.startsWith("include ") && l.includes("humanity-stream.conf"));
  assert.strictEqual(includes.length, 1, "nginx.conf includes the front door once, the script run twice");
  assert.ok(main.indexOf(includes[0]) > main.lastIndexOf("}"), "at the top level, after the http block");
  assert.match(main, /worker_connections 16384;/, "and nginx takes as many as the relay has room for (scripts/nginx/room.sh)");

  const without = installFrontDoor({ TURN_TLS_DOMAIN: "", DOMAIN: "example.org", CALL_PORT: "3478" });
  const plain = read(path.join(without, "humanity-stream.conf"));
  assert.ok(!directives(plain).some((l) => / 127\.0\.0\.1:5349;$/.test(l)), "a node without a TURN name has no turn route");
  assert.ok(directives(plain).includes("default 127.0.0.1:8443;"), "everything goes to the website");
});
