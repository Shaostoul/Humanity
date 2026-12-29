// The text pinned at the top of a room, on the website (2026-12-24, docs/design/chat-channels.md
// section 8; web/chat/pinned-text.js, the twin of src/gui/pages/chat/pinned_text.rs). The
// operator, 2026-12-24: "We should also make sure all channels have the perfect pinned message
// that defaults shown at the top of the channel. The channel messages appear south of the pinned
// message originating from the bottom of the page next the text entry box."
//
// What it holds:
//  1. the room's own text is at the top, whole, without a press; a default channel's text that is
//     still ours is in the reader's language, an admin's own words are as they wrote them;
//  2. in a room without a text its newest pinned message stands there with who wrote it, and how
//     many more there are, one press away; nothing in a room with neither;
//  3. a press folds it to one line, another opens it, kept in this browser until the text changes;
//  4. words are text, never markup, and a web address is a link;
//  5. the visitors' read-only view shows it too, and the chat draws it when the channel list comes;
//  6. a short conversation stands at the bottom, next to the box you type in.
//
// Seen red 2026-12-24, one break of web/ at a time: ours never looked up by its key, "ours, in
// Chinese"; the oldest pinned message in place of the newest (2); the fold kept without the words'
// fingerprint, "new words are shown whole"; addresses left as words (4); app.js not drawing it with
// the channel list, "drawn when a room opens and when the channel list comes"; the empty room's rule
// taken out, "no rule for #messages::before".
//
// Run: node --test scripts/tests/pinned-text-web.test.js (in `just rig-tests`). HOS_WEB_DIR points
// it at another copy of web/ (used to see it red).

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
const json = (rel) => JSON.parse(fs.readFileSync(path.join(ROOT, rel), "utf8"));
const EN = json("data/i18n/en.json");
const ZH = json("data/i18n/zh.json");
const word = (dict, key) => key.split(".").reduce((o, k) => (o ? o[k] : undefined), dict);
const bare = (s) => s.replace(/\[\[([^\]|]*)(?:\|[^\]]*)?\]\]/g, "$1");
const OURS = bare(word(EN, "chat.room_text.global"));

/** The strip's script on a small page, with the real words. `lang`: the reader's language. */
async function page(lang) {
  const doc = H.fakeDocument();
  const box = doc.createElement("section");
  box.setAttribute("id", "room-pinned");
  doc.body.append(box);
  // The stand-in keeps no classList toggle, so the page's own word for it.
  box.classList = { on: new Set(), toggle(c, v) { if (v) this.on.add(c); else this.on.delete(c); }, contains(c) { return this.on.has(c); } };
  const kept = new Map();
  const ctx = {
    console, document: doc, CustomEvent: function () {}, addEventListener() {}, dispatchEvent() {},
    localStorage: { getItem: (k) => (kept.has(k) ? kept.get(k) : null), setItem: (k, v) => kept.set(k, String(v)), removeItem: (k) => kept.delete(k) },
    fetch: async (url) => ({ ok: true, json: async () => (String(url).includes("zh") ? ZH : EN) }),
    URL, TextEncoder, navigator: { language: "en" },
  };
  ctx.window = ctx;
  vm.createContext(ctx);
  for (const rel of ["shared/i18n-en.js", "shared/i18n.js", "shared/message-links.js", "chat/pinned-text.js"]) {
    vm.runInContext(read(rel), ctx, { filename: rel });
  }
  // The page's own markup is marked in another language by i18n.js; this page has none.
  doc.querySelectorAll = () => [];
  doc.documentElement = { setAttribute() {}, lang: "" };
  if (lang) await ctx.i18n.load(lang);
  let opened = 0;
  const draw = (ch, pins) => ctx.HosPinnedText.draw(box, ch, pins || [], () => { opened += 1; });
  const find = (cls) => box.querySelector("." + cls);
  return { ctx, box, kept, draw, find, opened: () => opened, words: () => (find("room-pinned-words") || { textContent: "" }).textContent };
}

const pin = (from, content, at) => ({ from_name: from, content, original_timestamp: at, pinned_by: "Mod" });

test("1. a room's own text is at the top, whole; ours in the reader's language, an admin's as written", async () => {
  const p = await page();
  p.draw({ id: "global", pinned_text: OURS });
  assert.strictEqual(p.box.hidden, false);
  assert.strictEqual(p.words(), OURS, "the whole text, without a press");
  assert.ok(!p.box.classList.contains("folded"));
  const zh = await page("zh");
  zh.draw({ id: "global", pinned_text: OURS });
  assert.strictEqual(zh.words(), bare(word(ZH, "chat.room_text.global")), "ours, in Chinese");
  zh.draw({ id: "global", pinned_text: "Our own words." });
  assert.strictEqual(zh.words(), "Our own words.", "an admin's, as written");
  zh.draw({ id: "garden", pinned_text: OURS });
  assert.strictEqual(zh.words(), OURS, "our words in another room are that room's own");
});

test("2. without a text the newest pinned message stands there, the others one press away", async () => {
  const p = await page();
  p.draw({ id: "ship", pinned_text: "" }, [pin("Ann", "older", 1), pin("Ben", "newer", 2), pin("Cy", "newest", 3)]);
  assert.strictEqual(p.words(), "newest");
  assert.strictEqual(p.find("room-pinned-by").textContent, word(EN, "chat.pinned_text.by").replace("{{name}}", "Cy"));
  const more = p.find("room-pinned-more");
  assert.strictEqual(more.textContent, word(EN, "chat.pinned_text.more.other").replace("{{n}}", "2"));
  more.click();
  assert.strictEqual(p.opened(), 1, "it opens the pinned messages");
  p.draw({ id: "ship", pinned_text: "The ship's room." }, [pin("Ann", "older", 1)]);
  assert.strictEqual(p.words(), "The ship's room.", "the room's own text comes first");
  assert.strictEqual(p.find("room-pinned-by"), null, "and is from nobody");
  assert.strictEqual(p.find("room-pinned-more").textContent, word(EN, "chat.pinned_text.more.one").replace("{{n}}", "1"));
  for (const [ch, pins] of [[{ id: "ship", pinned_text: "" }, []], [null, [pin("Ann", "x", 1)]]]) {
    p.draw(ch, pins);
    assert.ok(p.box.hidden && p.box.textContent === "", "nothing pinned, or no room open: nothing shown");
  }
});

test("3. a press folds it to one line, another opens it, and new words are shown whole", async () => {
  const p = await page();
  const ship = { id: "ship", pinned_text: "First.\nSecond." };
  p.draw(ship, [pin("Ann", "x", 1)]);
  const fold = () => p.find("room-pinned-fold");
  assert.strictEqual(fold().getAttribute("aria-expanded"), "true");
  assert.strictEqual(fold().getAttribute("data-tip-desc"), word(EN, "chat.pinned_text.fold_hint"), "with its hint");
  fold().click();
  assert.ok(p.box.classList.contains("folded") && fold().getAttribute("aria-expanded") === "false");
  assert.strictEqual(p.find("room-pinned-more"), null, "one line, nothing else");
  p.draw(ship);
  assert.ok(p.box.classList.contains("folded"), "kept: drawn again it is folded still");
  p.draw({ id: "ring-1", pinned_text: ship.pinned_text });
  assert.ok(!p.box.classList.contains("folded"), "for this room only");
  p.draw({ id: "ship", pinned_text: "First.\nA new second." });
  assert.ok(!p.box.classList.contains("folded"), "new words are shown whole");
  p.draw(ship);
  p.find("room-pinned-words").click();
  assert.ok(!p.box.classList.contains("folded"), "the folded line opens it too");
  assert.deepStrictEqual(JSON.parse(p.kept.get("humanity_pinned_folded")), {}, "and nothing is kept once it is open");
});

test("4. words are text, never markup, and a web address is a link", async () => {
  const p = await page();
  // The stand-in throws when anything is set as markup.
  p.draw({ id: "ship", pinned_text: '<img src=x onerror="alert(1)"> plans at https://example.org/plans or [the site](https://example.org/x)' });
  assert.ok(p.words().startsWith('<img src=x onerror="alert(1)"> plans at https://example.org/plans or the site (example.org)'), p.words());
  assert.deepStrictEqual(p.box.querySelectorAll("a").map((a) => a.href), ["https://example.org/plans", "https://example.org/x"]);
  assert.ok(p.box.querySelectorAll("a").every((a) => a.rel === "noopener" && a.target === "_blank"));
});

test("5. every page that shows a room shows it: the chat and the visitors' read-only view", () => {
  const index = read("chat/index.html");
  const strip = index.indexOf('id="room-pinned"');
  assert.ok(index.indexOf('id="channel-header"') < strip && strip < index.indexOf('<div id="messages"'), "under the room's name, above its messages");
  assert.ok(index.indexOf('src="/shared/message-links.js') < index.indexOf('src="/chat/pinned-text.js') && index.indexOf('src="/chat/pinned-text.js') < index.indexOf('src="/chat/chat-messages.js'), "loaded before the script that draws it");
  const app = read("chat/app.js");
  const header = app.slice(app.indexOf("function updateChannelHeader()"), app.indexOf("function updateRulesBanner()"));
  assert.ok(header.includes("renderPinnedText()"), "drawn when a room opens and when the channel list comes");
  const visitors = read("chat/read.html");
  assert.ok(visitors.indexOf('id="read-tabs"') < visitors.indexOf('id="read-pinned"') && visitors.indexOf('id="read-pinned"') < visitors.indexOf('id="read-status"') && visitors.indexOf('id="read-status"') < visitors.indexOf('id="read-list"'), "above the posts, and what the page has to say too");
  assert.ok(visitors.indexOf('src="/chat/pinned-text.js') > 0 && visitors.indexOf('src="/chat/pinned-text.js') < visitors.indexOf('src="/chat/read.js'));
});

test("6. a short conversation stands at the bottom, next to the box", () => {
  const css = read("chat/layout.css").replace(/\/\*[\s\S]*?\*\//g, "");
  const rule = (sel) => { const i = css.indexOf("\n" + sel + " {"); assert.ok(i >= 0, "no rule for " + sel); return css.slice(i, css.indexOf("}", i)); };
  assert.match(rule("#messages"), /display: flex;[\s\S]*flex-direction: column;/);
  assert.match(rule("#messages::before"), /margin-top: auto;/, "the empty room is above the first line, so a long list still scrolls to its top");
  assert.match(rule("#messages > *"), /flex-shrink: 0;/, "and no line is squeezed");
  assert.match(rule(".room-pinned-words"), /max-height: 33vh;[\s\S]*overflow-y: auto;/, "a long text scrolls in a third of the room");
});
