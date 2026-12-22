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
/** What the switch draws for a line height of `chosen`. */
function comfort(chosen) {
  const rule = /\[data-dyslexia-font\] \* \{([^}]*)\}/.exec(css)[1];
  const value = /line-height:\s*([^!;]+)/.exec(rule)[1].trim();
  const parts = (/^max\((.*)\)$/.exec(value) || [, value])[1].split(/,\s*(?![^(]*\))/);
  return Math.max(...parts.map((p) => (p.trim() === "var(--line-height)" ? chosen : Number(p))));
}

/** Seen red (2026-12-22) with the old rule: "the page's own 1.6 becomes 1.5". */
test("BUG-623: Reading Comfort never brings lines closer than the page or the person has them", () => {
  for (const chosen of [1.0, own, 2.5]) assert.ok(comfort(chosen) >= chosen, `${chosen === own ? "the page's own" : "a person's"} ${chosen} becomes ${comfort(chosen)}`);
  assert.ok(comfort(1.0) >= 1.5, "and never under the 1.5 floor (docs/design/typography.md)");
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
        if (Number(m[1]) > comfort(own)) over.push(`${path.relative(path.join(WEB, ".."), p).replace(/\\/g, "/")}: ${m[1]}`);
      }
    }
  })(WEB);
  assert.deepStrictEqual(over, []);
});
