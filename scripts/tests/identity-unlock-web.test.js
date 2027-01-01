// THE WEBSITE'S KEY: WHAT A BROWSER KEEPS, AND WHO CAN READ IT (BUG-621, 2026-12-22; the unlock
// itself is the web twin of BUG-213, 2026-10-24).
//
// "Protect Key" encrypted a copy of the key and left two readable ones beside it, so the passphrase
// protected nothing and was never asked for. Now web/shared/key-store.js keeps the key in one form at
// a time, asks for the passphrase once a session, and locks again. A protected key is never replaced
// by itself: only the person's own choice makes a new account beside it.
//
// The real key-store.js, crypto.js and pq-relay-auth.js run in a VM context each, one context a page:
// pages of one tab share its sessionStorage, pages of one browser share its localStorage and its
// BroadcastChannel. The clock and the timers are the test's own. Each test was seen failing once,
// with one part of the store taken out (HOS_WEB_DIR on a changed copy); what it saw is at the test.
"use strict";

const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const path = require("path");
const vm = require("vm");

const WEB = process.env.HOS_WEB_DIR || path.join(__dirname, "..", "..", "web");
const PASS = "correct horse battery";
const SEED = new Uint8Array(32).map((_, i) => i + 1);
const MIN = 60 * 1000;
const EN = JSON.parse(fs.readFileSync(path.join(WEB, "..", "data", "i18n", "en.json"), "utf8"));
const words = (key) => key.split(".").reduce((o, k) => o && o[k], EN);

function storage() {
  const m = new Map();
  return { map: m, getItem: (k) => (m.has(k) ? m.get(k) : null), setItem: (k, v) => { m.set(k, String(v)); }, removeItem: (k) => { m.delete(k); } };
}

/** A browser: its localStorage, its clock, and the pages open in it. */
function browser() {
  const b = { local: storage(), now: 1_800_000_000_000, pages: [], deleted: [] };
  /** A page of the tab whose sessionStorage is `tab`. */
  b.open = (tab, opts = {}) => {
    const listeners = {};
    const timers = [];
    const p = { reloads: 0, asked: [], confirms: [], tab };
    const element = (tag) => {
      const e = {
        tag, kids: [], on: {}, className: "", textContent: "", value: "", disabled: false,
        setAttribute() {}, append(...k) { for (const x of k) { x.parent = e; e.kids.push(x); } },
        addEventListener: (kind, fn) => { e.on[kind] = fn; },
        remove: () => { if (e.parent) e.parent.kids = e.parent.kids.filter((x) => x !== e); },
        focus() {}, select() {},
      };
      return e;
    };
    const body = element("body");
    const all = (e) => [e, ...e.kids.flatMap(all)];
    const ctx = {
      console: { log() {}, warn() {}, error() {} }, navigator: {},
      localStorage: b.local, sessionStorage: tab,
      document: { body, head: element("head"), wasDiscarded: !!opts.slept, createElement: element, getElementById: () => null, addEventListener() {} },
      addEventListener: (kind, fn) => { (listeners[kind] = listeners[kind] || []).push(fn); },
      setInterval: (fn, ms) => { timers.push({ fn, ms, at: b.now + ms }); return 1; },
      setTimeout: (fn) => setImmediate(fn),
      Date: class extends Date { constructor(...a) { super(...(a.length ? a : [b.now])); } static now() { return b.now; } },
      location: { reload: () => { p.reloads++; } },
      BroadcastChannel: class {
        constructor() { p.channel = this; }
        postMessage(m) { for (const q of b.pages) if (q !== p && q.channel) queueMicrotask(() => q.channel.onmessage({ data: structuredClone(m) })); }
      },
      indexedDB: { deleteDatabase: (n) => { b.deleted.push(n); } },
      i18n: { t: (k) => words(k) || k, hint() {} },
      holdConfirm: async (text) => { p.confirms.push(text); return !!opts.confirms; },
      crypto: globalThis.crypto, btoa, atob, TextEncoder, TextDecoder,
    };
    ctx.window = ctx;
    vm.createContext(ctx);
    for (const f of ["shared/key-store.js", "chat/crypto.js", "shared/pq-relay-auth.js"]) vm.runInContext(fs.readFileSync(path.join(WEB, f), "utf8"), ctx, { filename: f });
    p.key = ctx.HosKey;
    p.run = (code) => vm.runInContext(code, ctx);
    p.window = () => body.kids[0] && all(body.kids[0]);
    p.part = (cls) => { const f = (p.window() || []).find((e) => String(e.className).split(" ").includes(cls)); assert.ok(f, "the window shows " + cls); return f; };
    p.fire = (kind) => { for (const fn of listeners[kind] || []) fn({}); };
    p.type = async (pass) => { p.part("hos-key-field").value = pass; await p.part("hos-key-window").on.submit({ preventDefault() {} }); await settle(); };
    p.timers = timers;
    b.pages.push(p);
    return p;
  };
  /** Closes a page, or leaves it for the tab's next one. */
  b.leave = (p) => { p.fire("pagehide"); b.pages = b.pages.filter((q) => q !== p); };
  /** Lets `ms` pass, each open page's timers running when they are due. */
  b.pass = async (ms) => {
    const end = b.now + ms;
    for (;;) {
      const due = b.pages.flatMap((p) => p.timers).filter((t) => t.at <= end).sort((x, y) => x.at - y.at)[0];
      if (!due) break;
      b.now = due.at; due.at += due.ms; due.fn();
      await settle();
    }
    b.now = end;
  };
  return b;
}
async function settle() { for (let i = 0; i < 25; i++) await new Promise((r) => setImmediate(r)); }
/** What `p` gives once the page has had its turns, or "still asking" when it waits for the person. */
const soon = (p) => Promise.race([p, settle().then(settle).then(() => "still asking")]);
const list = (seed) => (seed ? Array.from(seed) : seed);
/** Whether anything in `s` holds the seed readable: as bytes, hex or base64, at any place in it. */
function readable(s) {
  const b64 = [0, 1, 2].map((pad) => Buffer.concat([Buffer.alloc(pad), Buffer.from(SEED)]).toString("base64").slice(4, 36));
  const forms = [Buffer.from(SEED).toString("hex"), Array.from(SEED).join(","), ...b64];
  return [...s.map].filter(([, v]) => forms.some((f) => v.includes(f))).map(([k]) => k);
}
/** A browser whose key was just protected, and the page that did it. */
async function protectedBrowser() {
  const b = browser();
  const tab = storage();
  const p = b.open(tab);
  p.key.store(SEED);
  assert.deepStrictEqual(readable(b.local), ["humanity_key_backup"], "with no passphrase the one copy is readable");
  await p.key.protect(PASS);
  return { b, tab, p };
}

/** Seen red (2026-12-22) with the readable copy left beside the sealed one, as it was ("nothing readable is
 *  left in localStorage"), with the old IndexedDB copy left ("and the old second copy is deleted") and
 *  with crypto.js writing the readable copy again on each visit ("using it writes no readable copy back"). */
test("BUG-621: with a passphrase set, no readable copy of the key is kept in the browser", async () => {
  const { b, tab, p } = await protectedBrowser();
  assert.deepStrictEqual(readable(b.local), [], "nothing readable is left in localStorage");
  assert.deepStrictEqual(b.deleted, ["humanity-keys"], "and the old second copy is deleted");
  assert.ok(p.key.isProtected(), "the page says it is protected");
  // Every page that uses the key, and the next visit's too, leaves it that way.
  const id = await p.run("getOrCreateIdentity")();
  assert.deepStrictEqual([list(id.seed32), id.isNew], [list(SEED), false], "this page still has the account");
  b.leave(p);
  const next = b.open(tab);
  await next.run("getOrCreateIdentity")();
  assert.deepStrictEqual(list(await next.run("getPqRecoverySeed")()), list(SEED), "the pages outside Chat read it too");
  assert.deepStrictEqual(readable(b.local), [], "using it writes no readable copy back");
});

/** Seen red (2026-12-22) with a wrong passphrase taken for a right one ("the window shows hos-key-wrong"),
 *  with the other tabs not asked ("and gets it from the open one": 'still asking') and with a window for
 *  each asker (it waits for ever on the second). */
test("a protected key opens with its passphrase only, asked for once a session", async () => {
  const { b, p } = await protectedBrowser();
  b.leave(p);
  // The next visit, in a new tab: nothing but the sealed copy is there.
  const tab = storage();
  const q = b.open(tab);
  assert.strictEqual(q.key.now(), null, "a new visit cannot read the key");
  const waiting = q.run("getOrCreateIdentity")();
  const beside = q.run("getPqRecoverySeed")();
  await settle();
  assert.strictEqual(q.part("hos-key-title").textContent, "Your key is locked");
  await q.type("wrong horse battery");
  assert.strictEqual(q.part("hos-key-wrong").textContent, "Wrong passphrase.", "a wrong passphrase says so and asks on");
  assert.strictEqual(q.key.now(), null, "and opens nothing");
  await q.type(PASS);
  const id = await waiting;
  assert.deepStrictEqual([list(id.seed32), id.isNew], [list(SEED), false], "the right one opens the account");
  assert.deepStrictEqual(list(await soon(beside)), list(SEED), "one window answered both that asked");
  assert.strictEqual(q.window(), undefined, "the window is gone");
  // The tab's next page, and another tab, are open without asking.
  b.leave(q);
  const next = b.open(tab);
  assert.deepStrictEqual(list(next.key.now()), list(SEED), "the tab's next page has it");
  const other = b.open(storage());
  assert.strictEqual(other.key.now(), null, "another tab starts locked");
  assert.deepStrictEqual(list(await soon(other.key.load())), list(SEED), "and gets it from the open one");
  assert.strictEqual(other.window(), undefined, "without asking the person");
});

/** Seen red (2026-12-22) with the carried key taken however old ("its sessionStorage came back, the key did
 *  not") and with a slept page treated as a closed one (null for the key). */
test("a closed tab brought back later is locked; one the browser put to sleep is not", async () => {
  const { b, tab, p } = await protectedBrowser();
  b.leave(p);
  await b.pass(3 * MIN);
  const back = b.open(tab);
  assert.strictEqual(back.key.now(), null, "its sessionStorage came back, the key did not");
  assert.deepStrictEqual(readable(tab), [], "and the carried copy is gone");
  // The same, but the browser slept the page itself to save memory: the same visit goes on.
  const two = await protectedBrowser();
  two.b.leave(two.p);
  await two.b.pass(3 * MIN);
  assert.deepStrictEqual(list(two.b.open(two.tab, { slept: true }).key.now()), list(SEED));
});

/** Seen red (2026-12-22) with no idle check ("30 minutes without use ..."), with Lock now kept to its own tab
 *  ("Lock now locks every tab"), without the call check ("never during a call"), with 30 minutes fixed
 *  ("auto-lock 5") and with the check left to the beat ("the first touch after a long sleep locks it"). */
test("it locks after the chosen time without use, in every tab, and never during a call", async () => {
  const { b, tab, p } = await protectedBrowser();
  const other = b.open(storage());
  await other.key.load();
  // Used in one tab: neither locks.
  await b.pass(25 * MIN);
  p.fire("keydown");
  await b.pass(25 * MIN);
  assert.deepStrictEqual([p.reloads, other.reloads], [0, 0], "use in one tab keeps both open");
  await b.pass(6 * MIN);
  assert.deepStrictEqual([p.reloads, other.reloads], [1, 1], "30 minutes without use, the time unless another is chosen: both start over");
  assert.deepStrictEqual([p.key.now(), readable(tab), readable(other.tab)], [null, [], []], "and nothing readable is left");
  // Lock now, in one tab, is for all of them.
  const now = await protectedBrowser();
  const beside = now.b.open(storage());
  await beside.key.load();
  now.p.key.lock();
  await settle();
  assert.deepStrictEqual([now.p.reloads, beside.reloads, beside.key.now()], [1, 1, null], "Lock now locks every tab");
  // In a call nobody touches the page.
  const call = await protectedBrowser();
  call.p.key.busy = () => true;
  await call.b.pass(120 * MIN);
  assert.strictEqual(call.p.reloads, 0, "never during a call");
  // The time chosen in Settings is the one used, and Never is never.
  for (const [minutes, reloads] of [["5", 1], ["0", 0]]) {
    const c = await protectedBrowser();
    c.b.local.setItem("humanity_settings", JSON.stringify({ "auto-lock": minutes }));
    await c.b.pass(minutes === "0" ? 600 * MIN : 6 * MIN);
    assert.strictEqual(c.p.reloads, reloads, "auto-lock " + minutes);
  }
  // A computer that slept past the time locks at the first touch, before its next beat.
  const slept = await protectedBrowser();
  slept.b.now += 90 * MIN;
  slept.p.fire("pointerdown");
  assert.strictEqual(slept.p.reloads, 1, "the first touch after a long sleep locks it");
});

/** Seen red (2026-12-22) with a page asking again by itself ("... is not put to the person again"), with no
 *  asking again at all ("the window shows hos-key-field") and with a new account made for a locked one
 *  ("no identity: and never a new one by itself"). */
test("Not now leaves it locked, and only something the person does asks again", async () => {
  const { b, p } = await protectedBrowser();
  b.leave(p);
  const q = b.open(storage());
  const waiting = q.run("getOrCreateIdentity")();
  await settle();
  q.fire("pointerdown");
  q.part("hos-key-button").on.click();
  assert.strictEqual(await waiting, null, "no identity: and never a new one by itself");
  assert.strictEqual(await soon(q.key.load()), null, "the page asking by itself is not put to the person again");
  assert.strictEqual(q.window(), undefined);
  b.now += 10;
  q.fire("pointerdown");
  const again = q.key.load();
  await settle();
  await q.type(PASS);
  assert.deepStrictEqual(list(await again), list(SEED), "a click that needs the key asks again");
});

/** Seen red (2026-12-22) with the choice shown on every page ("pages outside Chat do not offer one"), made
 *  without the person's yes ("backing out leaves the window open, and makes nothing") and told twice ("a
 *  second connect is no first run"). */
test("a new account beside a protected one is made only when the person chooses it", async () => {
  const { b, p } = await protectedBrowser();
  const sealed = b.local.getItem("humanity_key_wrapped");
  b.leave(p);
  const plain = b.open(storage());
  plain.key.load();
  await settle();
  assert.ok(!plain.window().some((e) => String(e.className).includes("hos-key-new")), "pages outside Chat do not offer one");
  b.leave(plain);
  for (const confirms of [false, true]) {
    const q = b.open(storage(), { confirms });
    q.key.offerNew = true; // Chat
    const waiting = q.run("getOrCreateIdentity")();
    await settle();
    await q.part("hos-key-new").on.click();
    assert.match(q.confirms[0], /different account.*recovery phrase/, "the choice says what it costs");
    if (!confirms) {
      assert.ok(q.window(), "backing out leaves the window open, and makes nothing");
      assert.strictEqual(b.local.getItem("humanity_key_backup"), null);
      b.leave(q);
      continue;
    }
    const id = await waiting;
    assert.deepStrictEqual([id.isNew, list(id.seed32).join() === list(SEED).join()], [true, false], "a new account");
    assert.strictEqual(b.local.getItem("humanity_key_wrapped"), sealed, "the protected one is left where it was");
    assert.ok(!q.key.isProtected(), "and the new one is not protected by it");
    assert.ok((await q.run("getOrCreateIdentity")()).isNew, "new until its 24 words were shown, however often it connects");
    q.key.phraseSeen();
    assert.ok(!(await q.run("getOrCreateIdentity")()).isNew, "and then no more");
  }
});

/** Seen red (2026-12-22) with the sealed copy not read back before the readable one goes: protect() then
 *  said a different error, after the key was gone. */
test("a browser that does not keep the sealed copy loses nothing", async () => {
  const b = browser();
  const p = b.open(storage());
  p.key.store(SEED);
  const set = b.local.setItem;
  b.local.setItem = (k, v) => { if (k !== "humanity_key_wrapped") set(k, v); }; // it says nothing and keeps nothing
  await assert.rejects(p.key.protect(PASS), /did not keep the locked copy/);
  assert.deepStrictEqual([list(p.key.now()), p.key.isProtected()], [list(SEED), false], "the key is still there, readable");
  b.local.setItem = set;
  await assert.rejects(p.key.protect("short"), /8/, "and a short passphrase is refused");
  await p.key.protect(PASS);
  await p.key.unprotect();
  assert.deepStrictEqual([list(p.key.now()), p.key.isProtected(), b.local.getItem("humanity_key_wrapped")], [list(SEED), false, null], "taking the passphrase off keeps the key");
});

/** Seen red (2026-12-22) with the open key not tied to the sealed copy it came from ("the old account's open
 *  key is no key to the new one's"). */
test("restoring from a phrase or a file needs no passphrase, and what was open is not mixed in", async () => {
  const { b, p } = await protectedBrowser();
  b.leave(p);
  const q = b.open(storage());
  const other = new Uint8Array(32).fill(9);
  const id = await q.run("importIdentityFromJSON")({ name: "ann", privateKey: Buffer.from(other).toString("hex") });
  assert.deepStrictEqual([list(id.seed32), id.name], [list(other), "ann"]);
  assert.deepStrictEqual(list(await q.run("getPqRecoverySeed")()), list(other), "every page reads the restored account");
  // An open tab of the old account that missed the change does not take its key for the new one's.
  const c = await protectedBrowser();
  c.p.channel = null;
  const second = c.b.open(storage());
  second.key.store(other);
  await second.key.protect("another long one");
  assert.deepStrictEqual([list(second.key.now()), c.p.key.now()], [list(other), null], "the old account's open key is no key to the new one's");
});

/** Seen red (2026-12-22) with the store's line taken out of tasks.html ("tasks.html loads the store before
 *  /shared/pq-relay-auth.js"). */
test("every page that reads the key loads the store first, and nothing else reads it from storage", () => {
  const pages = [];
  const scripts = [];
  (function walk(d) {
    for (const e of fs.readdirSync(d, { withFileTypes: true })) {
      const f = path.join(d, e.name);
      if (e.isDirectory()) { if (!["app", "vendor", "node_modules"].includes(e.name)) walk(f); }
      else if (e.name.endsWith(".html")) pages.push(f);
      else if (e.name.endsWith(".js")) scripts.push(f);
    }
  })(WEB);
  let readers = 0;
  for (const f of pages) {
    const html = fs.readFileSync(f, "utf8");
    const at = (src) => html.indexOf(`src="${src}`);
    for (const r of ["/shared/pq-relay-auth.js", "/chat/crypto.js"]) {
      if (at(r) < 0) continue;
      readers++;
      assert.ok(at("/shared/key-store.js") > 0 && at("/shared/key-store.js") < at(r), `${path.basename(f)} loads the store before ${r}`);
    }
  }
  assert.ok(readers >= 17, "the pages were found: " + readers);
  const name = (f) => path.relative(WEB, f).replace(/\\/g, "/");
  const opens = scripts.filter((f) => /(?<!!!)localStorage\.getItem\('humanity_key_(backup|wrapped)'\)|humanity-keys/.test(fs.readFileSync(f, "utf8"))).map(name);
  assert.deepStrictEqual(opens, ["shared/key-store.js"], "only the store opens the kept key");
});
