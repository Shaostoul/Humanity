// The web Library opens on the catalog's default document, every document opens by its own
// slug, and the address, Back and Forward follow what it shows (2026-12-20).
//
// Run: node --test scripts/tests/library-default-web.test.js
//
// The operator, 2026-12-20: "Can we have the library default to the overview instead of
// https://united-humanity.us/library#silverdale-wa", and then "it's the word from this page
// https://united-humanity.us/library#overview". With nothing named in the address the page opened
// the catalog's first document, and the catalog's first shelf is now "Where You Are", so everyone
// landed on Silverdale, Washington. Now both apps open the document the catalog names as its
// default (data/library/catalog.json `default`, carried into index.json: "overview", "HumanityOS on
// One Page"), and the first document only when the default names none. The desktop app's twin is
// `default_view` in src/gui/pages/library.rs, tested in src/gui/pages/library_tests.rs.
//
// The page scripts run as they do in the browser, in one shared global scope (node:vm), with the
// DOM, fetch and localStorage replaced by the small stand-ins of library-order-web.test.js, and
// with a history that keeps its entries: pushState adds one, replaceState changes the one you are
// on, and back() and forward() move along them, firing popstate and then hashchange as a browser
// does. HOS_WEB_DIR points the test at another copy of web/ (used to see each test red).
//
// What it proves:
//  1. A plain visit (no #) opens the manifest's default document, and the address names it,
//     replacing the visit's entry (one Back leaves the Library).
//  2. A manifest whose default names no document, or that has none, opens the first document.
//  3. Every document the shipped catalog lists (data/library/index.json) opens by its own slug: no
//     view's place hides a document of that name, as #curriculum hid "Curriculum: How Humans
//     Learn" until 2026-12-20 and #overview that day hid "HumanityOS on One Page".
//  4. What there is to learn has its own place, #what-there-is-to-learn, and its rail entry's
//     words, heading and hint by key.
//  5. Back and Forward: a document opened from the default is a new step, Back returns to the
//     default and Forward to the document; What there is to learn and the Dictionary opened from a
//     document are steps too, so Back returns to the document, as in the app's history; an address
//     with no # (Back to the first entry of an older visit) shows the default document and names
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
const SHIPPED = JSON.parse(fs.readFileSync(path.join(ROOT, "data", "library", "index.json"), "utf8"));

/** Words by key, as web/shared/i18n.js gives them: the dotted path into en.json, else the key. */
function t(key) {
  const v = key.split(".").reduce((o, k) => (o && typeof o === "object" ? o[k] : undefined), EN);
  return typeof v === "string" ? v : key;
}

/** A small catalog whose default is NOT its first document, so opening the first proves nothing. */
const MANIFEST = {
  default: "overview",
  sections: ["Learn"],
  categories: [
    { name: "Where You Are", section: "Learn", docs: [{ title: "Silverdale, Washington", file: "silverdale_wa.md", tags: [] }, { title: "Why Seasons Happen", file: "why_seasons_happen.md", tags: [] }] },
    { name: "Grow Food", section: "Learn", docs: [{ title: "Starting Seeds", file: "starting_seeds.md", tags: [] }] },
    { name: "Getting Started", section: "Learn", docs: [{ title: "HumanityOS on One Page", file: "OVERVIEW.md", tags: [] }, { title: "Curriculum: How Humans Learn", file: "curriculum.md", tags: [] }] },
  ],
};
const withDefault = (d) => Object.assign({}, MANIFEST, { default: d });
const SYLLABUS = {
  subjects: [{ id: "food", title: "Growing food", order: 1 }],
  topics: [{ id: "seeds", subject: "food", title: "Starting seeds", status: "written", summary: "Seeds want warmth.", reading: ["starting-seeds"] }],
};
const CURRICULUM = "#what-there-is-to-learn";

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

/** Boot library.html's scripts with the address at `hash`, the syllabus `syllabus` and the manifest `manifest`. */
async function bootPage(hash, syllabus, manifest = MANIFEST) {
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
  const files = { "/data/library/index.json": manifest, "/data/curriculum/syllabus.json": syllabus };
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
    i18n: { t, texts: async (_file, english) => english },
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
  // A link followed in the page: the address changed by the browser, which fires hashchange.
  ids.fireHashChange = () => fire("hashchange");
  return { ids, location, history };
}

/** What there is to learn's rail entry. */
const learnEntry = (ids) => ids["lib-rail"].querySelector("[data-curriculum]");
const LEARN = () => t("library.curriculum");
const shows = (ids, words) => ids["lib-content"].innerHTML.includes(words);
/** The document the reader shows: the stand-in fetch serves "# <file>". */
const showsDoc = (ids, file) => shows(ids, "# " + file);

test("1. a plain visit opens the catalog's default document, and one Back leaves", async () => {
  const { ids, location, history } = await bootPage("", SYLLABUS);
  assert.ok(showsDoc(ids, "OVERVIEW.md"), "HumanityOS on One Page shows: " + ids["lib-content"].innerHTML.slice(0, 160));
  assert.strictEqual(location.hash, "#overview", "the address names it");
  assert.deepStrictEqual(history.entries, ["#overview"], "the visit's entry is replaced, so one Back leaves the Library");
});

test("2. a default that names no document, or none, opens the first document", async () => {
  for (const d of ["no-such-document", undefined]) {
    const { ids, location } = await bootPage("", SYLLABUS, withDefault(d));
    assert.strictEqual(location.hash, "#silverdale-wa", "the catalog's first document, default " + d);
    assert.ok(showsDoc(ids, "silverdale_wa.md"));
  }
});

test("3. every document the shipped catalog lists opens by its own slug", async () => {
  const { ids, location } = await bootPage("", SYLLABUS, SHIPPED);
  const docs = SHIPPED.categories.flatMap((c) => c.docs);
  assert.ok(docs.length > 100, "the shipped catalog: " + docs.length + " documents");
  assert.strictEqual(SHIPPED.default, "overview", "catalog.json names its default, carried into index.json");
  for (const d of docs) {
    const slug = d.file.replace(/\.md$/i, "").replace(/_/g, "-").toLowerCase();
    location.hash = "#" + slug;
    ids.fireHashChange();
    await settle();
    assert.ok(showsDoc(ids, d.file), "#" + slug + " opens " + d.file + ": " + ids["lib-content"].innerHTML.slice(0, 120));
  }
});

test("4. What there is to learn has its own place, and its words and hint by key", async () => {
  const { ids, history } = await bootPage(CURRICULUM, SYLLABUS);
  assert.strictEqual(LEARN(), "What there is to learn", "its words are in en.json");
  assert.ok(shows(ids, "<h2 class=\"cur-title\">" + LEARN() + "</h2>"), "the heading by key");
  assert.deepStrictEqual(history.entries, [CURRICULUM]);
  const entry = learnEntry(ids);
  assert.ok(entry, "the rail has its entry");
  assert.match(entry.getAttribute("class"), /\bactive\b/, "and it is the one open");
  assert.match(ids["lib-rail"].innerHTML, new RegExp(">" + LEARN() + "<"), "its words by key");
  assert.strictEqual(entry.getAttribute("data-i18n-tip"), "library.curriculum_hint", "and its hint by key");
  assert.notStrictEqual(t("library.curriculum_hint"), "library.curriculum_hint", "the hint's words are in en.json");
  const accord = await bootPage("#curriculum", SYLLABUS);
  assert.ok(showsDoc(accord.ids, "curriculum.md"), "#curriculum is the Accord's Curriculum: How Humans Learn");
});

test("5. Back and Forward walk the default and the documents opened from it", async () => {
  const { ids, location, history } = await bootPage("", SYLLABUS);
  // A document from the rail: a new step.
  ids["lib-rail"].querySelector('[data-ci="1"]').click();
  await settle();
  assert.strictEqual(location.hash, "#starting-seeds");
  assert.deepStrictEqual(history.entries, ["#overview", "#starting-seeds"], "opening a document is a step");
  history.back();
  await settle();
  assert.strictEqual(location.hash, "#overview");
  assert.ok(showsDoc(ids, "OVERVIEW.md"), "Back returns to the default document");
  history.forward();
  await settle();
  assert.ok(showsDoc(ids, "starting_seeds.md"), "Forward to the document again");
  // What there is to learn from a document: a step too, so Back returns to the document.
  learnEntry(ids).click();
  await settle();
  assert.deepStrictEqual(history.entries, ["#overview", "#starting-seeds", CURRICULUM], "opening What there is to learn is a step");
  history.back();
  await settle();
  assert.strictEqual(location.hash, "#starting-seeds");
  assert.ok(showsDoc(ids, "starting_seeds.md"), "Back from it returns to the document");
  // The Dictionary: a step too.
  ids["lib-rail"].querySelector("[data-dict]").click();
  await settle();
  assert.deepStrictEqual(history.entries, ["#overview", "#starting-seeds", "#dictionary"], "opening the Dictionary is a step");
  history.back();
  await settle();
  assert.ok(showsDoc(ids, "starting_seeds.md"), "Back from the Dictionary returns to the document");
  // An entry with no # (an older visit's first entry): the default, named in that entry.
  history.entries.unshift("");
  history.at += 1;
  const steps = history.entries.length;
  history.go(-history.at);
  await settle();
  assert.ok(showsDoc(ids, "OVERVIEW.md"), "nothing named shows the default document");
  assert.strictEqual(location.hash, "#overview", "and the address names it");
  assert.strictEqual(history.entries.length, steps, "in that same entry: no step ahead is cut off");
  assert.strictEqual(history.at, 0);
});

// Red first, 2026-12-20. Against web/pages/library-app.js as pushed in 53997e518 (the syllabus view
// as the default, at #overview): all five failed, 1 with "HumanityOS on One Page shows: <h2
// class="cur-title">library.overview_title</h2>...", 2 with "the catalog's first document, default
// no-such-document", 3 with "#overview opens OVERVIEW.md: <h2 class="cur-title">...", 4 with "the
// heading by key" and 5 with "Back returns to the default document". And against the page as it is
// now, broken one way at a time:
//   openDefault ignoring the manifest's default: 1, "HumanityOS on One Page shows: <div
//     class="md-viewer"><pre># silverdale_wa.md", and 5, "opening a document is a step";
//   the view's place 'overview': 3, "#overview opens OVERVIEW.md", with 4 and 5;
//   the view's place 'curriculum', as before 53997e518: 3, "#curriculum opens curriculum.md", with
//     4 and 5;
//   openDoc making a step of one Back or Forward reached (as before): 5, "in that same entry: no
//     step ahead is cut off";
//   the rail entry's words inline again: 4, "its words by key".
