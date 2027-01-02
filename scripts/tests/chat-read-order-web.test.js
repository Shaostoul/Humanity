// The visitors' chat page (/chat/read) in a real browser: the newest post on top (2026-12-25, docs/design/
// chat-access.md section 7). The operator, looking at #global there: "I feel like on this chat form it'd be
// best if new chat was top and old chat bottom."
//
// What it holds, on a computer and on a phone:
//  1. from the top down: the rooms (with "The ship" before the ship's), the pinned text, the newest post,
//     older ones, and the button for more; pressing it puts the older ones under the last, nothing shown
//     moves, and the words that this is the room's start stand at the very end;
//  2. Refresh puts what is new on top and leaves the reader at the top;
//  3. Choose a name to join in is written in the theme's colour for words on the accent (it was light on
//     orange: the page asked for a colour only the chat's own sheet has).
//
// Run: node --test scripts/tests/chat-read-order-web.test.js (in `just rig-tests`). HOS_WEB_DIR points it at
// another copy of web/. Seen red 2026-12-25, one break at a time: a new post at the bottom (1 and 2); a page of
// older ones the wrong way round, or put on top; the button over the list; no heading (1); the colour's name as it was (3). The stand-in lists alone are held by room-read-back-web.test.js 4.

"use strict";

const { test } = require("node:test");
const assert = require("node:assert");
const path = require("node:path");
const PW = require("../phone-web.js");
const { findBrowser } = require("../browser-webrtc.js");

const words = (key) => key.split(".").reduce((o, k) => o[k], require(path.join(__dirname, "..", "..", "data", "i18n", "en.json")));
const skip = findBrowser() ? false : "no Chrome or Edge on this machine";
let server, browser;
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** The page, with a server of our own words behind `fetch`: thirty posts in #global, twenty at a time. */
async function open(width) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { browserContextId } = await browser.cdp("Target.createBrowserContext", {});
  const { targetId } = await browser.cdp("Target.createTarget", { url: "about:blank", browserContextId });
  const { sessionId } = await browser.cdp("Target.attachToTarget", { targetId, flatten: true });
  await browser.cdp("Page.enable", {}, sessionId);
  await browser.cdp("Emulation.setDeviceMetricsOverride", { width, height: 800, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  const source = `(${() => {
    const post = (n) => ({ from_name: "Ann", content: "Post " + n, timestamp: 1790000000000 + n * 60000 });
    const some = (a, b) => Array.from({ length: b - a + 1 }, (_, i) => post(a + i));
    const real = window.fetch;
    window.fetch = async (url, how) => {
      const u = String(url), json = (o) => new Response(JSON.stringify(o), { headers: { "content-type": "application/json" } });
      if (u.startsWith("/api/channels")) return json({ channels: [{ id: "global", name: "global", pinned_text: "Welcome!", heading: "" }, { id: "ship", name: "ship", pinned_text: "", heading: "The ship" }] });
      if (u.startsWith("/api/messages") && u.includes("after=")) return json({ messages: some(31, 33), cursor: 33 });
      if (u.startsWith("/api/messages") && u.includes("before=")) return json({ messages: some(1, 10), cursor: 10, older: 0 });
      if (u.startsWith("/api/messages")) return json({ messages: some(11, 30), cursor: 30, older: post(11).timestamp });
      return real(url, how);
    };
  }})();`;
  await browser.cdp("Page.addScriptToEvaluateOnNewDocument", { source }, sessionId);
  await browser.cdp("Page.navigate", { url: `http://127.0.0.1:${server.address().port}/chat/read` }, sessionId);
  const run = (fn, ...args) => PW.run(browser.cdp, sessionId, fn, ...args);
  await run(async () => {
    window.until = async (is) => { for (let i = 0; i < 2400 && !is(); i++) await new Promise((r) => setTimeout(r, 50)); };
    await window.until(() => document.readyState === "complete" && document.querySelectorAll(".read-line").length === 20);
    await document.fonts.ready;
    window.lines = () => [...document.querySelectorAll(".read-line .read-words")].map((w) => w.textContent);
    // What stands on the page from the top down, each by the middle of its box; a hidden one is left out.
    window.down = () => {
      const all = { heading: ".read-heading", pinned: "#read-pinned", status: "#read-status", first: ".read-line", last: ".read-line:last-child", button: "#read-older-btn", start: "#read-older-words" };
      return Object.entries(all).map(([n, q]) => [n, document.querySelector(q)]).filter(([, e]) => e && e.offsetHeight && e.textContent.trim())
        .map(([n, e]) => [n, e.getBoundingClientRect()]).sort((a, b) => a[1].top + a[1].bottom - b[1].top - b[1].bottom).map(([n]) => n);
    };
  });
  return run;
}

test("3. the button to join is written in the colour for words on the accent", { skip }, async () => {
  const run = await open(1280);
  const d = await run(async () => {
    const button = document.getElementById("read-join"), probe = button.parentElement.appendChild(document.createElement("i"));
    probe.style.cssText = "color: var(--text-on-accent); background: var(--accent)";
    const of = (e) => [getComputedStyle(e).color, getComputedStyle(e).backgroundColor];
    return { button: of(button), asked: of(probe), plain: getComputedStyle(document.body).color };
  });
  assert.deepEqual(d.button, d.asked);
  assert.notEqual(d.button[0], d.plain, "not the page's own words' colour");
});

const newest = (from, to) => Array.from({ length: from - to + 1 }, (_, i) => "Post " + (from - i));

for (const width of [1280, 390]) {
  test(`1. the newest on top, older ones below, the room's start at the very end (${width} px)`, { skip }, async () => {
    const run = await open(width);
    const d = await run(async () => {
      const out = { lines: window.lines(), down: window.down(), heading: document.querySelector(".read-heading").textContent };
      const last = document.querySelector(".read-line:last-child"), button = document.getElementById("read-older-btn");
      button.scrollIntoView({ block: "center", behavior: "instant" });
      button.focus({ preventScroll: true });
      await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
      const was = last.getBoundingClientRect().top;
      button.click();
      await window.until(() => window.lines().length === 30);
      await new Promise((r) => setTimeout(r, 200));
      out.moved = Math.round(last.getBoundingClientRect().top - was);
      return Object.assign(out, { all: window.lines(), end: window.down(), start: document.getElementById("read-older-words").textContent });
    });
    assert.deepEqual(d.lines, newest(30, 11), "the newest first");
    assert.deepEqual(d.down, ["heading", "pinned", "first", "last", "button"]);
    assert.equal(d.heading, "The ship");
    assert.deepEqual(d.all, newest(30, 1), "the older ones below");
    assert.equal(d.moved, 0, "what was being read stays where it was");
    assert.deepEqual(d.end, ["heading", "pinned", "first", "last", "start"]);
    assert.equal(d.start, words("chat.older_start").replace("{{channel}}", "global"));
  });

  test(`2. Refresh puts what is new on top and leaves the reader there (${width} px)`, { skip }, async () => {
    const run = await open(width);
    const d = await run(async () => {
      const button = document.getElementById("read-refresh"), was = button.getBoundingClientRect().top;
      button.focus({ preventScroll: true });
      button.click();
      await window.until(() => window.lines().length === 23);
      await new Promise((r) => setTimeout(r, 200));
      return { lines: window.lines(), scrolled: scrollY, moved: Math.round(button.getBoundingClientRect().top - was) };
    });
    assert.deepEqual(d.lines, newest(33, 11));
    assert.deepEqual([d.scrolled, d.moved], [0, 0], "at the top, the button where it was");
  });
}
