// Synced folders on the website (docs/design/synced-folders.md, rung 1, 2026-12-10).
//
// Run: node --test scripts/tests/synced-folders-web.test.js
//
// The desktop app keeps folders the same on a person's devices by sealed notes to themselves,
// [[hum:files:v1]]{...} (src/net/synced_folders.rs). The website keeps no folders (a web page
// cannot keep a folder on the disk in step while it is closed), but a person signed in on the
// website receives those notes in their mailbox all the same, so the chat must swallow them: never
// stored, listed or shown as a message. What this proves:
//  1. The website's marker is the desktop's, character for character (src/net/dm_pq.rs CTL_FILES).
//  2. The chat's control screen (chat-social.js ingestDmControl) consumes a text starting with it,
//     run as the browser runs it, before anything else could store or show it.

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const ROOT = path.join(__dirname, "..", "..");
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, "web");

function nativeMarker() {
  const src = fs.readFileSync(path.join(ROOT, "src", "net", "dm_pq.rs"), "utf8");
  const m = src.match(/pub const CTL_FILES: &str = "([^"]+)";/);
  assert.ok(m, "src/net/dm_pq.rs declares CTL_FILES");
  return m[1];
}

function webMarker() {
  const src = fs.readFileSync(path.join(WEB, "chat", "crypto.js"), "utf8");
  const m = src.match(/const CTL_FILES = '([^']+)';/);
  assert.ok(m, "web/chat/crypto.js declares CTL_FILES");
  return m[1];
}

test("the website's marker is the desktop's", () => {
  assert.strictEqual(webMarker(), nativeMarker());
});

test("the chat swallows a synced-folder note, whoever sent it", async () => {
  const src = fs.readFileSync(path.join(WEB, "chat", "chat-social.js"), "utf8").replace(/\r\n/g, "\n");
  const at = src.indexOf("async function ingestDmControl(inner)"), start = src.indexOf("function isUnknownNote(inner)");
  assert.ok(start >= 0 && at > start, "chat-social.js has ingestDmControl after what it asks");
  // Its own text and that of the small functions it asks, up to the next top-level function.
  const end = src.indexOf("\n}\n", at);
  const fn = src.slice(start, end + 3);
  const ctx = {
    CTL_PERMIT: "[[hum:permit:v1]]",
    CTL_TASK: "[[hum:task:v1]]",
    CTL_ORG: "[[hum:org:v1]]",
    CTL_FILES: webMarker(),
    CTL_FOLLOW: "[[hum:follow]]",
    CTL_UNFOLLOW: "[[hum:unfollow]]",
    CTL_FRIEND_CERT: "[[hum:friend-cert]]",
    window: {},
    myKey: "me",
  };
  vm.createContext(ctx);
  vm.runInContext(fn, ctx);
  const note = webMarker() + '{"folder":"0123456789abcdef0123456789abcdef","files":[]}';
  assert.strictEqual(await ctx.ingestDmControl({ text: note, from: "me", to: "me" }), true, "my own note is consumed");
  assert.strictEqual(await ctx.ingestDmControl({ text: note, from: "someone", to: "me" }), true, "one from anyone else is consumed too, never shown");
  assert.strictEqual(await ctx.ingestDmControl({ text: "hello", from: "someone", to: "me" }), false, "an ordinary message is not");
});
