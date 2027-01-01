// The website's Maps page zooms from the galaxy to the street without a frame throwing
// (2026-12-20, BUG-589, GitHub #52).
//
// Run: node --test scripts/tests/maps-zoom-web.test.js
//
// A browser's canvas refuses some arguments by THROWING: a gradient colour stop outside 0..1, a
// negative radius. A throw inside the page's render() stops that frame, the map goes blank and
// web/shared/shell.js shows its "Something went wrong" note. In #52 the Sun's glare put its last
// stop at 1.0000000000000002 on about one canvas height in 25 at any one zoom step (a third of
// heights at one step or another), so scrolling in past "6 AU/px" blanked the map for some
// window sizes and not others.
//
// This boots the real web/pages/maps-app.js in a sandbox whose canvas checks every argument the
// way a browser does, and walks the mouse wheel's own steps from the galaxy to the street:
//  1. at the 402 px canvas that blanked at 6.1 AU/px, with the real Sun and belts loaded
//     (data/star_systems/sol.json and the belts file, read from the repo);
//  2. at every other whole-pixel canvas height from 200 to 1400 px through the solar-system
//     steps, where the glare is drawn (the page before the fix threw at 387 of the 1201 whole-pixel
//     heights from 200 to 1400, each at one step or a few, so the sweep takes 600 heights rather
//     than a few round numbers; eighths of a pixel found the same in 75 s);
//  3. on a short, wide canvas (a phone on its side), where the glare can come out no wider than
//     the Sun's disc.
// Seen red: see the record at the end of this file.

'use strict';

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('fs');
const path = require('path');
const vm = require('vm');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');

/** A DOMException-like error with the name a browser gives it. */
function domError(name, message) {
  const e = new Error(message);
  e.name = name;
  return e;
}

/**
 * A stand-in for anything the page touches that this test does not care about: every property
 * is another stand-in, calling or constructing one gives one, and as a number it is 0.
 */
function anything() {
  const kept = new Map();
  const target = function () {};
  return new Proxy(target, {
    get(_t, key) {
      if (key === Symbol.toPrimitive) return (hint) => (hint === 'number' ? 0 : '');
      if (key === 'then') return undefined; // never mistaken for a promise
      if (!kept.has(key)) kept.set(key, anything());
      return kept.get(key);
    },
    set(_t, key, value) { kept.set(key, value); return true; },
    apply() { return anything(); },
    construct() { return anything(); },
  });
}

/** A 2D context that checks its arguments as a browser's does, and draws nothing. */
function strictContext(log) {
  const finite = (name, args) => {
    for (const a of args) {
      if (typeof a === 'number' && !Number.isFinite(a)) {
        throw new TypeError(`Failed to execute '${name}' on 'CanvasRenderingContext2D': The provided double value is non-finite.`);
      }
    }
  };
  const gradient = () => ({
    addColorStop(offset, colour) {
      if (!Number.isFinite(offset)) {
        throw new TypeError("Failed to execute 'addColorStop' on 'CanvasGradient': The provided double value is non-finite.");
      }
      if (offset < 0 || offset > 1) {
        throw domError('IndexSizeError', `Failed to execute 'addColorStop' on 'CanvasGradient': The provided value (${offset}) is outside the range (0.0, 1.0).`);
      }
      log.stops++;
      void colour;
    },
  });
  const own = {
    createRadialGradient(...a) {
      finite('createRadialGradient', a);
      if (a[2] < 0 || a[5] < 0) throw domError('IndexSizeError', `Failed to execute 'createRadialGradient' on 'CanvasRenderingContext2D': The ${a[2] < 0 ? 'r0' : 'r1'} provided is less than 0.`);
      return gradient();
    },
    createLinearGradient(...a) { finite('createLinearGradient', a); return gradient(); },
    createConicGradient(...a) { finite('createConicGradient', a); return gradient(); },
    arc(x, y, r) {
      if (r < 0) throw domError('IndexSizeError', `Failed to execute 'arc' on 'CanvasRenderingContext2D': The radius provided (${r}) is negative.`);
    },
    ellipse(x, y, rx, ry) {
      if (rx < 0 || ry < 0) throw domError('IndexSizeError', `Failed to execute 'ellipse' on 'CanvasRenderingContext2D': The ${rx < 0 ? 'major' : 'minor'}-axis radius provided (${rx < 0 ? rx : ry}) is negative.`);
    },
    measureText(text) { return { width: String(text).length * 6, actualBoundingBoxAscent: 8, actualBoundingBoxDescent: 2 }; },
    getImageData(x, y, w, h) { return { data: new Uint8ClampedArray(Math.max(1, w * h * 4)), width: w, height: h }; },
    createImageData(w, h) { return { data: new Uint8ClampedArray(Math.max(1, w * h * 4)), width: w, height: h }; },
    isPointInPath() { return false; },
    getLineDash() { return []; },
  };
  const props = {};
  return new Proxy(own, {
    get(t, key) {
      if (key in t) return t[key];
      if (key in props) return props[key];
      return () => {}; // fillRect, moveTo, save, restore, setTransform, drawImage, ...
    },
    set(_t, key, value) { props[key] = value; return true; },
  });
}

/** Serve fetch() from the repo: /data/... from data/, everything else from web/. */
function repoFetch(withData) {
  return (url) => {
    if (!withData) return new Promise(() => {}); // never arrives: the page draws its built-in bodies
    const clean = String(url).split('?')[0];
    const file = clean.startsWith('/data/') ? path.join(ROOT, clean) : path.join(WEB, clean);
    if (!fs.existsSync(file)) return Promise.resolve({ ok: false, status: 404, json: async () => null, text: async () => '' });
    const body = fs.readFileSync(file);
    return Promise.resolve({
      ok: true,
      status: 200,
      json: async () => JSON.parse(body.toString('utf8')),
      text: async () => body.toString('utf8'),
      arrayBuffer: async () => body.buffer.slice(body.byteOffset, body.byteOffset + body.byteLength),
    });
  };
}

/** Boot the Maps page on a canvas of the given size; returns the sandbox. */
async function bootMaps({ width, height, withData }) {
  const log = { stops: 0 };
  const size = { width, height };
  const ctx2d = strictContext(log);
  const listeners = {};
  const canvas = {
    width: 0,
    height: 0,
    style: {},
    classList: { add() {}, remove() {}, toggle() {}, contains() { return false; } },
    getContext: () => ctx2d,
    getBoundingClientRect: () => ({ left: 0, top: 0, right: size.width, bottom: size.height, width: size.width, height: size.height }),
    addEventListener(type, fn) { (listeners[type] = listeners[type] || []).push(fn); },
    removeEventListener() {},
  };
  const elements = new Map();
  const document = anything();
  document.getElementById = (id) => {
    if (id === 'map-canvas') return canvas;
    if (!elements.has(id)) elements.set(id, anything());
    return elements.get(id);
  };
  document.documentElement = anything();
  const sandbox = {
    console,
    Math, Date, JSON, Map, Set, WeakMap, Promise, Array, Object, Number, String, Boolean, Symbol, Error, TypeError, RangeError,
    Float32Array, Float64Array, Uint8Array, Uint8ClampedArray, Int32Array, Uint32Array, Uint16Array, Int16Array, ArrayBuffer, DataView,
    parseFloat, parseInt, isFinite, isNaN, encodeURIComponent, decodeURIComponent,
    document,
    performance: { now: () => 0 },
    devicePixelRatio: 1,
    innerWidth: width,
    innerHeight: height + 200,
    location: { hostname: 'united-humanity.us', pathname: '/maps', search: '', hash: '', href: 'https://united-humanity.us/maps' },
    localStorage: { getItem: () => null, setItem() {}, removeItem() {} },
    sessionStorage: { getItem: () => null, setItem() {}, removeItem() {} },
    navigator: { userAgent: 'node', language: 'en' },
    matchMedia: () => ({ matches: false, addEventListener() {}, removeEventListener() {}, addListener() {} }),
    getComputedStyle: () => ({ getPropertyValue: () => '' }),
    requestAnimationFrame: () => 0,
    cancelAnimationFrame() {},
    setTimeout: () => 0,
    clearTimeout() {},
    setInterval: () => 0,
    clearInterval() {},
    addEventListener() {},
    removeEventListener() {},
    fetch: repoFetch(withData),
    Image: function () { return anything(); },
    ResizeObserver: function () { return { observe() {}, disconnect() {} }; },
    IntersectionObserver: function () { return { observe() {}, disconnect() {} }; },
    CustomEvent: function () { return anything(); },
    i18n: { t: (k) => k },
    crypto: globalThis.crypto, // safe-markup.js makes its handler ids with getRandomValues
  };
  sandbox.window = sandbox;
  sandbox.self = sandbox;
  sandbox.globalThis = sandbox;
  vm.createContext(sandbox);
  // The shared scripts maps.html loads that the drawing reads (the click handlers, the Sun's glare and
  // the orbits, the name placer), then the page itself.
  for (const rel of ['shared/safe-markup.js', 'shared/sol-orbits.js', 'shared/label-placer.js', 'shared/home-needle.js', 'shared/fleet-voyage.js', 'pages/maps-app.js']) {
    const file = path.join(WEB, rel);
    vm.runInContext(fs.readFileSync(file, 'utf8'), sandbox, { filename: file });
  }
  // Let the data fetches (if any) settle: a few turns of the promise queue.
  for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r));
  const api = vm.runInContext('({ state, render, resize, autoFocusOnZoom, systemView: (a) => renderSystem3D(ctx, a), wheel: null, get W() { return W; }, get H() { return H; } })', sandbox);
  Object.assign(api.state, { zoomLevel: 0, focusStar: null }); // it opens on the solar system since 2026-12-21; these walk in from the galaxy
  api.wheel = (listeners.wheel || [])[0];
  api.size = size;
  api.log = log;
  assert.ok(api.wheel, 'maps-app.js listens for the mouse wheel on the map');
  return api;
}

/** One wheel notch in, at the centre of the map, the way a mouse sends it. */
function notchIn(page) {
  page.wheel({ deltaY: -100, clientX: page.size.width / 2, clientY: page.size.height / 2, preventDefault() {} });
}

/** A frame at the zoom the page is at; returns the error it threw, if any. */
function frame(page, t) {
  try { page.render(t); return null; } catch (e) { return e; }
}

/** The solar-system view alone, as render() draws it at full strength; returns its error, if any. */
function systemFrame(page) {
  try { page.systemView(1); return null; } catch (e) { return e; }
}

/** The page's own scale words for a zoom level (its "~6.1 AU/px" readout). */
function scaleWords(z) {
  if (z >= 8 && z < 16) return `~${(40 / Math.pow(1.4, z - 8)).toFixed(1)} AU/px`;
  return `zoom ${z.toFixed(1)}`;
}

test('at the 402 px canvas that blanked, every wheel notch from the galaxy to the street draws, with the real Sun and belts', async () => {
  const page = await bootMaps({ width: 1024, height: 402, withData: true });
  page.resize();
  assert.equal(page.H, 402, 'the page reads its canvas height');
  const failures = [];
  let t = 1000;
  for (let notch = 0; notch < 80 && page.state.zoomLevel < 60; notch++) {
    notchIn(page);
    const err = frame(page, (t += 16));
    if (err) failures.push(`${scaleWords(page.state.zoomLevel)}: ${err.name}: ${err.message}`);
  }
  assert.equal(page.state.zoomLevel, 60, 'the wheel reaches the street');
  assert.ok(page.log.stops > 0, 'the glare and the other gradients were drawn');
  assert.deepEqual(failures, [], 'a frame threw while zooming in');
});

// The solar-system view alone (render() draws it between the stars and the globe): test 1 runs the
// whole frame, and the whole frame at every height took 18 s.
test('at 600 canvas heights from 200 to 1400 px, the solar-system notches draw without a throw', async () => {
  const page = await bootMaps({ width: 1024, height: 600, withData: false });
  // The wheel's notches between the solar system's first and last (zoom 8 to 18), exactly as the
  // wheel adds them up from the galaxy (0.8 a notch, so the same rounding).
  const zooms = [];
  for (let z = 0, n = 0; n < 80 && z < 18; n++) { z = Math.max(0, Math.min(60, z + 0.8)); if (z >= 8 && z < 18) zooms.push(z); }
  const failures = [];
  for (let tall = 200; tall <= 1400 && failures.length < 5; tall += 2) {
    page.size.height = tall;
    page.resize();
    for (const z of zooms) {
      page.state.zoomLevel = z;
      page.state.focusPlanet = null;
      page.autoFocusOnZoom(); // the wheel's own step: the Sun's system once past the stars
      page.state.focusPlanet = null;
      const err = systemFrame(page);
      if (err) { failures.push(`${page.size.height} px tall at ${scaleWords(z)}: ${err.name}: ${err.message}`); break; }
    }
  }
  assert.deepEqual(failures, [], 'a frame threw at some canvas height');
});

test('on a short, wide canvas zoomed all the way into the solar system, the Sun draws without a throw', async () => {
  const page = await bootMaps({ width: 900, height: 240, withData: false });
  page.resize();
  const failures = [];
  let t = 1000;
  for (let notch = 0; notch < 40; notch++) {
    notchIn(page);
    const err = frame(page, (t += 16));
    if (err) { failures.push(`${scaleWords(page.state.zoomLevel)}: ${err.name}: ${err.message}`); break; }
  }
  assert.deepEqual(failures, [], 'a frame threw on the short canvas');
});

// SEEN RED 2026-12-20, against web/pages/maps-app.js as it was (HOS_WEB_DIR at a copy of it): all
// three failed with the error the browser threw.
//  1: "~6.1 AU/px: IndexSizeError: Failed to execute 'addColorStop' on 'CanvasGradient': The
//     provided value (1.0000000000000002) is outside the range (0.0, 1.0).", then the same at
//     ~4.6 AU/px and further in: the "6 AU/px" of #52, reproduced in the browser on a 402 px canvas.
//  2: "200 px tall at ~17.8 AU/px: IndexSizeError: ... (1.0000000000000002) ...", then 202 px at
//     ~23.3 AU/px, and on.
//  3: "~17.8 AU/px: IndexSizeError: ... (1.0000000000000002) ...".
