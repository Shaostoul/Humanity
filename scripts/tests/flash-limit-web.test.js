// The website's limit on flashes (2026-12-23): web/shared/flash-limit.js, the twin of the desktop app's
// src/media/flash_limit.rs. Pure node, no browser. Runs in `just rig-tests`.
//
// What it holds: made-up films that flash ten times a second are shown with one flash in a second when the page draws
// them itself; with never more than three, and none once it is held, when the browser drew each picture before anybody looked;
// two videos share one count; an ordinary film is not touched; a paused picture comes up by itself; its numbers are the
// desktop's; a moving picture (GIF) that flashes is told from one that does not; and every page with a video loads it.

const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const path = require("path");
const FL = require("../../web/shared/flash-limit.js");

const ROOT = path.join(__dirname, "..", "..");
const W = 128, H = 72;
const gray = (v) => [v, v, v];
const onOff = (t, times) => (t * times + 1e-6) % 1 < 0.5;

/** A picture of 128 by 72 points: `film(t, x, y)` gives a color, x and y from 0 to 1. */
function picture(film, t) {
  const out = new Uint8ClampedArray(W * H * 4);
  for (let y = 0, at = 0; y < H; y++) for (let x = 0; x < W; x++, at += 4) {
    const c = film(t, (x + 0.5) / W, (y + 0.5) / H);
    out[at] = c[0]; out[at + 1] = c[1]; out[at + 2] = c[2]; out[at + 3] = 255;
  }
  return out;
}

/** What the browser's filter makes of it. */
function filtered(rgba, shown) {
  if (shown === FL.WHOLE) return rgba;
  const out = new Uint8ClampedArray(rgba.length), k = shown.light / 256, s = shown.color / 256;
  for (let i = 0; i < rgba.length; i += 4) {
    const g = 0.2126 * rgba[i] + 0.7152 * rgba[i + 1] + 0.0722 * rgba[i + 2];
    for (let c = 0; c < 3; c++) out[i + c] = (g * (1 - s) + rgba[i + c] * s) * k;
    out[i + 3] = 255;
  }
  return out;
}

const LIGHT = Array.from({ length: 256 }, (_, i) => { const v = i / 255; return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; });

/** THE JUDGE, in blocks of its own (8 by 9 points): when at least a quarter of them came up within a tenth of a second. */
function flashes(shown, red) {
  const across = W / 8, blocks = Array.from({ length: across * (H / 9) }, () => ({ low: 0, high: 0, up: false, at: -1 })), found = [];
  for (const [t, p] of shown) {
    blocks.forEach((b, n) => {
      const x0 = (n % across) * 8, y0 = Math.floor(n / across) * 9;
      let r = 0, g = 0, bl = 0;
      for (let y = y0; y < y0 + 9; y++) for (let x = x0; x < x0 + 8; x++) {
        const i = (y * W + x) * 4;
        r += LIGHT[p[i]] / 72; g += LIGHT[p[i + 1]] / 72; bl += LIGHT[p[i + 2]] / 72;
      }
      const v = red ? (r > 0.035 && r >= 0.8 * (r + g + bl) ? 1 : 0) : 0.2126 * r + 0.7152 * g + 0.0722 * bl;
      if (b.up) {
        b.high = Math.max(b.high, v);
        if (v <= b.high - 0.1 && v < 0.8) { b.low = v; b.up = false; }
      } else {
        b.low = Math.min(b.low, v);
        if (v >= b.low + 0.1 && b.low < 0.8) { b.high = v; b.up = true; b.at = t; }
      }
    });
    if (blocks.filter((b) => b.up && b.at >= 0 && t - b.at < 0.1).length * 4 >= blocks.length) {
      found.push(t);
      blocks.forEach((b) => { if (b.up) b.at = -1; });
    }
  }
  return found;
}
const worstSecond = (times) => Math.max(0, ...times.map((t) => times.filter((u) => u >= t && u < t + 1).length));

/** The film as it came, and as it is shown by a page that asks first. */
function early(film, seconds, limit = new FL.Limit(new FL.Guard())) {
  const came = [], shown = [];
  for (let i = 0; i < seconds * 30; i++) {
    const t = i / 30, p = picture(film, t);
    came.push([t, p]);
    shown.push([t, filtered(p, limit.decide(p, t))]);
  }
  return { came, shown };
}

const FILMS = {
  "black and white": (t) => gray(onOff(t, 10) ? 255 : 0),
  "two grays": (t) => gray(onOff(t, 7.5) ? 230 : 160),
  "half of it": (t, x) => gray(x < 0.5 ? 90 : onOff(t, 10) ? 240 : 20),
  "one quarter after another": (t, x, y) => gray(Math.floor(x * 2) + Math.floor(y * 2) * 2 === Math.floor(t * 10 + 1e-6) % 4 ? 250 : 10),
  "from dim to bright": (t, x) => gray(onOff(t, 6) ? 40 + x * 200 : 0),
  // Gray for most of it, white for a moment, and black: the gray alone is no flash.
  "by way of gray": (t) => gray([0, 75, 75, 75, 75, 75, 75, 255, 255][Math.floor(t * 30 + 1e-6) % 9]),
  // It comes up slowly and goes at once, and hardly far enough to count.
  "a saw": (t) => gray(Math.round(255 * (1.055 * (0.02 + 0.115 * ((t * 3.3) % 1)) ** (1 / 2.4) - 0.055))),
};

test("a film that flashes ten times a second is held to one a second, and still plays", () => {
  for (const [name, film] of Object.entries(FILMS)) {
    const { came, shown } = early(film, 6);
    const [before, after] = [flashes(came), flashes(shown)];
    assert.ok(worstSecond(before) > 3, `${name}: the judge sees it flash, ${before}`);
    assert.ok(worstSecond(after) <= 1 && after.length >= 4, `${name}: ${worstSecond(after)} flashes in a second, ${after}`);
  }
});

test("a dark red that comes and goes is held as well, by its color", () => {
  const { came, shown } = early((t) => (onOff(t, 10) ? [150, 0, 0] : gray(30)), 6);
  assert.ok(worstSecond(flashes(came, true)) > 3 && flashes(came).length === 0, "by its red alone");
  assert.ok(worstSecond(flashes(shown, true)) <= 1, `${flashes(shown, true)}`);
});

/** The website's own way in, with a stand-in page: the browser drew each picture already, and it stood there for a
 * sixtieth of a second as the one before it was shown. */
function browser(film, seconds) {
  let now = 0;
  const timers = [], shown = [], filters = [];
  let current = null;
  const doc = {
    addEventListener() {},
    createElement: () => ({ getContext: () => ({ fillRect() {}, drawImage(v) { current = v; }, getImageData: () => ({ data: current.picture }) }) }),
  };
  const video = { tagName: "VIDEO", style: { filter: "" }, picture: null };
  const seen = () => {
    const at = (name) => { const m = new RegExp(name + "\\(([0-9.]+)\\)").exec(video.style.filter); return m ? Math.round(Number(m[1]) * 256) : 256; };
    const s = { light: at("brightness"), color: at("saturate") };
    shown.push([now, filtered(video.picture, s.light === 256 && s.color === 256 ? FL.WHOLE : s)]);
  };
  const eye = FL.after(video, { doc, clock: () => now, later: (f) => timers.push(f), guard: new FL.Guard() });
  for (let i = 0; i < seconds * 30; i++) {
    now = i / 30;
    video.picture = picture(film, now);
    seen();
    now += 1 / 60;
    eye(video);
    filters.push(video.style.filter);
    seen();
  }
  return { shown, video, filters, later: (s) => { now += s; timers.splice(0).forEach((f) => f()); } };
}

test("a video the browser draws flashes twice and then no more while it goes on", () => {
  const films = Object.assign({
    // Each flash stronger than the one before it: what is held back for one must hold back the next.
    "growing flashes": (t) => gray(onOff(t, 7.5) ? 170 + Math.min(80, t * 60) : 150),
    "black to white, all of it": (t) => gray(onOff(t, 3.5) ? 255 : 0),
    // Seldom enough that it is calm for half a second, and still too often.
    "three in two seconds": (t) => gray(onOff(t, 1.5) ? 255 : 0),
  }, FILMS);
  for (const [name, film] of Object.entries(films)) {
    const found = flashes(browser(film, 6).shown);
    assert.ok(worstSecond(found) <= 3 && found.length >= 1, `${name}: ${worstSecond(found)} flashes in a second, ${found}`);
    assert.deepStrictEqual(found.filter((t) => t > 2.5), [], `${name}: and later on`);
  }
  // A flash that was seen counts for the page's other videos, though nobody allowed it: at 0.3 s here, so none before 1.35.
  let now = 0;
  const doc = { createElement: () => ({ getContext: () => ({ drawImage(v) { doc.current = v; }, getImageData: () => ({ data: doc.current.picture }) }) }) };
  const page = { doc, clock: () => now, later() {}, guard: new FL.Guard() }, one = { style: {} }, two = { style: {} };
  const [first, second] = [FL.after(one, page), FL.after(two, page)];
  const at = (t, eye, v) => { now = t; eye({ picture: picture(() => gray(v), t) }); };
  [[0, 0], [0.1, 255], [0.2, 0], [0.3, 255]].forEach(([t, v]) => at(t, first, v));
  at(1.1, second, 0);
  at(1.2, second, 255);
  assert.strictEqual(two.style.filter, "brightness(0.328)", "the third in 1.1 seconds");
  // Red after white: each by itself, and both together no more than three.
  const both = browser((t) => (t < 2 ? gray(onOff(t, 6) ? 255 : 0) : onOff(t, 6) ? [220, 0, 0] : gray(40)), 6).shown;
  const all = [...flashes(both), ...flashes(both, true)].sort((a, b) => a - b);
  assert.ok(worstSecond(all) <= 3 && all.filter((t) => t > 3.5).length === 0, `${all}`);
});

test("it comes up again when the video was calm for a second", () => {
  const b = browser((t) => gray(t < 2 && onOff(t, 6) ? 255 : 30), 4);
  assert.strictEqual(b.video.style.filter, "");
  assert.ok(b.filters.some((f) => f === "brightness(0.328)"), `${[...new Set(b.filters)]}`);
});

test("a paused picture that waited comes up by itself", () => {
  const b = browser((t) => gray(t < 0.1 ? 255 : t < 0.2 ? 0 : 255), 0.3);
  assert.strictEqual(b.video.style.filter, "brightness(0.328)", "it is darker first");
  b.later(0.5);
  assert.notStrictEqual(b.video.style.filter, "", "and still, half a second later");
  b.later(1.2);
  assert.strictEqual(b.video.style.filter, "");
});

test("two videos of one page share one count", () => {
  const guard = new FL.Guard();
  const a = new FL.Limit(guard), b = new FL.Limit(guard), all = [[], []];
  for (let i = 0; i < 180; i++) {
    const t = i / 30;
    [a, b].forEach((limit, n) => {
      const p = picture(n ? (t, x) => gray(onOff(t, 8) && x > 0.2 ? 220 : 15) : FILMS["black and white"], t);
      all[n].push([t, filtered(p, limit.decide(p, t))]);
    });
  }
  const found = all.flatMap((s) => flashes(s));
  assert.ok(worstSecond(found) <= 1 && found.length >= 4, `${found}`);
});

test("an ordinary film is not touched", () => {
  const noise = (x, y, z) => { let n = Math.imul(x, 374761393) ^ Math.imul(y, 668265263) ^ Math.imul(z, 2147483647); n = Math.imul(n ^ (n >>> 13), 1274126177); return n >>> 24; };
  const bar = (t, x, wide, fast) => { const at = x - ((t * fast) % (1 + wide)) + wide; return at >= 0 && at < wide; };
  const films = {
    "a red bar": (t, x) => (bar(t, x, 0.125, 0.44) ? [220, 20, 20] : gray(40)),
    "a quick white bar": (t, x) => gray(bar(t, x, 0.125, 2.2) ? 235 : 40),
    "a wall that slides by": (t, x) => gray(bar(t, x, 0.5, 0.78) ? 210 : 40),
    "a red wall that slides by": (t, x) => (bar(t, x, 0.5, 0.78) ? [200, 0, 0] : gray(40)),
    "cuts": (t, x) => gray(Math.floor(t / 0.6 + 1e-6) % 2 === 0 ? 25 : 120 + x * 100),
    "a sunrise": (t, _, y) => gray((t / 5) * (155 + y * 100)),
    "a small lamp": (t, x, y) => gray(x < 1 / 3 && y < 1 / 3 && onOff(t, 5) ? 255 : 60),
    "grain": (t, x, y) => gray(90 + noise(Math.floor(x * 128), Math.floor(y * 72), Math.floor(t * 30)) / 4),
    // A sixth of the picture in all, before a dark gray.
    "narrow lights": (t, x, y) => gray(!onOff(t, 5) ? 0 : (x * 16) % 1 < 0.35 && y < 4 / 9 ? 255 : 40),
  };
  for (const [name, film] of Object.entries(films)) {
    const { came, shown } = early(film, 4);
    const touched = shown.filter((s, i) => s[1] !== came[i][1]).map((s) => s[0].toFixed(2));
    assert.deepStrictEqual(touched, [], `${name}: darker at ${touched}`);
  }
});

/** A stand-in for the browser's ImageDecoder: pictures of `film`, each shown for `lasts` seconds (0: no time asked for, and
 * the film is given the picture's number). */
const decoder = (film, many, lasts) => class {
  constructor() {
    this.tracks = { selectedTrack: { frameCount: 1 } };
    // How many there are is known once all of it is here.
    this.completed = Promise.resolve().then(() => { this.tracks.selectedTrack.frameCount = many; });
  }
  async decode({ frameIndex }) { return { image: { duration: lasts * 1e6, picture: picture(film, frameIndex * (lasts || 1)), close() {} } }; }
  close() {}
};

test("a moving picture that flashes is told from one that does not", async () => {
  const of = (film, many, lasts) => FL.judge(null, "image/gif", decoder(film, many, lasts), (image) => image.picture);
  const flashes = {
    "two pictures, dark and bright": [(t) => gray(t < 0.05 ? 0 : 255), 2, 0.1],
    "two that ask for no time, which is a tenth of a second": [(n) => gray(n === 0 ? 0 : 255), 2, 0],
    "red and gray": [(t) => (onOff(t, 5) ? [200, 0, 0] : gray(40)), 10, 0.1],
    "calm for long, and then a strobe": [(t) => gray(t < 5 ? 40 : onOff(t, 10) ? 250 : 10), 120, 0.05],
  };
  for (const [name, args] of Object.entries(flashes)) assert.deepStrictEqual(await of(...args), { moves: true, flashes: true }, name);
  const calm = {
    "a slide every two seconds": [(t) => gray(Math.floor(t / 2) % 2 ? 230 : 20), 4, 2],
    "a small thing that moves": [(t, x, y) => gray(Math.abs(x - 0.5 - 0.3 * Math.sin(t * 6)) < 0.06 && Math.abs(y - 0.5) < 0.2 ? 255 : 30), 40, 0.05],
    "a slow fade": [(t) => gray(128 + 100 * Math.sin(t * 2)), 60, 0.05],
  };
  for (const [name, args] of Object.entries(calm)) assert.deepStrictEqual(await of(...args), { moves: true, flashes: false }, name);
  assert.deepStrictEqual(await of(() => gray(255), 1, 0.1), { moves: false, flashes: false }, "a still picture");
});

/** A picture comes to a stand-in page: what becomes of it. */
async function comes(url, { type = "image/gif", film, asked = false, Decoder, forbidden = false, bytes = null } = {}) {
  const made = [], fetched = [];
  const page = {
    fetch: async (u, how) => {
      fetched.push(how.cache);
      if (forbidden) throw new TypeError("Failed to fetch");
      return { blob: async () => ({ type, arrayBuffer: async () => bytes }) };
    },
    ImageDecoder: Decoder === undefined ? decoder(film, 10, 0.1) : Decoder,
    getComputedStyle: () => ({ backgroundColor: "rgb(20, 20, 20)" }),
    document: {
      body: {},
      documentElement: { hasAttribute: () => asked },
      createElement: () => {
        let current;
        const ctx = { fillRect() {}, drawImage(p) { current = p; }, getImageData: () => ({ data: current.picture }) };
        return { getContext: () => ctx, toBlob: (done) => done("the first picture") };
      },
    },
    URL: { createObjectURL: (b) => { made.push(b); return "blob:still"; } },
    i18n: { t: (key) => JSON.parse(fs.readFileSync(path.join(ROOT, "data/i18n/en.json"), "utf8")).chat.message[key.split(".").pop()] },
  };
  const attributes = {};
  const el = { src: url, title: "Click to close it.", style: { filter: "" }, setAttribute: (k, v) => { attributes[k] = v; } };
  const going = FL.pictureCame(el, page);
  const before = el.style.filter;
  await going;
  return { el, made, fetched, before, bright: "data-flash-seen" in attributes && el.style.filter === "" };
}

test("a moving picture that flashes stands still and says why, and any other plays", async () => {
  const strobe = (t) => gray(onOff(t, 5) ? 250 : 10), calm = (t) => gray(60 + t * 20);
  const bad = await comes("/uploads/a.gif", { film: strobe });
  assert.strictEqual(bad.el.src, "blob:still");
  assert.match(bad.el.title, /flashes quickly.*Click to close it\.$/);
  assert.ok(bad.bright, "its still picture is shown in full light");
  assert.deepStrictEqual(bad.fetched, ["force-cache"], "it is not fetched from the server again");
  const good = await comes("/uploads/b.gif?t=1", { film: calm });
  assert.ok(good.el.src === "/uploads/b.gif?t=1" && good.bright && good.el.title === "Click to close it.");
  const still = await comes("/uploads/c.gif", { film: calm, asked: true });
  assert.ok(still.el.src === "blob:still" && /Reduce Motion/.test(still.el.title), "Reduce Motion stands every one still");
  const old = await comes("/uploads/d.gif", { Decoder: null });
  assert.strictEqual(old.el.src, "blob:still", "a browser that shows no single pictures");
  // There a WebP and a PNG are told by their own first bytes. Seen red (2026-12-26) with every one of them taken for a still
  // picture, as it was before: AssertionError: e.webp, + '/uploads/e.webp'.
  const piece = (name, long = 0) => [0, 0, 0, long, ...Buffer.from(name), ...new Array(long + 4).fill(0)];
  const file = (...parts) => new Uint8Array(parts.flatMap((p) => (typeof p === "string" ? [...Buffer.from(p)] : p))).buffer;
  const webp = (kind, flags) => ({ type: "image/webp", bytes: file("RIFF", [9, 0, 0, 0], "WEBP", kind, [10, 0, 0, 0], [flags, 0, 0, 0]) });
  const png = (...pieces) => ({ type: "image/png", bytes: file([137, 80, 78, 71, 13, 10, 26, 10], ...pieces) });
  for (const [name, one, moves] of [
    ["e.webp", webp("VP8X", 0x12), true],
    ["f.webp", webp("VP8X", 0x10), false],
    ["g.webp", webp("VP8 ", 0x02), false],
    ["h.png", png(piece("IHDR", 13), piece("acTL", 8), piece("IDAT", 20)), true],
    ["i.png", png(piece("IHDR", 13), piece("IDAT", 20), piece("IEND")), false],
  ]) {
    const { el } = await comes("/uploads/" + name, { Decoder: null, ...one });
    assert.strictEqual(el.src, moves ? "blob:still" : "/uploads/" + name, name);
  }
  const jpeg = await comes("/uploads/f.jpg");
  assert.deepStrictEqual([jpeg.el.src, jpeg.fetched], ["/uploads/f.jpg", []], "a photo is not looked at");
});

test("a GIF is too dark to flash until it was looked at, and another site's stays so", async () => {
  assert.strictEqual(FL.UNSEEN, 'img[src*=".gif" i]:not([data-flash-seen]) { filter: brightness(0.328); }');
  const other = await comes("https://example.org/a.gif", { forbidden: true });
  assert.ok(!other.bright && other.el.src === "https://example.org/a.gif" && /another site/.test(other.el.title), other.el.title);
  // Seen red (2026-12-26) with the GIF alone kept dark: AssertionError: nor is another site's WebP trusted.
  const webp = await comes("https://example.org/a.webp", { forbidden: true });
  assert.ok(!webp.bright && webp.el.style.filter === "brightness(0.328)" && /another site/.test(webp.el.title), "nor is another site's WebP trusted");
  const png = await comes("https://example.org/a.png", { forbidden: true });
  assert.ok(png.bright && png.el.title === "Click to close it.", "a still picture of another site is as ever");
  const mine = await comes("blob:one", { film: (t) => gray(onOff(t, 5) ? 250 : 10) });
  assert.ok(mine.before === "brightness(0.328)" && mine.el.src === "blob:still" && mine.bright, "one with no name, in a private message");
});

test("its numbers are the desktop app's", () => {
  const film = fs.readFileSync(path.join(ROOT, "src/media/flash_limit.rs"), "utf8");
  const guard = fs.readFileSync(path.join(ROOT, "src/renderer/flash_guard.rs"), "utf8");
  const of = (text, name) => { const m = new RegExp(`const ${name}: \\w+ = ([0-9._]+);`).exec(text); assert.ok(m, `${name} is there`); return Number(m[1].replace(/_/g, "")); };
  const n = FL.numbers;
  for (const name of ["ACROSS", "DOWN", "POINTS", "MOVED", "STIRRED", "TOGETHER_S", "STEP", "BRIGHT", "RED", "RED_STEP", "GLARE", "WEAK", "HOLDS_S"]) {
    assert.strictEqual(n[name], of(film, name), name);
  }
  assert.strictEqual(n.COUNTS_S, of(guard, "HOLDS_S"));
  assert.match(film, /const MANY: usize = FIELDS \* 3 \/ 4 \/ 4;/);
  assert.strictEqual(n.MANY, 27);
  const white = ((n.THIRD / 256 + 0.055) / 1.055) ** 2.4;
  assert.ok(white < n.STEP, `white at a third is ${white} over black`);
});

test("every page with a video, and the Watch page, loads it", () => {
  const pages = [];
  const walk = (dir) => fs.readdirSync(path.join(ROOT, dir), { withFileTypes: true }).forEach((e) => {
    if (e.isDirectory()) return walk(`${dir}/${e.name}`);
    if (e.name.endsWith(".html")) pages.push(`${dir}/${e.name}`);
  });
  walk("web");
  // The scripts that make videos, and the pages that load one of them or have a video of their own.
  const makers = ["video-volume.js"];
  (function find(dir) {
    fs.readdirSync(path.join(ROOT, dir), { withFileTypes: true }).forEach((e) => {
      if (e.isDirectory()) return find(`${dir}/${e.name}`);
      if (!e.name.endsWith(".js") || ["flash-limit.js", "video-poster.js", "video-volume.js", "video-dock.js"].includes(e.name)) return;
      if (/<video[ >]|createElement\(['"]video['"]\)|createImageBitmap\(blob\)/.test(fs.readFileSync(path.join(ROOT, `${dir}/${e.name}`), "utf8"))) makers.push(e.name);
    });
  })("web");
  assert.ok(makers.includes("app.js") && makers.includes("watch-app.js"), `the ones there are: ${makers}`);
  let some = 0;
  const without = [];
  for (const page of pages) {
    const text = fs.readFileSync(path.join(ROOT, page), "utf8");
    if (!/<video[ >]/.test(text) && !makers.some((m) => new RegExp(`/${m.replace(".", "\\.")}[?"]`).test(text))) continue;
    some++;
    if (!/src="\/shared\/flash-limit\.js/.test(text)) without.push(page);
  }
  assert.deepStrictEqual(without, [], "these show videos without the limit on flashes");
  assert.ok(some >= 3, `${some} pages with a video`);
});
