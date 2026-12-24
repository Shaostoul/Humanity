// READING COMFORT ONLY EVER OPENS LINES OUT (BUG-623, 2026-12-22).
//
// The website's switch forced a line height of 1.5, under the page's own 1.6 and under a person's own
// choice of up to 2.5, so the switch meant to open the text up closed it. Checked in a browser too, at
// 1.6 and at 2.5 (docs/BUGS.md, BUG-623).
"use strict";

const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const path = require("path");

const WEB = path.join(__dirname, "..", "..", "web");
const css = fs.readFileSync(process.env.THEME_CSS || path.join(WEB, "shared", "theme.css"), "utf8");
const own = Number(/^\s*--line-height:\s*([\d.]+);/m.exec(css)[1]);
const settings = fs.readFileSync(path.join(WEB, "shared", "settings.js"), "utf8");
/** The least of a value the switch asks for (settings.js readingComfort: never less than the person's own). */
const least = (name) => Number(new RegExp("COMFORT = \\{[^}]*text_" + name + ": ([\\d.]+)").exec(settings)[1]);
/** The line height drawn once lines are `room` further apart. */
function drawn(room) {
  const rule = /\[data-text-lines\] body [^{]*\{([^}]*)\}/.exec(css)[1];
  const [, floor] = /line-height:\s*max\(([\d.]+), calc\(var\(--line-height\) \* var\(--line-room\)\)\)/.exec(rule);
  return Math.max(Number(floor), own * (1 + room));
}
const comfort = drawn(least("lines"));

/** Seen red (2026-12-22) with the old rule: "the page's own 1.6 becomes 1.5". */
test("BUG-623: Reading Comfort never brings lines closer than the page or the person has them", () => {
  assert.ok(comfort >= own, `the page's own ${own} becomes ${comfort}`);
  for (const room of [0, 0.05, 0.5, 1]) assert.ok(drawn(room) >= own, `lines ${room} further apart are drawn at ${drawn(room)}`);
  assert.match(settings, /Math\.max\(COMFORT\[key\], now\[key\] \|\| 0\)/, "a person's own room is kept when it is more");
  assert.ok(comfort >= 1.5, "and never under the 1.5 floor (docs/design/typography.md)");
  assert.ok(least("letters") >= 0.12, "0.12 em between letters (WCAG 2.2, 1.4.12)");
});

/** Seen red (2026-12-22) before that place was brought down: "web/chat/chat-onboarding.js: 1.8". */
test("no part of the site asks by itself for more than the switch gives", () => {
  const over = [];
  (function walk(dir) {
    for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
      const p = path.join(dir, e.name);
      if (e.isDirectory()) { if (!["app", "vendor", "node_modules"].includes(e.name)) walk(p); continue; }
      if (!/\.(css|js|html)$/.test(e.name)) continue;
      for (const m of fs.readFileSync(p, "utf8").matchAll(/line-height:\s*([\d.]+)(?![\d.]*(?:px|em|rem|%))/g)) {
        if (Number(m[1]) > comfort) over.push(`${path.relative(path.join(WEB, ".."), p).replace(/\\/g, "/")}: ${m[1]}`);
      }
    }
  })(WEB);
  assert.deepStrictEqual(over, []);
});
