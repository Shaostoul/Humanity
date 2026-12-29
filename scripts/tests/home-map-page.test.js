// The map of the ship's homes on the website's Your home page (web/pages/your-home-map.js): what it asks the
// server, what it does with the answer, and that it never shows more than the answer's own fields. The page
// runs as in the browser, in its own global scope (node:vm), over a small stand-in for the DOM; the signed-in
// socket (/shared/relay-session.js, tested by its own file) is a stand-in that keeps what is sent and hands
// over frames shaped as the server's: `game_home` inside a system message. What anybody may read without a key
// (`GET /api/ship/homes`) is a stand-in too.
//
// Run: node --test scripts/tests/home-map-page.test.js   (in `just rig-tests`)
// HOS_WEB_DIR points it at another copy of web/ (used to see each test red).
"use strict";
const { test } = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const ROOT = path.join(__dirname, "..", "..");
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, "web");
const WORDS = JSON.parse(fs.readFileSync(path.join(ROOT, "data", "i18n", "en.json"), "utf8"));

/** A word by key, its {{names}} filled; a key with no word fails the test that showed it. */
function word(key, vars) {
  const w = key.split(".").reduce((o, k) => (o ? o[k] : undefined), WORDS);
  assert.strictEqual(typeof w, "string", "no word for " + key);
  return w.replace(/\{\{(\w+)\}\}/g, (_, n) => String((vars || {})[n]));
}
const i18n = { t: word, tn: (key, n, vars) => word(key + (n === 1 ? ".one" : ".other"), { n, ...vars }), hint: (el) => el, getLanguage: () => "en" };

class El {
  constructor(tag) { Object.assign(this, { tag, kids: [], own: "", hidden: false, disabled: false, dataset: {}, style: {}, attrs: {}, on: {}, value: "", width: 0, height: 0, clientWidth: 900, clientHeight: 400 }); }
  get textContent() { return this.own + this.kids.map((k) => k.textContent).join(""); }
  set textContent(v) { this.own = String(v); this.kids = []; }
  get childNodes() { return this.kids; }
  append(...k) { this.kids.push(...k); }
  appendChild(k) { this.kids.push(k); return k; }
  replaceChildren(...k) { this.own = ""; this.kids = k; }
  setAttribute(n, v) { this.attrs[n] = String(v); }
  hasAttribute(n) { return n in this.attrs; }
  focus() {}
  addEventListener(kind, fn) { (this.on[kind] = this.on[kind] || []).push(fn); }
  getBoundingClientRect() { return { left: 0, top: 0, width: 900, height: 400 }; }
  getContext() {
    const none = () => none;
    return new Proxy({}, { get: (_, n) => (n === "measureText" ? () => ({ width: 10 }) : n === "getImageData" || n === "createImageData" ? (a, b, w, h) => ({ data: new Uint8ClampedArray(4 * (w || a) * (h || b)) }) : n === "createLinearGradient" || n === "createRadialGradient" ? () => ({ addColorStop() {} }) : none), set: () => true });
  }
  /** Everything under this that can be seen. */
  *seen() { if (this.hidden) return; yield this; for (const k of this.kids) yield* k.seen(); }
}

/** The page with its server: `sent`, `say(game)` to hand it a private game message, `press`, `text`; `open` is what anybody may read there, null on a server with no map. */
function page(open = null) {
  const box = new El("section"), tip = new El("div"), sent = [], timers = [], fetched = [], doc = new El("document");
  let listener = () => {};
  const clock = { ms: 1e12 };
  const session = { state: { status: "idle", refusal: "" }, subscribe: (fn) => { listener = fn; }, start() {}, send: (f) => { sent.push(JSON.parse(JSON.stringify(f))); return true; } };
  const win = { createRelaySession: () => session, addEventListener() {}, devicePixelRatio: 1 };
  Object.assign(doc, { hidden: false, body: new El("body"), documentElement: new El("html"), getElementById: (id) => (id === "home-map" ? box : null), querySelector: (q) => (q === ".eli5-simple" ? tip : null), createElement: (t) => new El(t) });
  const g = {
    window: win, document: doc, i18n, location: {}, console, Date: { now: () => clock.ms }, Math, JSON,
    getComputedStyle: () => ({ getPropertyValue: () => "#112233", fontFamily: "sans" }),
    fetch: async (url) => { fetched.push(url); return { ok: !!open, json: async () => JSON.parse(JSON.stringify(open)) }; },
    requestAnimationFrame: () => 0, cancelAnimationFrame() {}, performance: { now: () => 0 }, addEventListener() {}, devicePixelRatio: 1,
    ResizeObserver: class { observe() {} }, setTimeout: (fn, ms) => timers.push({ fn, ms }), clearTimeout: (n) => { if (timers[n - 1]) timers[n - 1].fn = null; }, setInterval: () => 0, clearInterval() {},
  };
  doc.documentElement.setAttribute("data-reduced-motion", "");
  vm.createContext(g);
  vm.runInContext(fs.readFileSync(path.join(WEB, "shared", "home-map.js"), "utf8"), g);
  win.HosHomeMap = g.HosHomeMap;
  vm.runInContext(fs.readFileSync(path.join(WEB, "pages", "your-home-map.js"), "utf8"), g);
  const seen = () => [...box.seen()];
  return {
    box, tip, sent, fetched, timers, doc, clock, g: win, M: g.HosHomeMap,
    status(s) { session.state.status = s; listener({ type: "state" }, session.state); },
    say(game) { listener({ type: "frame", msg: { type: "system", message: "__game__:" + JSON.stringify(game) } }, session.state); },
    text: () => seen().map((e) => e.own).filter(Boolean).join(" | "),
    button: (key) => seen().find((e) => e.tag === "button" && e.textContent === (key.startsWith("home_map.") ? word(key) : key)),
    press(key) { const b = this.button(key); assert.ok(b && !b.disabled, "no button to press: " + key); b.on.click.forEach((fn) => fn({})); },
  };
}

/** A small ring, the letters as the server gives them: row 0 has a free home, a lived in one, one not ready and a park. */
const MAP = { ring: 0, rows: 4, cols: 4, block: 4, along_m: 34, around_m: 55, path_m: 6, cross_m: 8, margin_m: 0, line_every: 1, squares: [[1, 0]], hall_m: [20, 60], kinds: "htxp" + "ctxx" + "htxx" + "xxxx" };
const answer = (more) => ({ type: "game_home", plot: null, starts: [], map: MAP, open: true, ...more });
function signedIn(more) {
  const p = page();
  p.status("bound");
  p.say(answer(more));
  return p;
}

test("it asks for the ring once signed in, and shows nothing until there is a map", () => {
  const p = page();
  assert.strictEqual(p.box.hidden, true);
  p.status("connecting");
  assert.deepStrictEqual(p.sent, []);
  p.status("bound");
  assert.deepStrictEqual(p.sent, [{ type: "game_home_request", ring: 0 }]);
  p.say({ type: "game_home", plot: null, starts: [] });
  assert.strictEqual(p.box.hidden, true, "a server with no map to give");
  p.say(answer({ map: { ...MAP, kinds: "h" } }));
  assert.strictEqual(p.box.hidden, true, "letters that do not cover the ring");
  for (const squares of [undefined, [], [[4, 0]]]) p.say(answer({ map: { ...MAP, squares } }));
  for (const more of [{ hall_m: undefined }, { hall_m: [1] }, { written: [1, 2] }, { written: MAP.kinds.split("").map(() => "1") }]) p.say(answer({ map: { ...MAP, ...more } }));
  assert.strictEqual(p.box.hidden, true, "no town square on the ring, or no way to count its homes");
  assert.strictEqual(p.tip.textContent, "", "the page's tip promises no map");
  p.say(answer());
  assert.strictEqual(p.box.hidden, false);
  assert.strictEqual(p.tip.textContent, word("home_map.tip"));
  assert.ok(p.text().includes(word("home_map.total_homes", { free: 2, all: 5 })), p.text());
});

/** Let what was asked of the open read come in. */
const settle = () => new Promise((done) => setImmediate(done));
const OPEN = { open: true, map: MAP, room: { bunks: 0, bunks_free: 0, waiting: 3 }, free: 2, taken: 3, new_7_days: { homes: 11, bunks: 0, waiting: 1 } };

test("without a key the map shows all the same, with how to get a key and no button that needs one", async () => {
  const p = page(OPEN);
  p.status("no_identity");
  await settle();
  assert.deepStrictEqual(p.fetched, ["/api/ship/homes?ring=0"]);
  assert.strictEqual(p.box.hidden, false);
  assert.ok(p.text().includes(word("home_map.total_homes", { free: 2, all: 5 })), p.text());
  assert.ok(p.text().includes(word("home_map.no_home")) && p.text().includes(word("home_map.no_key")), p.text());
  assert.ok(!p.button("home_map.live_here"));
  assert.deepStrictEqual(p.sent, []);
});

test("a server with no map to read shows none", async () => {
  const p = page();
  p.status("no_identity");
  await settle();
  assert.strictEqual(p.box.hidden, true);
});

test("somebody signing in is not told they have no home before the server has said so", async () => {
  const p = page(OPEN);
  p.status("connecting");
  await settle();
  assert.strictEqual(p.box.hidden, false);
  assert.ok(!p.text().includes(word("home_map.no_home")) && !p.text().includes(word("home_map.no_key")), p.text());
  p.status("bound");
  p.say(answer({ plot: { id: "r0-2-2", kind: "homestead", start: "homestead" } }));
  assert.ok(p.text().includes(word("home_map.state_mine")), "the map goes to their own home: " + p.text());
  // The line to the server drops: what anybody may read says nothing of them, so it is not asked.
  p.status("connecting");
  p.clock.ms += 60000;
  p.doc.on.visibilitychange.forEach((fn) => fn());
  await settle();
  assert.strictEqual(p.fetched.length, 1);
  assert.ok(p.text().includes(word("home_map.state_mine")), p.text());
});

test("how fast the homes fill, and how long a home is kept", () => {
  const p = signedIn({ new_7_days: { homes: 11, bunks: 0, waiting: 1 } });
  const what = [word("home_map.new_homes.other", { count: 11 }), word("home_map.new_waiting.one", { count: 1 })].join(" \u00b7 ");
  assert.ok(p.text().includes(word("home_map.growth", { what })), p.text());
  assert.ok(p.text().includes(word("home_map.held")), "how long a home is kept, before one is picked");
  p.say(answer({ plot: { id: "r0-2-2", kind: "homestead", start: "homestead" }, new_7_days: { homes: 0, bunks: 0, waiting: 0 } }));
  assert.ok(!p.text().includes(word("home_map.growth", { what: "" })), "nothing taken, nothing said");
});

test("Live here names the plot, and the page says the home is theirs", () => {
  const p = signedIn();
  assert.ok(p.text().includes(word("home_map.no_home")));
  p.press("home_map.live_here");
  const asked = p.sent.pop();
  assert.strictEqual(asked.type, "game_move_home");
  assert.ok(["r0-0-0", "r0-2-0"].includes(asked.plot), asked.plot);
  assert.strictEqual(p.button("home_map.live_here").disabled, true, "one thing at a time");
  p.say(answer({ map: undefined, chose: true, moved: true, wait_s: 60, plot: { id: asked.plot, kind: "homestead", start: "homestead" }, went: { days: 30, kept: 1 } }));
  assert.ok(p.text().includes(word("home_map.state_mine")), p.text());
  assert.ok(p.text().includes(word("where_you_live.went_new_kept", { days: 30 })), "told what became of their old home: " + p.text());
  assert.ok(!p.button("home_map.live_here"));
});

test("a refusal is said in this site's words, and one that says nothing of the home changes nothing", () => {
  const p = signedIn({ plot: { id: "r0-2-2", kind: "homestead", start: "homestead" } });
  const lives = word("home_map.you_live", { address: at(p, 9) });
  assert.ok(p.text().includes(lives), p.text());
  p.press("home_map.find_mine");
  p.press("home_map.next_free");
  p.press("home_map.live_here");
  p.say(answer({ map: undefined, plot: { id: "r0-2-2" }, refused: "taken", message: "Someone has it." }));
  assert.ok(p.text().includes(word("where_you_live.refused_taken")), p.text());
  p.press("home_map.live_here");
  p.say({ type: "game_home", plot: null, starts: [], refused: "again", message: "x" });
  assert.ok(p.text().includes(word("where_you_live.refused_again")) && p.text().includes(lives), p.text());
  p.press("home_map.live_here");
  p.timers.filter((t) => t.ms === 10000 && t.fn).forEach((t) => t.fn());
  assert.strictEqual(p.button("home_map.live_here").disabled, false, "no answer in ten seconds: it can be asked again");
});

/** Where plot `i` of the small ring is, with its number: "5 Street 2, home 8". */
function at(p, i) {
  const plan = p.M.makePlan(MAP);
  return word("home_map.address_home", { address: word("home_map.address", p.M.address(plan, i)), n: p.M.homeNumber(plan, i) });
}

test("while homes are not open only the home held for a person is theirs to take, and they are shown the way to it", () => {
  const bunks = { bunks: 144, bunks_free: 9, waiting: 0, bunk: false, number: 0 };
  const p = signedIn({ open: false, room: bunks });
  assert.ok(signed(p) && p.text().includes(word("home_map.numbers_may_change")), p.text());
  assert.ok(!p.button("home_map.live_here") && !p.button("home_map.find_held") && !p.button("home_map.take_bunk"), p.text());
  // Plot 8 is a free home, held for this person (the letters the server sends them say so).
  p.say(answer({ open: false, room: bunks, held_for_you: "r0-2-0", map: { ...MAP, fixed: true } }));
  assert.ok(signed(p) && p.text().includes(word("home_map.held_for_you", { held: at(p, 8) })), p.text());
  assert.ok(!p.text().includes(word("home_map.numbers_may_change")) && !p.button("home_map.take_bunk"), p.text());
  p.press("home_map.find_held");
  p.press("home_map.live_here");
  assert.deepStrictEqual(p.sent.pop(), { type: "game_move_home", plot: "r0-2-0" });
});

test("whoever picks a home reads first that homes may be reset, and once more when they moved in", async () => {
  const note = word("home_map.may_reset"), short = word("home_map.may_reset_short");
  const p = signedIn({ may_reset: true });
  const reads = (words) => p.text().includes(words);
  assert.ok(reads(note) && p.button("home_map.live_here") && p.text().indexOf(note) < p.text().indexOf(word("home_map.live_here")), p.text());
  p.g.YourHomeMap.choose(1, 5);
  assert.ok(!reads(note), "not of a home that is somebody else's: " + p.text());
  const to = p.M.address(p.M.makePlan(MAP), 8);
  p.g.YourHomeMap.choose(to.street, to.number);
  p.press("home_map.live_here");
  const moved = { moved: true, plot: { id: "r0-2-0", kind: "homestead", start: "homestead" } };
  p.say(answer({ ...moved, may_reset: true }));
  assert.ok(reads(word("home_map.moved", { address: at(p, 8) }) + " " + short) && reads(note), p.text());
  // An answer that says nothing of homes changes nothing; one from a server that does not say so has no note.
  p.say({ type: "game_home", plot: null, starts: [], refused: "again", message: "x" });
  assert.ok(reads(note), p.text());
  p.say(answer(moved));
  assert.ok(!reads(note), p.text());
  // Nor has one whose homes are not open, but of the home a person has.
  assert.ok(!signedIn({ open: false, may_reset: true }).text().includes(note));
  assert.ok(signedIn({ ...moved, moved: undefined, open: false, may_reset: true }).text().includes(note));
  // Somebody without a key reads it before they make one.
  const q = page({ ...OPEN, may_reset: true });
  q.status("no_identity");
  await settle();
  assert.ok(q.text().includes(note) && q.text().includes(word("home_map.no_key")), q.text());
});

test("a home kept for a prize says so, and the nearest free number is beside it", () => {
  const p = signedIn({ map: { ...MAP, kinds: "gnxp" + "ctxx" + "htxx" + "xxxx" } });
  p.g.YourHomeMap.choose(1, 1);
  assert.ok(p.text().includes(word("home_map.state_prize")) && p.text().includes(word("home_map.key_prize")), p.text());
  assert.ok(p.text().includes(word("home_map.total_homes", { free: 1, all: 3 })), "a prize and the hens' home are not counted: " + p.text());
  assert.ok(!p.button("home_map.live_here"));
  const near = word("home_map.nearest_number", { n: p.M.homeNumber(p.M.makePlan(MAP), 8) });
  p.press(near);
  assert.ok(p.button("home_map.live_here") && !p.text().includes(near), p.text());
  p.g.YourHomeMap.choose(1, 5);
  assert.ok(p.text().includes(word("home_map.state_never")), p.text());
});

test("a full ship offers a bunk, then the transport list, and only where the server has them", () => {
  const full = { ...MAP, kinds: MAP.kinds.replace(/h/g, "t") };
  const p = signedIn({ map: full });
  assert.ok(p.text().includes(word("home_map.none_free")), p.text());
  assert.ok(!p.button("home_map.join_list") && !p.button("home_map.take_bunk"));
  p.say(answer({ map: full, room: { bunks: 144, bunks_free: 1, waiting: 0, bunk: false, number: 0 } }));
  p.press("home_map.take_bunk");
  assert.deepStrictEqual(p.sent.pop(), { type: "game_take_bunk" });
  p.say(answer({ map: undefined, room: { bunks: 144, bunks_free: 0, waiting: 0, bunk: true, number: 0 } }));
  assert.ok(p.text().includes(word("home_map.bunk_mine")), p.text());
  p.say(answer({ map: full, room: { bunks: 144, bunks_free: 0, waiting: 213, bunk: false, number: 0 } }));
  p.press("home_map.join_list");
  assert.deepStrictEqual(p.sent.pop(), { type: "game_transport_list", join: true });
  p.say(answer({ map: undefined, room: { bunks: 144, bunks_free: 0, waiting: 214, bunk: false, number: 214 } }));
  assert.ok(p.text().includes(word("home_map.list_mine", { n: 214 })), p.text());
  p.press("home_map.leave_list");
  assert.deepStrictEqual(p.sent.pop(), { type: "game_transport_list", join: false });
});

/** The hens' sign, in full. */
const SIGN = ["title", "when", "hens", "snacks"].map((k) => word("flood_day." + k));
const signed = (p) => SIGN.every((w) => p.text().includes(w)) && [...p.box.seen()].some((e) => e.tag === "img" && e.alt === word("flood_day.picture"));

test("before Flood Day the map is there to look at, the hens' sign stands on it, and nothing can be asked for", () => {
  // An answer that does not say is a no: a home is never offered by mistake.
  for (const open of [false, undefined, "yes"]) {
    const p = signedIn({ open, room: { bunks: 144, bunks_free: 5, waiting: 3, bunk: false, number: 0 } });
    assert.ok(signed(p), open + ": " + p.text());
    assert.strictEqual(p.tip.textContent, word("flood_day.tip"));
    p.press("home_map.next_free");
    assert.ok(p.text().includes(word("home_map.state_free")) && p.text().includes(word("home_map.address", { number: 1, street: 2 })), "a home can still be looked at: " + p.text());
    for (const key of ["live_here", "take_bunk", "join_list", "leave_list"]) assert.ok(!p.button("home_map." + key), key);
    for (const key of ["no_home", "first_note", "held"]) assert.ok(!p.text().includes(word("home_map." + key)), key);
    assert.deepStrictEqual(p.sent.filter((f) => f.type !== "game_home_request"), []);
  }
});

test("the sign goes and the homes are offered as soon as the server opens them, and comes back when it closes them", () => {
  const p = signedIn({ open: false });
  p.say(answer());
  assert.ok(!SIGN.some((w) => p.text().includes(w)), p.text());
  assert.strictEqual(p.tip.textContent, word("home_map.tip"));
  assert.ok(p.button("home_map.live_here"));
  // A refusal that says nothing of the homes does not close them again.
  p.press("home_map.live_here");
  p.say({ type: "game_home", plot: null, starts: [], refused: "again", message: "x" });
  assert.ok(p.button("home_map.live_here") && !p.text().includes(SIGN[0]), p.text());
  // One that says they are closed now does, and the sign says why.
  p.press("home_map.live_here");
  p.say(answer({ map: undefined, open: false, refused: "not_open", message: "x" }));
  assert.ok(signed(p) && !p.button("home_map.live_here") && !p.text().includes("x |"), p.text());
});

test("before Flood Day a person who has a home reads where it is, and nothing of moving", () => {
  const p = signedIn({ open: false, plot: { id: "r0-2-2", kind: "homestead", start: "homestead" } });
  const lives = word("home_map.you_live", { address: at(p, 9) });
  assert.ok(signed(p) && p.text().includes(lives) && p.text().includes(word("home_map.held")), p.text());
  assert.ok(!p.text().includes(word("home_map.move_note")), p.text());
});

test("before Flood Day somebody without a key sees the map and the sign, and is not sent to make one", async () => {
  const p = page({ ...OPEN, open: false });
  p.status("no_identity");
  await settle();
  assert.ok(!p.box.hidden && signed(p) && !p.text().includes(word("home_map.no_key")), p.text());
});

test("nobody's name reaches the page, whatever an answer carries", () => {
  const p = signedIn({ owner: "Zebedee", residents: ["Zebedee"], map: { ...MAP, owners: { "r0-0-2": "Zebedee" } }, plot: { id: "r0-2-2", owner: "Zebedee" }, room: { bunks: 1, bunks_free: 0, waiting: 1, people: ["Zebedee"] } });
  const all = [...p.box.seen()].map((e) => e.own + JSON.stringify(e.attrs)).join(" ");
  assert.ok(all.length > 200 && !all.includes("Zebedee"), all);
});

test("the map is asked for again no more than once a minute, and not while nobody looks", () => {
  const p = signedIn();
  const asks = () => p.sent.filter((f) => f.type === "game_home_request").length;
  const look = () => p.doc.on.visibilitychange.forEach((fn) => fn());
  p.clock.ms += 30000;
  look();
  assert.strictEqual(asks(), 1, "half a minute later");
  p.clock.ms += 30000;
  p.doc.hidden = true;
  look();
  assert.strictEqual(asks(), 1, "in a tab nobody sees");
  p.doc.hidden = false;
  look();
  assert.strictEqual(asks(), 2, "back on the page after a minute");
});
