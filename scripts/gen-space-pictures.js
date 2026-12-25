#!/usr/bin/env node
// The planets and the sky of the pages drawn in space (the Roadmap: docs/design/roadmap-flight.md), from
// their recipes in data/gui/worlds.json to data/gui/pictures/<picture>.webp, which the desktop and the
// website both show. Drawn here once rather than by each program as it runs: no page waits for them.
//
//   node scripts/gen-space-pictures.js            every picture
//   node scripts/gen-space-pictures.js world_ocean  one of them
//
// Needs ffmpeg on the PATH (for WebP); nothing else. Run it after changing a recipe, and commit both.
"use strict";

const fs = require("fs");
const os = require("os");
const path = require("path");
const { execFileSync } = require("child_process");
const png = require("./lib/png.js");

const ROOT = path.join(__dirname, "..");
const FOLDER = path.join(ROOT, "data", "gui", "pictures");
const BOOK = JSON.parse(fs.readFileSync(path.join(ROOT, "data", "gui", "worlds.json"), "utf8"));

// Smooth noise: layers of a random grid, each twice as fine and half as strong as the one before.
const part = (x) => x - Math.floor(x);
const grid = (x, y, z) => part(Math.sin(x * 127.1 + y * 311.7 + z * 74.7) * 43758.5453);
const ease = (t) => t * t * (3 - 2 * t);
const mix = (a, b, t) => a + (b - a) * t;
const clamp = (x, a, b) => Math.max(a, Math.min(b, x));
const step = (a, b, x) => ease(clamp((x - a) / (b - a), 0, 1));
function noise(x, y, z) {
  const i = Math.floor(x), j = Math.floor(y), k = Math.floor(z);
  const u = ease(x - i), v = ease(y - j), w = ease(z - k);
  const side = (k1) => mix(mix(grid(i, j, k1), grid(i + 1, j, k1), u), mix(grid(i, j + 1, k1), grid(i + 1, j + 1, k1), u), v);
  return mix(side(k), side(k + 1), w);
}
function layers(x, y, z, count) {
  let sum = 0, strength = 0.5, all = 0;
  for (let n = 0; n < count; n++) {
    sum += strength * noise(x, y, z);
    all += strength;
    strength *= 0.5;
    x = x * 2.03 + 7.1; y = y * 2.03 + 3.3; z = z * 2.03 + 1.7;
  }
  return sum / all;
}
const rgb = (hex) => [1, 3, 5].map((i) => parseInt(hex.substr(i, 2), 16));

/** `over` laid on `under`, each [r, g, b, a] with a from 0 to 1. */
function lay(under, over) {
  const a = over[3] + under[3] * (1 - over[3]);
  if (a <= 0) return [0, 0, 0, 0];
  return [0, 1, 2].map((k) => (over[k] * over[3] + under[k] * under[3] * (1 - over[3])) / a).concat(a);
}

/** The planet's face at (a, b), its middle 0 and its edge 1 away: sea, land, clouds, the lights of its
    towns on the night side, and the air round its edge. The light comes from the upper left. */
function face(w, a, b) {
  const c = Math.sqrt(Math.max(0, 1 - a * a - b * b));
  const s = w.seed;
  const height = layers(a * 1.7 + s, b * 1.7 + s * 0.7, c * 1.7, 7);
  const land = step(0.5, 0.53, height), high = step(0.53, 0.74, height);
  const cloud = step(0.54, 0.72, layers(a * 2.6 - s, b * 4.6 + height, c * 2.6, 6)) * 0.8;
  const facing = a * -0.52 + b * -0.5 + c * 0.69;
  const day = step(-0.08, 0.35, facing) * (0.35 + 0.75 * clamp(facing, 0, 1));
  const shine = (1 - land) * Math.pow(clamp(facing, 0, 1), 18) * 0.55;
  const rim = Math.pow(1 - c, 2.6) * (0.25 + 0.95 * step(-0.35, 0.5, facing));
  const [sea, low, top, air] = [w.sea, w.low, w.high, w.air].map(rgb);
  const town = (1 - step(-0.05, 0.2, facing)) * land * (grid(Math.floor(a * 29), Math.floor(b * 29), s) > 0.88 ? 1 : 0);
  const lamp = [230, 165, 70];
  const colour = [0, 1, 2].map((k) => {
    const ground = mix(sea[k], mix(low[k], top[k], high), land);
    return clamp(mix(ground, 240, cloud) * day + shine * 255 + air[k] * rim + town * lamp[k], 0, 255);
  });
  return colour.concat(1);
}

/** The ring at (a, b): thirteen fine bands on a tilt, or nothing there. */
function ring(a, b) {
  const [cos, sin] = [Math.cos(0.32), Math.sin(0.32)];
  const x = a * cos - b * sin, y = a * sin + b * cos;
  const k = Math.hypot(x, y / 0.27), band = Math.floor((k - 1.3) / 0.05);
  if (band < 0 || band > 12) return null;
  const edge = Math.abs(((k - 1.3) / 0.05) % 1 - 0.5);
  if (edge > 0.36) return null;
  return { front: y > 0, colour: rgb(band % 3 ? "#e8cfa4" : "#b98f62").concat(0.25 + 0.55 * grid(band, 3, 1)) };
}

/** How far (a, b) is from an ellipse round (0, y) with the half axes `wide` and `tall`, near its line. */
function fromEllipse(a, b, y, wide, tall) {
  const x = a / wide, z = (b - y) / tall, k = Math.hypot(x, z);
  const steep = Math.hypot(x / wide, z / tall) / Math.max(k, 1e-6);
  return Math.abs(k - 1) / Math.max(steep, 1e-6);
}

/** The lines of a globe not filled in: six rounds and four from pole to pole, each with a glow. */
const LINES = [-0.8, -0.5, -0.17, 0.17, 0.5, 0.8].map((y) => { const w = Math.sqrt(1 - y * y); return [y, w, w * 0.2, 0.65]; })
  .concat([0.15, 0.5, 0.8, 1].map((w) => [0, w, 1, w === 1 ? 1 : 0.6]));
function cage(a, b, colour) {
  if (Math.hypot(a, b) > 1.45) return null;
  let line = 0, glow = 0;
  for (const [y, wide, tall, strong] of LINES) {
    const far = fromEllipse(a, b, y, wide, tall);
    if (far < 0.014) line = Math.max(line, strong);
    glow += strong * 0.11 * Math.exp(-((far / 0.055) ** 2));
  }
  const round = 0.22 * (1 - clamp((Math.hypot(a, b) - 0.9) / 0.55, 0, 1));
  return colour.concat(clamp(Math.max(line, Math.min(glow, 0.4) + round), 0, 1));
}

/** The orbit where a half finished world is worked on, on a tilt, dashed, with three ships on its near side. */
const ORBIT = (() => {
  const table = [0];
  for (let n = 1; n <= 720; n++) { const t = ((n - 0.5) / 720) * 2 * Math.PI; table.push(table[n - 1] + Math.hypot(1.42 * Math.sin(t), 0.36 * Math.cos(t)) * (Math.PI / 360)); }
  return table;
})();
const SHIP = [[0.19, 0], [-0.12, -0.08], [-0.06, 0], [-0.12, 0.08]];
function inside(points, x, y) {
  let hit = false;
  points.forEach(([ax, ay], i) => {
    const [bx, by] = points[(i + 1) % points.length];
    if ((ay > y) !== (by > y) && x < ((bx - ax) * (y - ay)) / (by - ay) + ax) hit = !hit;
  });
  return hit;
}
function works(a, b, colour) {
  const [cos, sin] = [Math.cos(0.22), Math.sin(0.22)];
  const x = a * cos - b * sin, y = a * sin + b * cos;
  for (const at of [0.5, 1.4, 2.5]) {
    const [sx, sy] = [Math.cos(at) * 1.42, Math.sin(at) * 0.36];
    if (inside(SHIP, x - sx, y - sy)) return { front: true, colour: [232, 238, 246, 1] };
    if (Math.hypot(x - sx + 0.16, y - sy) < 0.045) return { front: true, colour: colour.concat(1) };
  }
  const far = fromEllipse(x, y, 0, 1.42, 0.36);
  const turn = Math.atan2(y / 0.36, x / 1.42), along = ORBIT[Math.round((((turn / (2 * Math.PI)) % 1) + 1) % 1 * 720)];
  const solid = along % 0.36 < 0.255 ? 1 : 0;
  const strong = Math.max(far < 0.029 ? solid : 0, 0.3 * Math.exp(-((far / 0.075) ** 2)));
  return strong > 0.01 ? { front: y > 0, colour: colour.concat(strong) } : null;
}

/** A world half finished: its lower half alive, the rest still lines, and the works round it. */
function halfWorld(w) {
  const amber = rgb(BOOK.works);
  return draw((a, b) => {
    const at = works(a, b, amber), far = Math.hypot(a, b);
    let c = [0, 0, 0, 0];
    if (at && !at.front) c = lay(c, at.colour);
    if (far <= 1) c = lay(c, [5, 8, 16, 0.72]);
    c = lay(c, cage(a, b, amber) || [0, 0, 0, 0]);
    const cut = (layers(a * 5 + w.seed, b * 5, 2, 3) - 0.5) * 0.22;
    if (far <= 1 && b >= cut) c = lay(c, b < cut + 0.035 ? [255, 190, 90, 1] : face(w, a, b));
    if (at && at.front) c = lay(c, at.colour);
    return c;
  });
}

/** A planet, with its ring where it has one, in the glow of its own air. */
function world(w) {
  const glow = rgb(w.air);
  return draw((a, b) => {
    const far = Math.hypot(a, b), band = w.ring ? ring(a, b) : null;
    let c = glow.concat(0.47 * (1 - clamp((far - 0.9) / 0.55, 0, 1)));
    if (band && !band.front) c = lay(c, band.colour);
    if (far <= 1) c = lay(c, face(w, a, b));
    return band && band.front ? lay(c, band.colour) : c;
  });
}

/** A picture of `BOOK.size` pixels a side, each the middle of nine looks at `colour`(a, b). */
function draw(colour) {
  const size = BOOK.size, r = BOOK.radius, rgba = new Uint8Array(size * size * 4), fine = 3;
  for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) {
    const sum = [0, 0, 0, 0];
    for (let j = 0; j < fine; j++) for (let i = 0; i < fine; i++) {
      const c = colour((x + (i + 0.5) / fine - size / 2) / r, (y + (j + 0.5) / fine - size / 2) / r);
      for (let k = 0; k < 3; k++) sum[k] += c[k] * c[3];
      sum[3] += c[3];
    }
    const at = (y * size + x) * 4;
    for (let k = 0; k < 3; k++) rgba[at + k] = sum[3] > 0 ? Math.round(sum[k] / sum[3]) : 0;
    rgba[at + 3] = Math.round((sum[3] / (fine * fine)) * 255);
  }
  return { width: size, height: size, rgba };
}

/** Two colours of gas and lanes of dust; the stars are drawn by the pages, sharp at any size. */
function sky() {
  const width = 960, height = 540, rgba = new Uint8Array(width * height * 4);
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
    const u = (x / width) * 4.2, v = (y / width) * 4.2;
    const bend = layers(u * 1.2 + 9, v * 1.2, 3, 3);
    const dust = step(0.35, 0.7, layers(u * 2.2, v * 2.2 + bend * 2, 8, 4));
    const red = step(0.44, 0.8, layers(u + bend * 1.6, v + bend * 1.6, 1, 5)) * 0.62 * dust;
    const blue = step(0.45, 0.8, layers(u * 0.9 + bend * 2 + 20, v * 0.9 - bend, 5, 5)) * 0.6 * dust;
    // A step of noise under one shade hides the bands a dark, slow gradient would show.
    const grain = grid(x, y, 2) - 0.5;
    [6 + red * 150 + blue * 20, 7 + red * 38 + blue * 92, 14 + red * 120 + blue * 150, 255].forEach((c, k) => {
      rgba[(y * width + x) * 4 + k] = k === 3 ? 255 : clamp(Math.round(c + grain), 0, 255);
    });
  }
  return { width, height, rgba };
}

function save(name, picture) {
  const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "space-pictures-"));
  try {
    const from = path.join(scratch, name + ".png"), to = path.join(FOLDER, name + ".webp");
    fs.writeFileSync(from, png.encode(picture));
    execFileSync("ffmpeg", ["-v", "error", "-y", "-i", from, "-c:v", "libwebp", "-quality", "90", "-compression_level", "6", "-pix_fmt", "yuva420p", "-map_metadata", "-1", to]);
    console.log(`${name}.webp ${Math.round(fs.statSync(to).size / 1024)} KB`);
  } finally {
    fs.rmSync(scratch, { recursive: true, force: true });
  }
}

const only = process.argv[2];
for (const w of BOOK.worlds) {
  if (!only || only === w.picture) save(w.picture, world(w));
  if (w.half && (!only || only === w.picture + "_half")) save(w.picture + "_half", halfWorld(w));
}
if (!only || only === BOOK.cage) save(BOOK.cage, draw((a, b) => cage(a, b, [255, 255, 255]) || [255, 255, 255, 0]));
if (!only || only === BOOK.sky.picture) save(BOOK.sky.picture, sky());
