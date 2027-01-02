// The Market Directory on the website (pages/market.html, Life's Market): the line above the list
// counts what the list can show, and an empty list says so in plain words (BUG-600, GitHub #53).
//
// Run: node --test scripts/tests/market-directory-web.test.js   (in `just rig-tests`)
//
// Found on united-humanity.us on 2026-12-20: the directory said "1 offering from 2 providers" beside
// "No offerings here yet. Publish yours with scripts/import-offerings.mjs
// (docs/admin/market-importer.md)". The line counted the newest revision of everything (a withdrawn
// or expired offering, a provider with nothing on offer) while the list shows only what is on offer
// now; and the empty list told every visitor about an admin's command line. People publish from the
// desktop app's Market (its Publish form, src/gui/pages/market_publish.rs); the website has no form.
//
// market-app.js runs as it does in the browser, in one scope (node:vm), after the real words
// (i18n-en.js, i18n.js), with the directory's elements as stand-ins; the test fills DIRECTORY as a
// fetch would and draws it with renderDirectory. HOS_WEB_DIR points it at another copy of web/.
//
// What it proves:
//  1. A withdrawn offering, an expired one and a provider with nothing on offer are not counted:
//     one offering on offer from one provider reads "1 offering from 1 provider".
//  2. With nothing on offer the line says nothing and the list says "No offerings here yet", and
//     where people publish (the desktop app's Market), with no script or doc path; a search that
//     matches nothing says it matched nothing.
//  3. No word of the directory names a script or a doc path.
//
// Red first, 2026-12-21: against market-app.js before the fix, test 1 failed with
// "1 offering from 2 providers" and test 2 with the script line.

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const WEB = process.env.HOS_WEB_DIR || path.join(__dirname, "..", "..", "web");
const DAY = 86400000;

/** A stand-in element: the fields the directory reads and writes. */
function el(id) {
  return {
    id,
    textContent: "",
    innerHTML: "",
    replaceChildren(...kids) { this.textContent = kids.map((k) => k.textContent).join(""); },
    value: "",
    disabled: false,
    hidden: false,
    style: {},
    classList: { toggle() {}, add() {}, remove() {} },
    querySelectorAll: () => [],
    setAttribute() {},
    getAttribute: () => null,
    hasAttribute: () => false,
  };
}

function loadPage() {
  const ids = ["dir-grid", "dir-empty", "dir-status", "dir-error", "dir-filters", "dir-breadcrumb",
    "dir-refresh-btn", "dir-search", "dir-sub-offerings", "dir-sub-providers"];
  const els = Object.fromEntries(ids.map((id) => [id, el(id)]));
  const document = {
    getElementById: (id) => els[id] || null,
    querySelectorAll: () => [],
    querySelector: () => null,
    addEventListener() {},
    createElement: () => el(""),
    documentElement: el("html"),
    body: el("body"),
  };
  const ctx = {
    console: { log() {}, warn() {}, error() {}, info() {}, debug() {} },
    document,
    location: { protocol: "https:", host: "localhost", pathname: "/market" },
    localStorage: { getItem: () => null, setItem() {}, removeItem() {} },
    navigator: { language: "en" },
    setTimeout: () => 0,
    clearTimeout() {},
    fetch: async () => ({ ok: false, status: 404, json: async () => ({}) }),
    hosOn: { attr: () => "", onKey() {} },
    hosArg: (v) => JSON.stringify(v),
    // The words and the button of web/shared/empty-page.js, which empty-page-web.test.js draws in a browser.
    hosEmptyPage: (page) => ({ textContent: ctx.i18n.t(page.words) + " " + ctx.i18n.t(page.button.words) }),
    marketOn() {},
    marketSend() {},
    Date,
    JSON,
    Math,
    Object,
    Array,
    String,
    Number,
  };
  ctx.window = ctx;
  ctx.self = ctx;
  vm.createContext(ctx);
  for (const rel of ["shared/i18n-en.js", "shared/i18n.js", "pages/market-app.js"]) {
    vm.runInContext(fs.readFileSync(path.join(WEB, rel), "utf8"), ctx, { filename: rel });
  }
  return {
    els,
    show(providers, offerings) {
      ctx.__fill = { providers, offerings };
      vm.runInContext("DIRECTORY.providers = __fill.providers; DIRECTORY.offerings = __fill.offerings; DIRECTORY.loaded = true; DIRECTORY.loading = false; DIRECTORY.error = ''; renderDirectory();", ctx);
    },
  };
}

const now = Date.now();
const provider = (root, name) => ({ root_id: root, display_name: name, kind: "shop", status: "active", updated_at: now });
const offering = (root, key, extra) => Object.assign({
  provider_root: root, offering_key: key, kind: "good", title: "Eggs " + key, summary: "", tags: [],
  category: "food", status: "active", updated_at: now - DAY, expires_at: null, ttl_days: 30, condition: "new", action: "",
  price: null,
}, extra || {});

test("1. withdrawn and expired offerings and a provider with nothing on offer are not counted", () => {
  const page = loadPage();
  page.show(
    [provider("p1", "Hen House"), provider("p2", "Quiet Shop")],
    [
      offering("p1", "a"),
      offering("p2", "gone", { status: "withdrawn" }),
      offering("p2", "old", { expires_at: now - DAY }),
    ],
  );
  assert.match(page.els["dir-status"].textContent, /^1 offering from 1 provider\./, "the one on offer, from the one who offers it");
  assert.equal(page.els["dir-status"].hidden, false);
});

test("2. with nothing on offer the line says nothing and the list says so in plain words", () => {
  const page = loadPage();
  page.show([provider("p1", "Hen House")], [offering("p1", "gone", { status: "withdrawn" })]);
  assert.equal(page.els["dir-status"].textContent, "", "no count over an empty list");
  assert.equal(page.els["dir-status"].hidden, true);
  const empty = page.els["dir-empty"].textContent;
  assert.match(empty, /Nobody has offered anything yet/, "the list says there are none");
  assert.match(empty, /in the app/, "and where people put theirs up");
  assert.doesNotMatch(empty, /scripts\/|docs\/|\.mjs|\.md/, "no admin's command line or doc path");

  // Something on offer, but the search matches none of it.
  const searched = loadPage();
  searched.els["dir-search"].value = "tractor";
  searched.show([provider("p1", "Hen House")], [offering("p1", "a")]);
  assert.match(searched.els["dir-empty"].textContent, /^No offerings match/, "a search that finds nothing says so");
  assert.match(searched.els["dir-status"].textContent, /^1 offering from 1 provider\./, "while the line still counts what is on offer");
});

test("3. no word of the directory names a script or a doc path", () => {
  const en = JSON.parse(fs.readFileSync(path.join(__dirname, "..", "..", "data", "i18n", "en.json"), "utf8"));
  const bad = Object.entries(en.market.directory)
    .filter(([, v]) => typeof v === "string" && /scripts\/|docs\/|\.mjs\b/.test(v))
    .map(([k]) => k);
  assert.deepEqual(bad, [], "market.directory words naming a script or doc path");
});
