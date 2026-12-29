// scripts/nginx/room.sh on Debian's own nginx.conf: both numbers raised, nothing else touched, and safe to run again.
// Seen red 2026-12-26 with the `worker_rlimit_nofile` part taken out: "the most open files goes up with it".
const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const os = require("os");
const path = require("path");
const { execFileSync, spawnSync } = require("child_process");

const REPO = path.resolve(__dirname, "..", "..");
const DEBIAN = `user www-data;
worker_processes auto;
pid /run/nginx.pid;
include /etc/nginx/modules-enabled/*.conf;

events {
\tworker_connections 768;
\t# multi_accept on;
}

http {
\tsendfile on;
}
`;

// Named from the repository's folder: Git Bash and Node do not write a Windows path the same way.
function run(name) {
  return spawnSync("bash", ["scripts/nginx/room.sh", name], { cwd: REPO, encoding: "utf8" });
}

test("nginx takes as many as the relay has room for", (t) => {
  try {
    execFileSync("bash", ["--version"]);
  } catch {
    return t.skip("no bash here");
  }
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "nginx-room-"));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  const file = path.join(dir, "nginx.conf").replace(/\\/g, "/");
  fs.writeFileSync(file, DEBIAN);
  const first = run(file);
  assert.strictEqual(first.status, 0, first.stderr);
  const now = fs.readFileSync(file, "utf8");
  assert.match(now, /\n\tworker_connections 16384;\n/);
  assert.match(now, /\nworker_rlimit_nofile 32768;\nevents \{\n/, "the most open files goes up with it, outside every block");
  const others = (s) => s.split("\n").filter((l) => !/worker_(connections|rlimit_nofile)/.test(l)).join("\n");
  assert.strictEqual(others(now), others(DEBIAN), "every other line as it was");
  assert.match(run(file).stdout, /already/);
  assert.strictEqual(fs.readFileSync(file, "utf8"), now, "a second time changes nothing");

  fs.writeFileSync(file, "events {}\n");
  assert.strictEqual(run(file).status, 1, "a file it does not know is left alone, and it says so");
  assert.strictEqual(fs.readFileSync(file, "utf8"), "events {}\n");
});
