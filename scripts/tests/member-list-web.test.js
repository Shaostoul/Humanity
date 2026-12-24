// The website's member list (2026-12-23, docs/design/flood-defense.md section 14): the server sends
// everyone once, at sign-in, and from then on only the rows that change (relay:
// src/relay/handlers/member_list.rs). web/chat/app.js `membersAfter` makes the whole list from them.
//
// Run: node --test scripts/tests/member-list-web.test.js   (in `just rig-tests`)
//
// That every script on the page that reads the list still gets it is proved by
// file-transfer-chat-web.test.js, whose people come and go by `member_changes`.
// HOS_WEB_DIR points the test at another copy of web/ (used to see each test red).

const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");

const WEB = process.env.HOS_WEB_DIR || path.join(__dirname, "..", "..", "web");
const app = fs.readFileSync(path.join(WEB, "chat", "app.js"), "utf8").replace(/\r\n/g, "\n");
const from = app.indexOf("function membersAfter(");
assert.ok(from > 0, "web/chat/app.js has membersAfter");
const membersAfter = new Function(app.slice(from, app.indexOf("\n}\n", from) + 2) + "\nreturn membersAfter;")();

const row = (name, public_key, online, more = {}) => ({ name, public_key, online, ...more });
const names = (list) => list.map((u) => `${u.name} ${u.public_key} ${u.online ? "online" : "offline"}`);

// Seen red 2026-12-23 with the rows kept by key and not by name: "in the order of their names"
// (two Beas).
test("a change takes the place of that person's row, and everyone else stays as they were", () => {
  const start = [row("Ann", "ka", true), row("bea", "kb", false), row("Cy", "kc", true)];
  const came = membersAfter(start, { changed: [row("bea", "kb", true)], gone: [] });
  assert.deepEqual(names(came), ["Ann ka online", "bea kb online", "Cy kc online"], "in the order of their names");
  assert.equal(came[0], start[0], "a row nobody mentioned is the one it was");
  assert.deepEqual(names(membersAfter(came, { changed: [row("Bea", "kb2", true)], gone: [] })), ["Ann ka online", "Bea kb2 online", "Cy kc online"], "a new key takes the name's place, in any capitals");
});

test("a name that is gone goes, a renamed person is one person, and a new one is added in place", () => {
  const start = [row("Ann", "ka", true), row("Cy", "kc", true)];
  assert.deepEqual(names(membersAfter(start, { changed: [row("Annika", "ka", true)], gone: ["ann"] })), ["Annika ka online", "Cy kc online"]);
  assert.deepEqual(names(membersAfter(start, { changed: [row("Bo", "kb", true)], gone: [] })), ["Ann ka online", "Bo kb online", "Cy kc online"]);
  assert.deepEqual(names(membersAfter(start, { changed: [], gone: ["ann", "cy"] })), []);
  assert.deepEqual(names(membersAfter([], { changed: [row("Ann", "ka", true)] })), ["Ann ka online"]);
});
