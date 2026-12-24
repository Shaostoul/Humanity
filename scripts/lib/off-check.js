// THE ON/OFF CHECK (2026-12-23; the vantage field `off_probe` in scripts/probe-sweep.js). Does a
// feature of the light really show in the picture, or is it only switched on? The view is
// photographed as it is and again with the feature off, and the pixels that changed the way that
// feature must change them are counted: without lamp shadows the floor behind a chair gets lighter,
// without bounced light a ceiling gets darker.
//
//   "off_probe": {
//     "off": { "local_shadows": "0" },      what turns it off (showcase pins; afterwards each goes back
//                                           to what the vantage pins, or to its release value)
//     "without": "lighter",                 what the picture does without it: lighter or darker
//     "min_frac": 0.02,                     at least this share of the box does so
//     "box": [0, 0.4, 1, 1],                where to look, shares of the window (all of it, left out)
//     "max_other_frac": 0.01                at most this share does the opposite (not checked, left out)
//   }
//
// Pin the vantage's `exposure` when the game has one: eyes that adapt would hide part of a change.
// Pure functions over decoded images; tested in scripts/tests/off-check.test.js.

"use strict";

const fs = require("fs");
const PNG = require("./png.js");
const { STICKY_PIN_RESETS } = require("./showcase-pins.js");

/** A pixel changed when its brightness moved by more than this many of 255, in a solid patch (at
 * least SOLID of its 3 x 3 neighbours moved the same way): anti-aliasing's flicker is neither. */
const THRESHOLD = 6;
const SOLID = 6;

const brightness = (img, i) => 0.2126 * img.rgba[i * 4] + 0.7152 * img.rgba[i * 4 + 1] + 0.0722 * img.rgba[i * 4 + 2];

/** The shares of `box` that got lighter and darker from `on` to `off`. */
function change(on, off, box = [0, 0, 1, 1], threshold = THRESHOLD, solid = SOLID) {
  if (on.width !== off.width || on.height !== off.height) {
    throw new Error(`the two captures differ in size: ${on.width}x${on.height} and ${off.width}x${off.height}`);
  }
  const { width: w, height: h } = on;
  const way = new Int8Array(w * h);
  for (let i = 0; i < w * h; i++) {
    const d = brightness(off, i) - brightness(on, i);
    way[i] = d > threshold ? 1 : d < -threshold ? -1 : 0;
  }
  const [x0, y0, x1, y1] = [Math.floor(box[0] * w), Math.floor(box[1] * h), Math.ceil(box[2] * w), Math.ceil(box[3] * h)];
  let lighter = 0;
  let darker = 0;
  for (let y = y0; y < y1; y++) {
    for (let x = x0; x < x1; x++) {
      const s = way[y * w + x];
      if (!s) continue;
      let n = 0;
      for (let yy = Math.max(0, y - 1); yy <= Math.min(h - 1, y + 1); yy++) {
        for (let xx = Math.max(0, x - 1); xx <= Math.min(w - 1, x + 1); xx++) if (way[yy * w + xx] === s) n++;
      }
      if (n < solid) continue;
      if (s > 0) lighter++;
      else darker++;
    }
  }
  const px = Math.max(1, (x1 - x0) * (y1 - y0));
  return { lighter: lighter / px, darker: darker / px };
}

/** The request that puts back what `off` changed: the vantage's own pins, or the pins' release values. */
const back = (o, own = {}) => Object.fromEntries(Object.keys(o.off).map((k) => [k, own[k] ?? STICKY_PIN_RESETS[k]]));

/** What is wrong with a vantage's `off_probe`, or null. */
function misconfigured(o) {
  if (!o || typeof o.off !== "object" || !Object.keys(o.off).length) return "off_probe needs `off`, a showcase request";
  const stuck = Object.keys(o.off).filter((k) => STICKY_PIN_RESETS[k] === undefined);
  if (stuck.length) return `off_probe.off: ${stuck.join(", ")} has no release value in scripts/lib/showcase-pins.js, so it would stay off`;
  if (o.without !== "lighter" && o.without !== "darker") return `off_probe.without is ${JSON.stringify(o.without)}; it must be "lighter" or "darker"`;
  if (!(o.min_frac > 0 && o.min_frac <= 1)) return "off_probe.min_frac must be above 0 and at most 1: at 0 the check cannot fail";
  const b = o.box ?? [0, 0, 1, 1];
  if (!(Array.isArray(b) && b.length === 4 && b.every((v) => v >= 0 && v <= 1) && b[0] < b[2] && b[1] < b[3])) return "off_probe.box must be [left, top, right, bottom], shares of the window";
  return null;
}

/** The verdict from the two pictures. */
function judge(on, off, o) {
  const bad = misconfigured(o);
  if (bad) return { ok: false, misconfigured: true, failures: [bad], notes: [], change: null };
  const c = change(on, off, o.box);
  const other = o.without === "lighter" ? "darker" : "lighter";
  const pct = (v) => `${(v * 100).toFixed(2)}%`;
  const what = Object.entries(o.off).map(([k, v]) => `${k} ${v}`).join(", ");
  const failures = [];
  if (c[o.without] < o.min_frac) failures.push(`with ${what} only ${pct(c[o.without])} of the box is ${o.without} (at least ${pct(o.min_frac)} wanted): it does not show here`);
  if (o.max_other_frac !== undefined && c[other] > o.max_other_frac) failures.push(`with ${what} ${pct(c[other])} of the box is ${other} (at most ${pct(o.max_other_frac)}): something else changed too`);
  return { ok: failures.length === 0, misconfigured: false, failures, notes: [`with ${what}: ${pct(c.lighter)} of the box lighter, ${pct(c.darker)} darker`], change: c };
}

const judgeFiles = (onPath, offPath, o) => judge(PNG.decode(fs.readFileSync(onPath)), PNG.decode(fs.readFileSync(offPath)), o);

const summarize = (v) => (v.ok ? `ok (${v.notes.join("; ")})` : `FAILED: ${v.failures.join(" | ")}`);

module.exports = { back, change, misconfigured, judge, judgeFiles, summarize };
