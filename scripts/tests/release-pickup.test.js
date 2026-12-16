// The Windows PC's hourly release pickup (scripts/lib/release-pickup.js, run by
// `node scripts/archive-build.js --from-release --when-idle`): what one run decides, which running
// programs count as a game, and the two HTTPS requests, fed a stand-in fetch so nothing touches the
// network. Pure node, no game, no cargo: runs in `just rig-tests`.
//
// Proven red, 2026-12-15 (each guard broken by hand, the tests run, the guard restored):
// "newer-here" removed from pickupDecision failed "a newer copy is left alone"; the game check
// removed failed "a running game means the next run"; the --background exclusion removed failed
// "the base service is no game"; the unreadable-list answer removed failed "an unreadable list
// waits"; the content-length check removed failed "a short download is never kept"; numeric
// comparison replaced by string comparison failed "0.1589.10 is newer than 0.1589.9" and four
// more; a copy with an unreadable path no longer counted failed "a copy of ours whose path could
// not be read counts as running here".

const { test } = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const os = require("os");
const path = require("path");

const P = require("../lib/release-pickup.js");

test("0.1589.10 is newer than 0.1589.9: versions compare number by number", () => {
  assert.ok(P.compareVersions("0.1589.10", "0.1589.9") > 0);
  assert.ok(P.compareVersions("v0.1589.9", "0.1590.0") < 0);
  assert.strictEqual(P.compareVersions("v1.2.3", "1.2.3"), 0);
  assert.throws(() => P.compareVersions("1.2", "1.2.3"));
});

test("the same version: nothing to do", () => {
  assert.strictEqual(P.pickupDecision({ have: "0.1589.10", want: "0.1589.10" }), "same");
});

test("a newer copy is left alone (a build delivered since the release)", () => {
  assert.strictEqual(P.pickupDecision({ have: "0.1590.2", want: "0.1590.1" }), "newer-here");
  assert.strictEqual(P.pickupDecision({ have: "0.1589.10", want: "0.1589.9" }), "newer-here");
});

test("an older copy and nothing running: deliver", () => {
  assert.strictEqual(P.pickupDecision({ have: "0.1589.8", want: "0.1589.10", games: [] }), "deliver");
});

test("a copy with no readable version counts as older", () => {
  assert.strictEqual(P.pickupDecision({ have: null, want: "0.1589.10" }), "deliver");
  assert.strictEqual(P.pickupDecision({ have: "garbage", want: "0.1589.10" }), "deliver");
});

test("a running game means the next run: nothing is closed", () => {
  assert.strictEqual(P.pickupDecision({ have: "0.1589.8", want: "0.1589.10", games: [{ pid: 7 }] }), "game-running");
});

test("an unreadable list waits: whether a game runs is unknown", () => {
  assert.strictEqual(P.pickupDecision({ have: "0.1589.8", want: "0.1589.10", games: [], listed: false }), "unknown");
});

const ROOT = "C:\\Humanity";
const proc = (pid, exe, cmd = "", name = exe.split(/[\\/]/).pop()) => ({ pid, exe, cmd, name });

test("the stable copy and an archived copy running from the checkout are games", () => {
  const list = [
    proc(1, "C:\\Humanity\\HumanityOS.exe", '"C:\\Humanity\\HumanityOS.exe" --play'),
    proc(2, "C:\\Humanity\\v0.1589.8_HumanityOS.exe"),
  ];
  assert.deepStrictEqual(P.runningGames(list, ROOT).map((p) => p.pid), [1, 2]);
});

test("the base service is no game", () => {
  const list = [proc(3, "C:\\Humanity\\HumanityOS.exe", '"C:\\Humanity\\HumanityOS.exe" --background')];
  assert.deepStrictEqual(P.runningGames(list, ROOT), []);
});

test("copies elsewhere and other programs are not this folder's games", () => {
  const list = [
    proc(4, "C:\\Humanity\\target\\release\\HumanityOS.exe"),
    proc(5, "C:\\Humanity\\.claude\\worktrees\\x\\HumanityOS.exe"),
    proc(6, "C:\\Windows\\explorer.exe"),
    proc(7, "C:\\Humanity\\HumanityOS-tool.exe"),
  ];
  assert.deepStrictEqual(P.runningGames(list, ROOT), []);
});

test("a copy of ours whose path could not be read counts as running here", () => {
  const list = [{ pid: 8, exe: "", name: "HumanityOS.exe", cmd: "" }];
  assert.deepStrictEqual(P.runningGames(list, ROOT).map((p) => p.pid), [8]);
});

test("the folder matches whatever the case and slashes (Windows paths)", () => {
  const list = [proc(9, "c:/humanity/HUMANITYOS.EXE")];
  assert.deepStrictEqual(P.runningGames(list, "C:\\Humanity\\").map((p) => p.pid), [9]);
});

test("Linux paths work the same way", () => {
  const list = [proc(10, "/home/u/Humanity/HumanityOS"), proc(11, "/home/u/Humanity/HumanityOS", "/home/u/Humanity/HumanityOS --background")];
  assert.deepStrictEqual(P.runningGames(list, "/home/u/Humanity").map((p) => p.pid), [10]);
});

test("the GitHub repository comes from either form of the origin URL", () => {
  assert.strictEqual(P.githubRepo("https://github.com/Shaostoul/Humanity.git"), "Shaostoul/Humanity");
  assert.strictEqual(P.githubRepo("git@github.com:Shaostoul/Humanity.git"), "Shaostoul/Humanity");
  assert.strictEqual(P.githubRepo("https://github.com/Shaostoul/Humanity"), "Shaostoul/Humanity");
  assert.strictEqual(P.githubRepo("https://git.united-humanity.us/x/Humanity.git"), null);
  assert.strictEqual(P.githubRepo(""), null);
});

// A stand-in fetch: answers by URL, records what was asked and with which headers.
function fakeFetch(routes) {
  const asked = [];
  const fn = async (url, opt = {}) => {
    asked.push({ url, headers: opt.headers || {} });
    const r = routes[url];
    if (!r) return new Response("not found", { status: 404 });
    return typeof r === "function" ? r() : r;
  };
  fn.asked = asked;
  return fn;
}

test("the newest tag comes from the public API, asked without any sign-in", async () => {
  const f = fakeFetch({ "https://api.github.com/repos/o/r/releases/latest": new Response(JSON.stringify({ tag_name: "v0.1589.10" })) });
  assert.strictEqual(await P.newestReleaseTag("o/r", f), "v0.1589.10");
  assert.strictEqual(f.asked[0].headers["User-Agent"], P.USER_AGENT);
  assert.ok(!("Authorization" in f.asked[0].headers));
});

test("a refused API request or a tag of the wrong shape is an error, not a guess", async () => {
  await assert.rejects(P.newestReleaseTag("o/r", fakeFetch({})), /404/);
  const odd = fakeFetch({ "https://api.github.com/repos/o/r/releases/latest": new Response(JSON.stringify({ tag_name: "assets-2026" })) });
  await assert.rejects(P.newestReleaseTag("o/r", odd), /no tag like/);
});

const scratch = () => fs.mkdtempSync(path.join(os.tmpdir(), "release-pickup-test-"));
const URL_ASSET = "https://github.com/o/r/releases/download/v1.2.3/HumanityOS-windows-x64.exe";

test("a whole download is written in full", async () => {
  const dir = scratch();
  try {
    const file = path.join(dir, "HumanityOS-windows-x64.exe");
    const f = fakeFetch({ [URL_ASSET]: new Response("program bytes", { headers: { "content-length": "13" } }) });
    assert.strictEqual(await P.downloadAsset({ repo: "o/r", tag: "v1.2.3", asset: "HumanityOS-windows-x64.exe", file, fetchImpl: f }), true);
    assert.strictEqual(fs.readFileSync(file, "utf8"), "program bytes");
    assert.ok(!fs.existsSync(file + ".part"));
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test("no asset yet (404): false, and nothing is written", async () => {
  const dir = scratch();
  try {
    const file = path.join(dir, "x.exe");
    assert.strictEqual(await P.downloadAsset({ repo: "o/r", tag: "v1.2.3", asset: "x.exe", file, fetchImpl: fakeFetch({}) }), false);
    assert.deepStrictEqual(fs.readdirSync(dir), []);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test("a short download is never kept", async () => {
  const dir = scratch();
  try {
    const file = path.join(dir, "HumanityOS-windows-x64.exe");
    const f = fakeFetch({ [URL_ASSET]: new Response("short", { headers: { "content-length": "999" } }) });
    await assert.rejects(P.downloadAsset({ repo: "o/r", tag: "v1.2.3", asset: "HumanityOS-windows-x64.exe", file, fetchImpl: f }), /5 of its 999 bytes/);
    assert.deepStrictEqual(fs.readdirSync(dir), []);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test("the log keeps one dated line a run and trims its oldest half past 256 KB", () => {
  const dir = scratch();
  try {
    const file = path.join(dir, "sub", "release-pickup.log");
    P.appendLog("first", file);
    assert.match(fs.readFileSync(file, "utf8"), /^\d{4}-\d\d-\d\dT[^ ]+ first\n$/);
    fs.writeFileSync(file, "old line\n".repeat(40000)); // about 360 KB
    P.appendLog("newest", file);
    const after = fs.readFileSync(file, "utf8");
    assert.ok(after.length < 256 * 1024, `trimmed to ${after.length} bytes`);
    assert.match(after, /newest\n$/);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test("the log sits in the scripts' per-computer folder", () => {
  assert.strictEqual(P.logFile({ LOCALAPPDATA: "C:\\L" }, "C:\\H"), path.join("C:\\L", "HumanityOS", "release-pickup.log"));
  assert.strictEqual(P.logFile({}, "/home/u"), path.join("/home/u", "AppData", "Local", "HumanityOS", "release-pickup.log"));
});
