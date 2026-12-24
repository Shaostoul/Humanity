// EVERY STYLE NAME THE WEBSITE USES IS ONE IT HAS (BUG-624, 2026-12-22).
//
// The public key in Settings and your own fingerprint asked for `var(--font-mono)`, which no
// stylesheet defined, so a string meant to be compared letter by letter was drawn in the page's own
// face, where l, I and 1 look alike. A name nothing defines fails without a word: the browser drops
// the line, or takes the number written after the comma and leaves the theme.
"use strict";

const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const path = require("path");

const WEB = process.env.HOS_WEB_DIR || path.join(__dirname, "..", "..", "web");

/** Every style name used and every one given, over the website's own files. */
function names() {
  const used = new Map();
  const given = new Set();
  (function walk(dir) {
    for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
      const p = path.join(dir, e.name);
      if (e.isDirectory()) { if (!["app", "vendor", "node_modules"].includes(e.name)) walk(p); continue; }
      if (!/\.(css|js|html|svg)$/.test(e.name)) continue;
      const src = fs.readFileSync(p, "utf8").replace(/\/\*[\s\S]*?\*\//g, "");
      for (const m of src.matchAll(/var\(\s*(--[\w-]+)\s*[,)]/g)) used.set(m[1], (used.get(m[1]) || new Set()).add(e.name));
      // Given in a stylesheet or a style (`--x: 1`), or by a script (setProperty('--x', ..), setVar(el, '--x', ..),
      // or a table of them, `'--x': 1`).
      for (const m of src.matchAll(/(--[\w-]+)['"]?\s*:/g)) given.add(m[1]);
      for (const m of src.matchAll(/set(?:Property|Var)\([^)]*?['"`](--[\w-]+)/g)) given.add(m[1]);
    }
  })(WEB);
  return { used, given };
}

/** Seen red (2026-12-22) on the site as it was, naming three: --bg-elevated (chat-social.js), --font-mono
 *  (eleven files) and --text-primary (chat-social.js, chat-voice-rooms.js, model-view.js). */
test("BUG-624: every var(--name) on the website is a name something defines", () => {
  const { used, given } = names();
  assert.ok(used.size > 60 && given.has("--text"), "the website's styles were read");
  const missing = [...used].filter(([n]) => !given.has(n)).map(([n, files]) => `${n} (${[...files].sort().join(", ")})`).sort();
  assert.deepStrictEqual(missing, [], "names nothing defines");
});

test("the fixed-width face ends in the browser's own", () => {
  const css = fs.readFileSync(path.join(WEB, "shared", "theme.css"), "utf8");
  assert.match(css, /--font-mono: [^;]*\bmonospace;/);
});
