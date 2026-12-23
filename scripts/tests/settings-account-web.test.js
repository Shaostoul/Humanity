// Settings > Account on the website (2026-12-21, GitHub #87, #88 and #90; docs/design/
// accounts-on-a-server.md 2.7), run under Node with the real scripts over a stand-in page, socket and
// storage, and the words from the real data/i18n/en.json:
//
//   node --test scripts/tests/settings-account-web.test.js      (in `just rig-tests`)
//
//  1. Account shows the account's key and the name THIS SERVER knows, not one kept in a setting.
//  2. Save asks the server, spaces as dashes; its yes is shown and kept for Chat, its no changes
//     nothing and says why, and a name that cannot be one is never sent.
//  3. A connection that is down: the name waits for it. No account in this browser: said. A server that
//     says nothing: said after ten seconds, and its answer still shows when it comes.
//  4. Replacing the account warns first and does nothing on Cancel; then the new key is in, what was
//     the old one's is out, and the page comes back showing the new recovery phrase.
//  5. The reasons the server refuses a name for are the ones the apps have words for.
//
// Seen red 2026-12-21: with the page not taking the server's word (1 and 2: "Old-Name" stayed); with onName keeping a
// refused name (2); with replaceAccount not waiting for the answer (4: "nothing on Cancel"). Red 2026-12-22 on the page
// before BUG-669: "Asking the server…" stood for good (3c).
"use strict";
const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const ROOT = path.join(__dirname, "..", "..");
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, "web");
const WORDS = require("./words.js");
const ME = "ab".repeat(1952);
const settle = async () => { for (let i = 0; i < 10; i++) await new Promise((r) => setImmediate(r)); };

function storage(initial) {
  const m = new Map(Object.entries(initial || {}));
  return { getItem: (k) => (m.has(k) ? m.get(k) : null), setItem: (k, v) => m.set(k, String(v)), removeItem: (k) => m.delete(k), _map: m };
}

/** The Settings page's Account section, opened (or not, with `closed`). */
async function settings(opts = {}) {
  const els = {};
  for (const id of ["account-name", "account-name-save", "account-name-said", "pubkey-display", "pubkey-copy", "sec-account"]) {
    els[id] = { id, value: "", textContent: "", style: {}, on: {}, classList: { contains: () => !opts.closed }, addEventListener(t, f) { this.on[t] = f; } };
  }
  const sockets = [];
  const ready = [];
  const calls = [];
  const fingerprints = [];
  const timers = new Map(); // what waits, by id: { f, ms }
  let made = false;
  const ctx = {
    console: { log() {}, warn() {}, error() {} },
    document: { readyState: "loading", activeElement: null, getElementById: (id) => els[id] || null, addEventListener: (t, f) => { if (t === "DOMContentLoaded") ready.push(f); } },
    localStorage: storage(Object.assign({ humanity_name: "Old-Name" }, opts.stored)),
    sessionStorage: storage(opts.session),
    location: { protocol: "https:", host: "united-humanity.us", hash: "", reload: () => calls.push("reload") },
    navigator: { clipboard: { writeText: (s) => calls.push("copied " + s.length) } },
    MutationObserver: class { observe() {} },
    WebSocket: class {
      constructor() { this.readyState = 0; this.sent = []; this.on = {}; sockets.push(this); }
      addEventListener(t, f) { this.on[t] = f; }
      send(s) { this.sent.push(JSON.parse(s)); }
      close() { this.readyState = 3; this.on.close(); }
      say(o) { this.on.message({ data: JSON.stringify(o) }); }
    },
    getPqIdentity: async () => (opts.noAccount || (opts.firstVisit && !made) ? null : { dilithiumPublicHex: ME, dilithiumSecret: new Uint8Array(4) }),
    pqSignMessage: async () => new Uint8Array([1]),
    setTimeout: (f, ms) => { timers.set(timers.size + 1, { f, ms }); return timers.size; }, clearTimeout: (id) => { if (id) timers.set(id, null); }, TextEncoder, btoa: globalThis.btoa, crypto: globalThis.crypto,
    i18n: WORDS,
    settingsRefusedWhileProtected: async () => !!opts.isProtected,
    holdConfirm: async (words) => { calls.push("asked: " + words); return !opts.cancel; },
    mnemonicFromSeed: async (seed) => { assert.strictEqual(seed.length, 32); return "new words"; },
    restoreIdentityFromMnemonic: async (w) => calls.push("restored " + w),
    settingsOpenSeed: () => calls.push("phrase shown"),
    HosOwnFingerprint: { showOnSettings: () => fingerprints.push(!opts.firstVisit || made) },
  };
  ctx.window = ctx;
  const identity = opts.firstVisit ? new Promise((r) => setTimeout(() => { made = true; r(); }, 20)) : Promise.resolve();
  ctx.settingsIdentity = () => identity; // one at a time, as settings-app.js keeps it
  vm.createContext(ctx);
  for (const rel of ["shared/names.js", "shared/roles.js", "shared/relay-session.js", "pages/settings-account.js"]) vm.runInContext(fs.readFileSync(path.join(WEB, rel), "utf8"), ctx, { filename: rel });
  for (const f of ready) f();
  await settle();
  const signIn = async (name) => {
    const ws = sockets[sockets.length - 1];
    ws.readyState = 1;
    ws.on.open();
    ws.say({ type: "identify_challenge", nonce: "0123456789abcdef".repeat(4) });
    await settle();
    ws.say({ type: "peer_list", peers: [{ public_key: ME, role: "" }] });
    ws.say({ type: "my_name", name, was: null, asked: null, refused: null });
    return ws;
  };
  const save = async (typed) => { els["account-name"].value = typed; await els["account-name-save"].on.click(); await settle(); };
  const asked = () => sockets.flatMap((w) => w.sent).filter((m) => m.type === "name_change").map((m) => m.name);
  /** Ten seconds go by: what was to happen by then does. The next try of a dropped connection is not run. */
  const tenSeconds = () => { for (const [id, w] of [...timers]) if (w && w.ms === 10000) { timers.set(id, null); w.f(); } };
  return { ctx, tenSeconds, els, fingerprints, sockets, calls, signIn, save, asked, said: () => els["account-name-said"].textContent, box: els["account-name"] };
}

test("1. Account shows my key and the name this server knows me by", async () => {
  const page = await settings();
  assert.strictEqual(page.els["pubkey-display"].textContent, "abababababababab…abababab", "the key itself, never 'Not connected'");
  await page.signIn("QA-Tester");
  assert.strictEqual(page.box.value, "QA-Tester");
  assert.strictEqual(page.said(), WORDS.t("names.first", { name: "QA-Tester" }));
  assert.strictEqual(page.ctx.localStorage.getItem("humanity_name"), "QA-Tester", "and every page of mine knows it");
  page.els["pubkey-copy"].on.click();
  assert.deepStrictEqual(page.calls, ["copied " + ME.length], "Copy takes the whole key");
  const other = await settings({ closed: true });
  assert.strictEqual(other.sockets.length, 0, "another section open: nobody is signed in");
  // The one place: no setting of the page's own holds a name any more.
  const html = fs.readFileSync(path.join(WEB, "pages", "settings.html"), "utf8");
  assert.ok(!html.includes("pref-display-name") && !fs.readFileSync(path.join(WEB, "shared", "defaults.js"), "utf8").includes("display-name"));
});

test("2. Save asks the server: a yes is shown and kept, a no changes nothing and says why", async () => {
  const page = await settings();
  const ws = await page.signIn("QA-Tester");
  await page.save(" Grok Bot ");
  assert.deepStrictEqual(page.asked(), ["Grok-Bot"], "a space is a dash");
  assert.strictEqual(page.said(), WORDS.t("names.asking"));
  ws.say({ type: "my_name", name: "Grok-Bot", was: "QA-Tester", asked: "Grok-Bot", refused: null });
  assert.strictEqual(page.said(), WORDS.t("names.changed", { name: "Grok-Bot", was: "QA-Tester" }));
  assert.strictEqual(page.ctx.localStorage.getItem("humanity_name"), "Grok-Bot");
  await page.save("Ada");
  ws.say({ type: "my_name", name: "Grok-Bot", was: null, asked: "Ada", refused: "taken" });
  assert.strictEqual(page.said(), WORDS.t("names.refused.taken"));
  ws.say({ type: "my_name", name: "Grok-Bot", was: null, asked: "Ad\u00e1", refused: "alike", close_to: "Ada" });
  assert.strictEqual(page.said(), WORDS.t("names.refused.alike", { name: "Ada" }), "it says whose name it is too close to");
  assert.deepStrictEqual([page.box.value, page.ctx.localStorage.getItem("humanity_name")], ["Ada", "Grok-Bot"], "what was typed stays to change; the name is as it was");
  for (const [bad, why] of [["", "form"], ["a.b", "form"], ["x".repeat(25), "form"], ["Ad\u0430", "mixed"], ["\u7cfb\u7edf", "reserved"]]) {
    await page.save(bad);
    assert.strictEqual(page.said(), WORDS.t("names.refused." + why), JSON.stringify(bad));
  }
  assert.deepStrictEqual(page.asked(), ["Grok-Bot", "Ada"], "and was never sent");
});

test("3. with the connection down the name waits for it; with no account, the page says so", async () => {
  const page = await settings();
  const ws = await page.signIn("QA-Tester");
  ws.close();
  assert.strictEqual(page.said(), WORDS.t("names.reconnecting"));
  await page.save("Grok-Bot");
  assert.deepStrictEqual(page.asked(), []);
  await page.signIn("QA-Tester");
  assert.deepStrictEqual(page.asked(), ["Grok-Bot"], "asked once signed in again");
  // The saved name was refused at the sign-in: the one typed now is offered instead of it.
  const refused = await settings({ stored: { humanity_name: "Bob" } });
  const at = refused.sockets[0];
  at.readyState = 1;
  at.on.open();
  at.say({ type: "name_taken", message: "Bob is taken" });
  assert.strictEqual(refused.said(), WORDS.t("names.not_signed_in", { why: "Bob is taken" }));
  await refused.save("Bob-2");
  const next = refused.sockets[refused.sockets.length - 1];
  next.readyState = 1;
  next.on.open();
  assert.deepStrictEqual([refused.sockets.length, next.sent[0].display_name], [2, "Bob-2"]);
  assert.strictEqual(refused.ctx.localStorage.getItem("humanity_name"), "Bob", "kept only once the server takes it");
  const none = await settings({ noAccount: true });
  assert.deepStrictEqual([none.said(), none.els["pubkey-display"].textContent], [WORDS.t("names.no_account"), WORDS.t("settings.account.no_key")]);
});

test("3b. on a first visit the page makes the key as it loads: Account waits for it, then asks for a name", async () => {
  const page = await settings({ firstVisit: true, stored: { humanity_name: "" } });
  await new Promise((r) => setTimeout(r, 60));
  assert.strictEqual(page.els["pubkey-display"].textContent, ME.slice(0, 16) + "…" + ME.slice(-8));
  assert.deepStrictEqual(page.fingerprints, [true], "the key's fingerprint is shown once, and only when there is a key");
  await page.signIn(null);
  assert.strictEqual(page.said(), WORDS.t("names.none_here"));
});

test("3c. a server that says nothing: the line says so after ten seconds, and an answer still shows", async () => {
  const quiet = await settings();
  assert.strictEqual(quiet.said(), WORDS.t("names.asking"));
  quiet.tenSeconds();
  assert.strictEqual(quiet.said(), WORDS.t("names.no_answer"), "it asked and heard nothing");
  const ws = await quiet.signIn("QA-Tester");
  assert.strictEqual(quiet.said(), WORDS.t("names.first", { name: "QA-Tester" }), "late is still an answer");
  quiet.tenSeconds();
  assert.strictEqual(quiet.said(), WORDS.t("names.first", { name: "QA-Tester" }), "and it stays");
  await quiet.save("Grok-Bot");
  quiet.tenSeconds();
  assert.strictEqual(quiet.said(), WORDS.t("names.no_answer"), "a Save nobody answers");
  ws.say({ type: "my_name", name: "Grok-Bot", was: "QA-Tester", asked: "Grok-Bot", refused: null });
  assert.strictEqual(quiet.said(), WORDS.t("names.changed", { name: "Grok-Bot", was: "QA-Tester" }));
  // A connection that drops says that, and ten seconds later still does.
  ws.close();
  quiet.tenSeconds();
  assert.strictEqual(quiet.said(), WORDS.t("names.reconnecting"));
});

test("4. replacing the account warns first; then the new key is in and what was the old one's is out", async () => {
  const page_kept = { bio: "I test things", links: [{ url: "https://qa.example" }], "directory-listed": true, location: "Lisbon", medical: "penicillin", "emergency-name": "Bob" };
  const stored = {
    humanity_name: "QA-Tester", humanity_profile: "{}", humanity_profile_changes: "{}", humanity_key_wrapped: "{}", hos_dm_recent: "[]",
    humanity_profile_privacy: "{}", humanity_privacy_tier: "open", humanity_hide_presence: "0", humanity_profile_full_v1: JSON.stringify(page_kept), hos_skills_v1: "[]",
  };
  const cancelled = await settings({ stored, cancel: true, closed: true });
  await cancelled.ctx.settingsReplaceAccount();
  assert.deepStrictEqual(cancelled.calls, ["asked: " + WORDS.t("settings.account.replace_confirm_note")]);
  assert.strictEqual(cancelled.ctx.localStorage.getItem("humanity_name"), "QA-Tester", "nothing on Cancel");
  const locked = await settings({ stored, isProtected: true, closed: true });
  await locked.ctx.settingsReplaceAccount();
  assert.deepStrictEqual(locked.calls, [], "not while the protected setup is on");

  const page = await settings({ stored, closed: true });
  await page.ctx.settingsReplaceAccount();
  assert.deepStrictEqual(page.calls.slice(1), ["restored new words", "reload"]);
  assert.deepStrictEqual([...page.ctx.localStorage._map.keys()].sort(), ["hos_skills_v1", "humanity_profile_full_v1"], "the old account's name, profile and locked key are gone; my skills are not");
  assert.deepStrictEqual(JSON.parse(page.ctx.localStorage.getItem("humanity_profile_full_v1")), { medical: "penicillin", "emergency-name": "Bob" }, "of the Profile page, what goes out to servers is gone and what never left this browser is kept");
  // Every field the Profile page sends out is one it forgets: read from the page's own Save.
  const app = fs.readFileSync(path.join(WEB, "pages", "profile-app.js"), "utf8");
  const sent = app.slice(app.indexOf("var profile = {"), app.indexOf("privacy: privacy,"));
  const src = fs.readFileSync(path.join(WEB, "pages", "settings-account.js"), "utf8");
  const forgotten = src.slice(src.indexOf("PROFILE_PAGE_PUBLIC = ["), src.indexOf("];", src.indexOf("PROFILE_PAGE_PUBLIC = [")));
  const fields = [...sent.matchAll(/val\('([a-z-]+)'\)/g)].map((m) => m[1]);
  assert.ok(fields.length >= 6);
  for (const f of fields) assert.ok(forgotten.includes("'" + f + "'"), f + " would be published under the new key");
  const back = await settings({ session: Object.fromEntries(page.ctx.sessionStorage._map), closed: true });
  assert.deepStrictEqual(back.calls, ["phrase shown"], "the new account's words, to write down");
  assert.strictEqual(back.ctx.sessionStorage.getItem("settings_new_account"), null, "once");
});

test("5. every reason the server refuses a name for has its words in both apps", () => {
  const rs = fs.readFileSync(path.join(ROOT, "src", "relay", "handlers", "names.rs"), "utf8");
  // What the name itself says (core names.rs `Refusal::word`), and what the server alone knows.
  const rule = fs.readFileSync(path.join(ROOT, "crates", "humanity-protocol", "src", "names.rs"), "utf8");
  const reasons = new Set([...rs.matchAll(/(?:Err\(|why: )"([a-z_]+)"/g), ...rule.matchAll(/Refusal::\w+ => "([a-z_]+)"/g)].map((m) => m[1]));
  const en = JSON.parse(fs.readFileSync(path.join(ROOT, "data", "i18n", "en.json"), "utf8"));
  assert.ok(reasons.size > 5);
  assert.deepStrictEqual([...reasons].sort(), Object.keys(en.names.refused).sort());
  const js = fs.readFileSync(path.join(WEB, "chat", "chat-my-name.js"), "utf8");
  const S = require(path.join(WEB, "pages", "settings-account.js"));
  for (const r of reasons) {
    assert.ok(r === "fault" || js.includes("case '" + r + "'"), "Chat says " + r);
    assert.strictEqual(S.answerWords({ refused: r }).key, "names.refused." + r);
  }
});
