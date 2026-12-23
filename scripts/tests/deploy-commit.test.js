// A deploy puts the server's files at the commit its program was built from (BUG-704, 2026-12-23).
//
// Run: node --test scripts/tests/deploy-commit.test.js (in `just rig-tests`).
//
// The deploy builds the relay from the push that started it, then updates the server's checkout, whose
// data/ that program reads. The checkout went to the newest main instead: with a second push made while
// the first deploy ran, the server started the first push's program on the second push's files. Twice on
// 2026-12-23 the live world lost its ship that way, until the second deploy was done.
//
// This runs the workflow's own checkout lines, under bash, in a scratch server whose main has moved on.
//
// Seen red 2026-12-23 on deploy.yml as it was: "the program's own commit, not the push made since".

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { spawnSync } = require("node:child_process");

const DEPLOY = path.join(__dirname, "..", "..", ".github", "workflows", "deploy.yml");

function bashPath() {
  if (process.platform !== "win32") return "bash";
  return ["C:/Program Files/Git/bin/bash.exe", "C:/Program Files/Git/usr/bin/bash.exe"].find((p) => fs.existsSync(p)) || "bash";
}

test("a deploy leaves the server's files at the commit its program came from", () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), "hum-deploy-commit-"));
  try {
    const run = (cmd, args, cwd, env) => {
      const r = spawnSync(cmd, args, { cwd, encoding: "utf8", env: { ...process.env, ...env } });
      assert.strictEqual(r.status, 0, `${cmd} ${args.join(" ")}: ${r.stderr || r.error}`);
      return r.stdout.trim();
    };
    const git = (cwd, ...args) => run("git", ["-c", "user.name=t", "-c", "user.email=t@t", "-c", "core.autocrlf=false", ...args], cwd);
    const work = path.join(root, "work");
    const server = path.join(root, "server");
    fs.mkdirSync(work);
    git(work, "init", "-q", "-b", "main");
    const push = (ship) => {
      fs.writeFileSync(path.join(work, "ship.ron"), ship);
      git(work, "add", "ship.ron");
      git(work, "commit", "-q", "-m", ship);
      return git(work, "rev-parse", "HEAD");
    };
    push("before");
    git(root, "clone", "-q", work, server);
    const deploying = push("this push");
    push("the push made since");

    const yml = fs.readFileSync(DEPLOY, "utf8").replace(/\r\n/g, "\n");
    const lines = yml.match(/^ +git fetch origin main\n(?:.*\n)*? +git clean .*\n/m);
    assert.ok(lines, "the deploy's checkout lines");
    run(bashPath(), ["-c", `set -e\n${lines[0]}`], server, { SHA: deploying });

    assert.strictEqual(fs.readFileSync(path.join(server, "ship.ron"), "utf8"), "this push", "the program's own commit, not the push made since");
    assert.strictEqual(git(server, "rev-parse", "HEAD"), deploying);
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});
