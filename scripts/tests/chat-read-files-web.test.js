// The visitors' chat page (/chat/read) shows a file by its name and a picture when it is pressed, never its
// address, and has a way in for whoever already has an account (the first-hour walk of 2027-01-01,
// docs/design/first-hour-2027-01.md points 9 and 12). The newest posts in #global explained with pictures how to
// get into the game, and a visitor read "/uploads/1798674003859_e9d9667b..._pasted-image.png".
//
// Run: node --test scripts/tests/chat-read-files-web.test.js (in `just rig-tests`). HOS_WEB_DIR points it at
// another copy of web/. Seen red 2027-01-01 on the page before: the address in place of the name.

"use strict";

const { test } = require("node:test");
const assert = require("node:assert");
const path = require("node:path");
const PW = require("../phone-web.js");
const { findBrowser } = require("../browser-webrtc.js");

const EN = require(path.join(__dirname, "..", "..", "data", "i18n", "en.json"));
const skip = findBrowser() ? false : "no Chrome or Edge on this machine";
let server, browser;
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

test("a visitor sees files by their names, and the way to an account they have", { skip, timeout: 300000 }, async () => {
  server = await PW.serve();
  browser = await PW.openBrowser();
  const { targetId } = await browser.cdp("Target.createTarget", { url: "about:blank" });
  const { sessionId } = await browser.cdp("Target.attachToTarget", { targetId, flatten: true });
  await browser.cdp("Page.enable", {}, sessionId);
  await browser.cdp("Emulation.setDeviceMetricsOverride", { width: 412, height: 915, deviceScaleFactor: 1, mobile: true }, sessionId);
  const source = `(${() => {
    const real = window.fetch;
    window.fetch = async (url, how) => {
      const u = String(url), json = (o) => new Response(JSON.stringify(o), { headers: { "content-type": "application/json" } });
      if (u.startsWith("/api/channels")) return json({ channels: [{ id: "global", name: "global" }] });
      if (u.startsWith("/api/messages")) return json({ cursor: 2, older: 0, messages: [
        { from_name: "Ann", timestamp: 1, content: "/uploads/1798674003859_e9d9667bd7bb14ff3d25cc02d9c89014_pasted-image.png" },
        { from_name: "Ann", timestamp: 2, content: "See /uploads/1798674003859_plan.pdf and press Game." }] });
      return real(url, how);
    };
  }})();`;
  await browser.cdp("Page.addScriptToEvaluateOnNewDocument", { source }, sessionId);
  await browser.cdp("Page.navigate", { url: `http://127.0.0.1:${server.address().port}/chat/read` }, sessionId);
  const run = (fn) => PW.run(browser.cdp, sessionId, fn);
  const rows = await run(async () => {
    for (let i = 0; i < 2400 && document.querySelectorAll(".read-line").length < 2; i++) await new Promise((r) => setTimeout(r, 50));
    return [...document.querySelectorAll(".read-line .read-words")].map((w) => w.textContent);
  });
  assert.deepStrictEqual(rows, ["See plan.pdf and press Game.", EN.chat_read.picture.replace("{{name}}", "pasted-image.png")]);
  const shown = await run(() => {
    document.querySelector(".read-words button").click();
    const img = document.querySelector(".read-words img");
    return [new URL(img.src).pathname, img.alt, document.querySelector(".read-words a").getAttribute("href"), document.getElementById("read-back").getAttribute("href")];
  });
  assert.deepStrictEqual(shown, ["/uploads/1798674003859_e9d9667bd7bb14ff3d25cc02d9c89014_pasted-image.png", "pasted-image.png", "/uploads/1798674003859_plan.pdf", "/chat#restore"]);
});
