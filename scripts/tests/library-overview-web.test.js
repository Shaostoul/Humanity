// The web Library opens on its Overview, and its address, Back and Forward follow what it shows
// (2026-12-20).
//
// Run: node --test scripts/tests/library-overview-web.test.js
//
// The operator, 2026-12-20: "Can we have the library default to the overview instead of
// https://united-humanity.us/library#silverdale-wa". With nothing named in the address the page
// opened the catalog's first document, and the catalog's first shelf is now "Where You Are", so
// everyone landed on Silverdale, Washington. The Overview is the Library's map of itself: what
// there is to learn (data/curriculum/syllabus.json), subject by subject, and how much of it is
// written. Both apps now open on it when the address names nothing, and on the first document only
// when the syllabus is empty. The desktop app's twin is `default_view` in
// src/gui/pages/library.rs, tested in src/gui/pages/library_tests.rs.
//
// The page scripts run as they do in the browser, in one shared global scope (node:vm), with the
// DOM, fetch and localStorage replaced by the small stand-ins of library-order-web.test.js, and
// with a history that keeps its entries: pushState adds one, replaceState changes the one you are
// on, and back() and forward() move along them, firing popstate and then hashchange as a browser
// does. HOS_WEB_DIR points the test at another copy of web/ (used to see each test red).
//
// What it proves:
//  1. A plain visit (no #) opens the Overview, its heading and its rail entry by key, and the
//     address reads /library#overview, replacing the visit's entry (one Back leaves the Library).
//  2. With an empty syllabus a plain visit opens the catalog's first document instead.
//  3. A link with a #slug still opens its document, and #overview opens the Overview.
//  4. Back and Forward: a document opened from the Overview is a new step, Back returns to the
//     Overview and Forward to the document; the Overview opened from a document is a step too, so
//     Back from it returns to the document; so is the Dictionary, as in the app's history; an
//     address with no # (Back to the first entry of an older visit) shows the Overview and names
//     it in that same entry, cutting off no step ahead.
//
// Each was seen failing first: the record is at the end of this file.

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const ROOT = path.join(__dirname, "..", "..");
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, "web");
const EN = JSON.parse(fs.readFileSync(path.join(ROOT, "data", "i18n", "en.json"), "utf8"));

/** Words by key, as web/shared/i18n.js gives them: the dotted path into en.json, else the key. */
function t(key) {
  const v = key.split(".").reduce((o, k) => (o && typeof o === "object" ? o[k] : undefined), EN);
  return typeof v === "string" ? v : key;
}

const MANIFEST = {
  sections: ["Learn"],
  categories: [
    { name: "Where You Are", section: "Learn", docs: [{ title: "Silverdale, Washington", file: "silverdale_wa.md", tags: [] }, { title: "Why Seasons Happen", file: "why_seasons_happen.md", tags: [] }] },
    { name: "Grow Food", section: "Learn", docs: [{ title: "Starting Seeds", file: "starting_seeds.md", tags: [] }] },
  ],
};
const SYLLABUS = {
  subjects: [{ id: "food", title: "Growing food", order: 1 }],
  topics: [{ id: "seeds", subject: "food", title: "Starting seeds", status: "written", summary: "Seeds want warmth.", reading: ["starting-seeds"] }],
};
const EMPTY = { subjects: [], topics: [] };

// ── The DOM stand-ins (as library-order-web.test.js) ─────────────────────

function parseTags(html, doc) {
  const out = [];
  const re = /<([a-z]+)\b([^>]*)>/gi;
  let m;
  while ((m = re.exec(html))) {
    const attrs = {};
    const ar = /([a-zA-Z0-9-]+)(?:="([^"]*)")?/g; // data-i18n-tip has digits
    let a;
    while ((a = ar.exec(m[2]))) attrs[a[1]] = a[2] === undefined ? "" : a[2];
    out.push(makeEl(doc, attrs));
  }
  return out;
}

function matches(el, sel) {
  const attr = sel.match(/^\[([a-z0-9-]+)(?:="([^"]*)")?\]$/i);
  if (attr) return attr[2] === undefined ? attr[1] in el.attrs : el.attrs[attr[1]] === attr[2];
  if (sel.startsWith(".")) {
    const have = (el.attrs.class || "").split(/\s+/);
    return sel.slice(1).split(".").every((c) => have.includes(c));
  }
  return false;
}

function makeEl(doc, attrs) {
  return {
    attrs: attrs || {},
    listeners: {},
    kids: [],
    html: "",
    hidden: false,
    style: { display: "", top: "", setProperty() {} },
    classList: { add() {}, remove() {}, toggle() {}, contains: () => false },
    offsetParent: null,
    offsetHeight: 0,
    get innerHTML() { return this.html; },
    set innerHTML(v) { this.html = String(v); this.kids = parseTags(this.html, doc); },
    querySelectorAll(sel) { return this.kids.filter((k) => matches(k, sel)); },
    querySelector(sel) { return this.querySelectorAll(sel)[0] || null; },
    contains(x) { return x === this || this.kids.includes(x); },
    addEventListener(type, fn) { (this.listeners[type] = this.listeners[type] || []).push(fn); },
    getAttribute(n) { return n in this.attrs ? this.attrs[n] : null; },
    setAttribute(n, v) { this.attrs[n] = String(v); },
    getBoundingClientRect: () => ({ top: 0, bottom: 0, left: 0, right: 0, width: 0, height: 0 }),
    focus() { doc.activeElement = this; },
    blur() {},
    select() {},
    scrollIntoView() {},
    click() { (this.listeners.click || []).forEach((f) => f({ preventDefault() {} })); },
  };
}

const settle = async () => { for (let i = 0; i < 10; i++) await new Promise((r) => setImmediate(r)); };

/** The fragment of a URL handed to pushState or replaceState: '#x' keeps it, a path drops it. */
function hashOf(url) {
  const s = String(url);
  const at = s.indexOf("#");
  return at < 0 ? "" : s.slice(at);
}

/** Boot library.html's scripts with the address at `hash` and the syllabus `syllabus`. */
async function bootPage(hash, syllabus) {
  const doc = { activeElement: null, listeners: {} };
  const ids = {};
  for (const id of ["lib-rail", "lib-rail-wrap", "lib-content", "lib-tags", "lib-search", "lib-results"]) ids[id] = makeEl(doc, { id });
  doc.activeElement = makeEl(doc, {});
  Object.assign(doc, {
    documentElement: { style: { setProperty() {} } },
    getElementById: (id) => ids[id] || null,
    querySelector: () => null,
    querySelectorAll: () => [],
    addEventListener(type, fn) { (this.listeners[type] = this.listeners[type] || []).push(fn); },
  });
  const files = { "/data/library/index.json": MANIFEST, "/data/curriculum/syllabus.json": syllabus };
  const winListeners = {};
  const fire = (type) => (winListeners[type] || []).forEach((f) => f({}));
  const location = { hash, search: "", pathname: "/library" };
  const history = {
    entries: [hash],
    at: 0,
    pushState(_s, _t, url) { this.entries = this.entries.slice(0, this.at + 1); this.entries.push(hashOf(url)); this.at++; location.hash = hashOf(url); },
    replaceState(_s, _t, url) { this.entries[this.at] = hashOf(url); location.hash = hashOf(url); },
    go(step) {
      const to = this.at + step;
      if (to < 0 || to >= this.entries.length) return;
      const before = location.hash;
      this.at = to;
      location.hash = this.entries[to];
      fire("popstate");
      if (location.hash !== before) fire("hashchange");
    },
    back() { this.go(-1); },
    forward() { this.go(1); },
  };
  const ctx = {
    document: doc,
    localStorage: { getItem: () => null, setItem() {}, removeItem() {} },
    location,
    history,
    i18n: { t },
    console: { log() {}, warn() {}, error() {} },
    setTimeout: (f) => setTimeout(f, 0),
    scrollY: 0,
    innerHeight: 800,
    addEventListener(type, fn) { (winListeners[type] = winListeners[type] || []).push(fn); },
    dispatchEvent() {},
    Event: function Event(type) { this.type = type; },
    scrollTo() {},
    getComputedStyle: () => ({ position: "static", getPropertyValue: () => "" }),
    fetch: async (url) => {
      const u = String(url);
      if (u in files) return { ok: true, json: async () => JSON.parse(JSON.stringify(files[u])) };
      if (u.startsWith("/data/library/")) return { ok: true, text: async () => "# " + decodeURIComponent(u.slice(14)) + "\n\nSome words." };
      return { ok: false, status: 404 };
    },
  };
  ctx.window = ctx;
  vm.createContext(ctx);
  for (const f of ["library-order.js", "library-app.js"]) vm.runInContext(fs.readFileSync(path.join(WEB, "pages", f), "utf8"), ctx, { filename: f });
  (doc.listeners.DOMContentLoaded || []).forEach((f) => f());
  await settle();
  return { ids, location, history };
}

/** The Overview's rail entry. */
function overviewEntry(ids) {
  return ids["lib-rail"].querySelector("[data-overview]");
}
const OVERVIEW_HEADING = () => t("library.overview_title");
const shows = (ids, words) => ids["lib-content"].innerHTML.includes(words);

test("1. a plain visit opens the Overview, its address is /library#overview, and one Back leaves", async () => {
  const { ids, location, history } = await bootPage("", SYLLABUS);
  assert.notStrictEqual(t("library.overview_title"), "library.overview_title", "the heading's words are in en.json");
  assert.ok(shows(ids, OVERVIEW_HEADING()), "the Overview's heading shows: " + ids["lib-content"].innerHTML.slice(0, 160));
  assert.strictEqual(location.hash, "#overview", "the address names the Overview");
  assert.deepStrictEqual(history.entries, ["#overview"], "the visit's entry is replaced, so one Back leaves the Library");
  const entry = overviewEntry(ids);
  assert.ok(entry, "the rail has the Overview's entry");
  assert.match(entry.getAttribute("class"), /\bactive\b/, "and it is the one open");
  assert.match(ids["lib-rail"].innerHTML, new RegExp(">" + t("library.overview") + "<"), "its words by key");
  assert.strictEqual(entry.getAttribute("data-i18n-tip"), "library.overview_hint", "and its hint by key");
  assert.notStrictEqual(t("library.overview_hint"), "library.overview_hint", "the hint's words are in en.json");
});

test("2. with an empty syllabus a plain visit opens the first document instead", async () => {
  const { ids, location } = await bootPage("", EMPTY);
  assert.strictEqual(location.hash, "#silverdale-wa", "the catalog's first document");
  assert.ok(shows(ids, "silverdale_wa.md"), "and it shows");
});

test("3. a link with a #slug still opens its document, and #overview the Overview", async () => {
  const seeds = await bootPage("#starting-seeds", SYLLABUS);
  assert.strictEqual(seeds.location.hash, "#starting-seeds");
  assert.ok(shows(seeds.ids, "starting_seeds.md"), "the document the link names");
  assert.doesNotMatch(overviewEntry(seeds.ids).getAttribute("class"), /\bactive\b/, "not the Overview");
  const over = await bootPage("#overview", SYLLABUS);
  assert.ok(shows(over.ids, OVERVIEW_HEADING()), "#overview opens the Overview");
  assert.deepStrictEqual(over.history.entries, ["#overview"]);
});

test("4. Back and Forward walk the Overview and the documents opened from it", async () => {
  const { ids, location, history } = await bootPage("", SYLLABUS);
  // A document from the rail: a new step.
  ids["lib-rail"].querySelector('[data-ci="1"]').click();
  await settle();
  assert.strictEqual(location.hash, "#starting-seeds");
  assert.deepStrictEqual(history.entries, ["#overview", "#starting-seeds"], "opening a document is a step");
  history.back();
  await settle();
  assert.strictEqual(location.hash, "#overview");
  assert.ok(shows(ids, OVERVIEW_HEADING()), "Back returns to the Overview");
  history.forward();
  await settle();
  assert.ok(shows(ids, "starting_seeds.md"), "Forward to the document again");
  // The Overview from a document: a step too, so Back returns to the document.
  overviewEntry(ids).click();
  await settle();
  assert.deepStrictEqual(history.entries, ["#overview", "#starting-seeds", "#overview"], "opening the Overview is a step");
  assert.ok(shows(ids, OVERVIEW_HEADING()));
  history.back();
  await settle();
  assert.strictEqual(location.hash, "#starting-seeds");
  assert.ok(shows(ids, "starting_seeds.md"), "Back from the Overview returns to the document");
  // The Dictionary: a step too.
  ids["lib-rail"].querySelector("[data-dict]").click();
  await settle();
  assert.deepStrictEqual(history.entries, ["#overview", "#starting-seeds", "#dictionary"], "opening the Dictionary is a step");
  history.back();
  await settle();
  assert.ok(shows(ids, "starting_seeds.md"), "Back from the Dictionary returns to the document");
  // An entry with no # (an older visit's first entry): the Overview, named in that entry.
  history.entries.unshift("");
  history.at += 1;
  const steps = history.entries.length;
  history.go(-history.at);
  await settle();
  assert.ok(shows(ids, OVERVIEW_HEADING()), "nothing named shows the Overview");
  assert.strictEqual(location.hash, "#overview", "and the address names it");
  assert.strictEqual(history.entries.length, steps, "in that same entry: no step ahead is cut off");
  assert.strictEqual(history.at, 0);
});

// Red first, 2026-12-20. Against web/ as it was on main (the first document by default, the
// Overview named "What there is to learn" at #curriculum, opened by replacing the entry you were on):
//   1: "the Overview's heading shows: <div class="md-viewer"><pre># silverdale_wa.md...";
//   3: "TypeError: Cannot read properties of null (reading 'getAttribute')" (no Overview entry);
//   4: "opening a document is a step", '#silverdale-wa' where '#overview' was wanted.
// And against the new page broken one way at a time:
//   openDefault ignoring the syllabus: 1 and 4 as above;
//   openDefault opening the Overview whatever the syllabus: 2, "the catalog's first document",
//     '#overview' where '#silverdale-wa' was wanted;
//   openOverview replacing the entry (the old way): 4, "opening the Overview is a step";
//   placeInAddress pushing on a Back or Forward too: 4, "in that same entry: no step ahead is cut off";
//   openDictionary leaving the address alone: 4, "opening the Dictionary is a step", '#overview'
//     where '#dictionary' was wanted.
