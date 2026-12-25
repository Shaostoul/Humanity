// How long a room keeps its messages, on the website (2026-12-24, docs/design/chat-channels.md
// section 9). The operator, 2026-12-24: "This is configurable, correct? In server settings? Some
// people might want shorter. Even minutes short."
//
// What it holds:
//  1. web/shared/keep-time.js gives every answer of the shared fixture (fixtures/keep-time-v1.json),
//     which holds the relay's rules and the desktop app's words to the same answers;
//  2. the picker: as the server, minutes, hours, days or forever, and typing a number never turns
//     into forever or into another unit;
//  3. lines whose time is up leave the room shown: only that room's, only those before the time the
//     server names, never a pinned one; what is left still says who wrote it;
//  4. every page that says a time loads the words first.
//
// Run: node --test scripts/tests/keep-time-web.test.js (in `just rig-tests`). HOS_WEB_DIR points it
// at another copy of web/. Seen red 2026-12-24, one break at a time: a room's own time passed over (1);
// a change from ten years to forever read as shorter, and one from forever as longer (1); a time said in
// its smallest unit (1 and 2); an empty box read as forever, a change not told (2); the chat not
// listening (4).

"use strict";

const { test } = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const H = require("./files-web-harness.js");

const ROOT = H.ROOT;
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, "web");
const read = (rel) => fs.readFileSync(path.join(WEB, rel), "utf8").replace(/\r\n/g, "\n");
const FX = JSON.parse(fs.readFileSync(path.join(ROOT, "scripts", "tests", "fixtures", "keep-time-v1.json"), "utf8"));

/** A small page with the real words and `rels` run on it. */
function page(...rels) {
  const doc = H.fakeDocument();
  doc.querySelectorAll = () => [];
  doc.documentElement = { setAttribute() {}, lang: "" };
  const ctx = {
    console, document: doc, addEventListener() {}, dispatchEvent() {}, CustomEvent: function () {}, navigator: { language: "en" },
    localStorage: { getItem: () => null, setItem() {}, removeItem() {} }, fetch: async () => ({ ok: false }),
  };
  ctx.window = ctx;
  vm.createContext(ctx);
  for (const rel of ["shared/i18n-en.js", "shared/i18n.js", ...rels]) vm.runInContext(read(rel), ctx, { filename: rel });
  return { ctx, doc, js: (src) => vm.runInContext(src, ctx) };
}

test("1. the shared answers: whose time counts, how a time reads, and what a change deletes", () => {
  const K = page("shared/keep-time.js").ctx.HosKeepTime;
  for (const c of FX.kept) assert.strictEqual(K.kept(c.room, c.server), c.is, JSON.stringify(c));
  for (const c of FX.said) assert.strictEqual(K.words(c.minutes), c.words, c.minutes + " minutes");
  for (const c of FX.shortens) assert.strictEqual(K.shortens(c.now, c.then), c.is, JSON.stringify(c));
  assert.strictEqual(K.kept(undefined, null), null, "not known while the server has not said");
  assert.strictEqual(K.kept(5, null), 5, "a room's own time is known all the same");
  assert.strictEqual(K.roomLine(30), "Messages here are kept for 30 minutes. Pinned ones stay.");
  assert.strictEqual(K.roomLine(0), "Messages here stay until someone deletes them.");
});

test("2. the picker: each choice, and a number that stays in its unit", () => {
  const K = page("shared/keep-time.js").ctx.HosKeepTime;
  let turned = 0;
  const p = K.picker(null, 525600, "#global: Keep messages", "keep_time.room_hint", () => { turned += 1; });
  const [number, unit] = p.el.children;
  assert.deepStrictEqual(unit.children.map((o) => o.textContent), ["as the server: one year", "minutes", "hours", "days", "forever"]);
  assert.strictEqual(unit.getAttribute("data-i18n-tip"), "keep_time.room_hint", "with its hint");
  assert.deepStrictEqual([p.value(), number.hidden], [null, true], "as the server, with no number to fill in");
  const choose = (v) => { unit.value = v; unit.dispatch("change"); };
  const type = (v) => { number.value = v; number.dispatch("input"); };
  choose("minutes");
  assert.deepStrictEqual([p.value(), number.hidden], [30, false], "a number to change from");
  type("60");
  assert.deepStrictEqual([p.value(), unit.value], [60, "minutes"], "60 minutes on the way to 600 stays minutes");
  type("");
  assert.strictEqual(p.value(), 1, "an empty box is not forever");
  type("99999999");
  assert.strictEqual(p.value(), K.MINUTES_MAX, "ten years at most");
  type("7");
  choose("days");
  assert.strictEqual(p.value(), 7 * K.DAY);
  choose("forever");
  assert.deepStrictEqual([p.value(), number.hidden], [0, true]);
  choose("server");
  assert.strictEqual(p.value(), null);
  assert.strictEqual(turned, 8, "each change is told");

  const own = K.picker(120, 525600, "", "keep_time.room_hint");
  assert.deepStrictEqual([own.el.children[0].value, own.el.children[1].value, own.value()], ["2", "hours", 120], "a room's own time as it was set");
  const server = K.picker(0, null, "", "keep_time.server_hint");
  assert.deepStrictEqual(server.el.children[1].children.map((o) => o.value), ["minutes", "hours", "days", "forever"], "the server's own time has no server to go by");
  assert.strictEqual(server.value(), 0);
});

/** A stand-in chat page: #messages with a day line and `lines` ([who, when, grouped]). */
function room(lines) {
  const p = page("chat/chat-keep-time.js");
  const E = Object.getPrototypeOf(p.doc.createElement("i"));
  // What this script asks of an element that the shared stand-in has not.
  Object.defineProperty(E, "classList", { configurable: true, get() {
    const el = this, has = () => el.className.split(/\s+/).filter(Boolean);
    return { contains: (c) => has().includes(c), remove: (c) => { el.className = has().filter((x) => x !== c).join(" "); } };
  } });
  Object.defineProperty(E, "nextElementSibling", { configurable: true, get() { const all = this.parentNode.children; return all[all.indexOf(this) + 1] || null; } });
  Object.defineProperty(E, "firstChild", { configurable: true, get() { return this.childNodes[0] || null; } });
  E.cloneNode = function () {
    const c = p.doc.createElement(this.tagName);
    c.className = this.className;
    Object.assign(c.dataset, this.dataset);
    for (const n of this.childNodes) c.appendChild(n.cloneNode ? n.cloneNode(true) : p.doc.createTextNode(n.textContent));
    return c;
  };
  const list = p.doc.createElement("div");
  p.doc.body.append(list);
  const add = (cls, words) => { const e = p.doc.createElement("div"); e.className = cls; if (words) e.textContent = words; return e; };
  const day = add("date-separator", "Yesterday");
  list.append(day, add("date-separator", "Today"));
  for (const [who, at, grouped] of lines) {
    const row = add("message" + (grouped ? " continuation" : ""));
    row.dataset.from = who;
    row.dataset.timestamp = String(at);
    const gutter = add("msg-gutter"), main = add("msg-main");
    if (!grouped) {
      gutter.append(add("identicon", "(" + who + ")"));
      const meta = add("meta"), author = add("author", who);
      author.dataset.username = who;
      meta.append(author);
      main.append(meta);
    }
    main.append(add("body", "line " + at));
    row.append(gutter, main);
    list.append(row);
  }
  p.doc.querySelectorAll = (sel) => list.querySelectorAll(sel.includes(".date-separator") ? ".date-separator" : ".message");
  p.js("var activeDmPartner = null, activeChannel = 'lounge', currentPins = [], channelList = [{ id: 'global' }, { id: 'lounge', keep_minutes: 10 }];");
  p.shown = () => list.querySelectorAll(".message").map((m) => m.textContent);
  p.days = () => list.querySelectorAll(".date-separator").map((d) => d.textContent);
  p.expired = (channel, before) => p.js("takeOffExpired")({ type: "messages_expired", channel, before });
  p.list = list;
  return p;
}

test("3. a line whose time is up leaves the room shown, and what is left still says who wrote it", () => {
  const lines = [["ann", 100], ["ann", 200, true], ["ann", 300, true], ["ben", 400], ["ann", 500], ["ann", 600, true]];
  let p = room(lines);
  assert.deepStrictEqual(p.shown()[1], "line 200", "a grouped line shows no name");
  p.expired("global", 1000);
  p.expired("", 1000);
  assert.strictEqual(p.shown().length, 6, "another room's lines, and those of rooms without a time of their own, are not these");
  p.expired("lounge", 250);
  assert.deepStrictEqual(p.shown(), ["(ann)annline 300", "(ben)benline 400", "(ann)annline 500", "line 600"], "the first one left has ann's picture and name");
  assert.deepStrictEqual(p.days(), ["Today"], "a day with nothing under it goes");
  // The name's menu is for the line it now stands on.
  p.js("var said = []; function showUserContextMenu(e, name, key, about) { said.push([name, key, about.timestamp]); }");
  p.expired("lounge", 550);
  p.list.querySelectorAll(".author")[0].click();
  assert.strictEqual(JSON.stringify(p.js("said")), JSON.stringify([["ann", "ann", 600]]));

  p = room(lines);
  p.js("currentPins = [{ original_timestamp: 200 }]");
  p.expired("lounge", 550);
  assert.deepStrictEqual(p.shown(), ["(ann)annline 200", "(ann)annline 600"], "a pinned line stays");

  p = room(lines);
  p.js("activeChannel = 'global'");
  p.expired("", 550);
  assert.strictEqual(p.shown().length, 1, "a room without a time of its own goes with the server's");
  p = room(lines);
  p.js("activeDmPartner = 'ann'");
  p.expired("lounge", 550);
  assert.strictEqual(p.shown().length, 6, "a direct message is no room of the server's");
});

test("4. every page that says a time loads its words first, and the chat hears what expired", () => {
  const before = (page, first, second) => {
    const html = read(page), a = html.indexOf(`src="${first}`), b = html.indexOf(`src="${second}`);
    assert.ok(a > 0 && b > a, page + " loads " + first + " before " + second);
  };
  before("chat/index.html", "/shared/keep-time.js", "/chat/app.js");
  assert.ok(read("chat/index.html").includes("/chat/chat-keep-time.js"));
  before("pages/privacy.html", "/shared/keep-time.js", "/shared/server-operator.js");
  before("pages/rules.html", "/shared/keep-time.js", "/shared/server-operator.js");
  before("pages/server-settings.html", "/shared/keep-time.js", "/pages/server-settings-console.js");
  assert.match(read("chat/app.js"), /case 'messages_expired': \{[^}]*takeOffExpired\(msg\)/, "the chat takes them off");
});
