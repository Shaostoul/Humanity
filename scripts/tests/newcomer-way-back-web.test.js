// Nobody loses their account on the website (the first-hour walk of 2027-01-01, docs/design/first-hour-2027-01.md
// points 1 and 2), on the real pages in a real browser, on a phone, with a stand-in server that knows names as
// the relay does (src/relay/handlers/names_tests.rs holds the relay to the same answers):
//  1. in an empty browser, "Restore from recovery phrase" on the welcome step opens the box for the 24 words, and
//     the words alone lead into the account under its own name (the link led to the reading page, "There is no
//     channel #restore on this server", and the box wanted a name too);
//  2. an account a server has no name for is asked for one, and is told that it is back;
//  3. whoever picks a name that is taken is told beside the box, before anything is kept, and once in the chat
//     sees their 24 words; the same when the name goes at the last moment, at the sign-in;
//  4. a new account's 24 words are shown until they were, however often the page is loaded before that, and
//     "Skip intro" stops at them once (they were shown after the first connect only).
//
// Run: node --test scripts/tests/newcomer-way-back-web.test.js (in `just rig-tests`). HOS_WEB_DIR points it at
// another copy of web/. Seen red 2027-01-01 on the website as it was, all four: "never
// seen: /chat#restore; the page is /chat/read#restore"; and with that link mended, each for its own reason:
// 1 "never seen: the account, under its name", 2 "never seen: the welcome step again", 3 "never seen: the reason
// beside the box; the page is /chat", 4 "still new on /settings, and at its second connect".

"use strict";

const { test } = require("node:test");
const assert = require("node:assert");
const path = require("node:path");
const PW = require("../phone-web.js");
const { findBrowser } = require("../browser-webrtc.js");

const EN = require(path.join(__dirname, "..", "..", "data", "i18n", "en.json"));
const skip = findBrowser() ? false : "no Chrome or Edge on this machine";
let server, browser;
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** The stand-in server, run in the page before its own scripts: `names` is who goes by what (key to name), `gone`
 *  the names that go at the last moment. It answers GET /api/names/<name> and a sign-in as the relay does. */
function server_(names, gone) {
  const taken = (name, key) => Object.entries(names).some(([k, n]) => k !== key && n.toLowerCase() === name.toLowerCase());
  const real = window.fetch;
  window.fetch = async (url, how) => {
    const u = String(url);
    if (!u.startsWith("/api/names/")) return real(url, how);
    const name = decodeURIComponent(u.slice(11));
    return new Response(JSON.stringify({ name, refused: taken(name, "") ? "taken" : null, close_to: null }), { headers: { "content-type": "application/json" } });
  };
  window.signedIn = [];
  window.WebSocket = class {
    constructor() { this.readyState = 0; setTimeout(() => { this.readyState = 1; if (this.onopen) this.onopen({}); }, 10); }
    close() { this.readyState = 3; }
    say(o) { setTimeout(() => { if (this.onmessage) this.onmessage({ data: JSON.stringify(o) }); }, 10); }
    send(text) {
      const m = JSON.parse(text);
      if (m.type !== "identify") return;
      const offered = m.display_name === "Anonymous" ? null : m.display_name;
      const name = names[m.public_key] || offered;
      if (!names[m.public_key] && name && (taken(name, m.public_key) || gone.includes(name))) return this.say({ type: "name_taken", message: "The name is taken." });
      window.signedIn.push([m.public_key, name]);
      this.say({ type: "peer_list", peers: [{ public_key: m.public_key, display_name: name || "Anonymous", role: "", status: "online" }] });
      this.say({ type: "my_name", to: m.public_key, name, was: null, asked: null, refused: null, close_to: null });
    }
  };
  window.WebSocket.OPEN = 1;
}
const serverThat = (names, gone) => `(${server_})(${JSON.stringify(names)}, ${JSON.stringify(gone || [])});`;

/** Somebody's account: their 24 words and their public key, made in a browser of their own. */
async function somebody() {
  const p = await phone();
  await p.go("/chat#restore");
  await p.until(() => typeof publicKeyOf === "function" && typeof generateMnemonic === "function" && !!window.HosKey, "the chat");
  const who = await p.run(async () => { const seed = new Uint8Array(32).fill(7); HosKey.store(seed); return { words: await generateMnemonic(), key: await publicKeyOf(seed) }; });
  await p.close();
  assert.strictEqual(who.words.split(" ").length, 24);
  return who;
}

/** One phone with an empty browser, and what it is asked to do: go to an address, run something there. */
async function phone(before) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { browserContextId } = await browser.cdp("Target.createBrowserContext", {});
  const { targetId } = await browser.cdp("Target.createTarget", { url: "about:blank", browserContextId });
  const { sessionId } = await browser.cdp("Target.attachToTarget", { targetId, flatten: true });
  await browser.cdp("Page.enable", {}, sessionId);
  await browser.cdp("Emulation.setDeviceMetricsOverride", { width: 412, height: 915, deviceScaleFactor: 1, mobile: true }, sessionId);
  if (before) await browser.cdp("Page.addScriptToEvaluateOnNewDocument", { source: before }, sessionId);
  const run = (fn, ...args) => PW.run(browser.cdp, sessionId, fn, ...args);
  /** Wait, over page loads, until `is` is true in the page. */
  const until = async (is, what, ...args) => {
    for (let i = 0; i < 200; i++) {
      try { if (await run(is, ...args)) return; } catch (e) { /* a page between two loads */ }
      await new Promise((r) => setTimeout(r, 50));
    }
    assert.fail(`never seen: ${what}; the page is ${await run(() => location.href)}`);
  };
  const go = async (to) => {
    await browser.cdp("Page.navigate", { url: `http://127.0.0.1:${server.address().port}${to}` }, sessionId);
    await until((at) => location.pathname === at && document.readyState === "complete", to, to.split(/[?#]/)[0]);
  };
  return { run, until, go, close: () => browser.cdp("Target.disposeBrowserContext", { browserContextId }) };
}

/** From the welcome step to the account, with the 24 words alone. */
async function comeBack(p, words) {
  await p.go("/start?welcome=1&return=/chat");
  await p.until(() => !document.getElementById("fd-welcome").hidden, "the welcome step");
  await p.run(() => document.querySelector('#fd-welcome a[href="/chat#restore"]').click());
  await p.until(() => location.pathname === "/chat" && !!document.getElementById("lr-words"), "the box for the 24 words");
  await p.run((w) => {
    const box = document.getElementById("lr-words");
    box.value = w;
    box.dispatchEvent(new Event("input"));
    document.getElementById("lr-seed-submit").click();
  }, words);
}

test("1. the 24 words alone lead back into the account, under its name", { skip, timeout: 90000 }, async () => {
  const maria = await somebody();
  const p = await phone(serverThat({ [maria.key]: "Maria-Lopez" }));
  await comeBack(p, maria.words);
  await p.until(() => document.getElementById("account-name").textContent === "Maria-Lopez", "the account, under its name");
  const [signedIn, saved, unseen, guide] = await p.run(() => [window.signedIn, localStorage.getItem("humanity_name"), HosKey.phraseUnseen(), !!document.getElementById("onboarding-overlay")]);
  assert.deepStrictEqual(signedIn, [[maria.key, "Maria-Lopez"]]);
  assert.deepStrictEqual([saved, unseen, guide], ["Maria-Lopez", false, false], "known again, and not met as somebody new");
  await p.close();
});

test("2. an account this server has no name for is asked for one", { skip, timeout: 90000 }, async () => {
  const maria = await somebody();
  const p = await phone(serverThat({}));
  await comeBack(p, maria.words);
  await p.until(() => location.pathname === "/start" && !!(document.getElementById("fd-welcome-error") || {}).textContent, "the welcome step again");
  assert.deepStrictEqual(await p.run(() => [document.getElementById("fd-welcome-name").value, document.getElementById("fd-welcome-error").textContent, localStorage.getItem("humanity_name")]),
    ["", EN.front_door.welcome_unnamed, null]);
  await join(p, "Maria-Lopez");
  await p.until(() => location.pathname === "/chat" && document.getElementById("account-name").textContent === "Maria-Lopez", "the chat, under the name just chosen");
  assert.deepStrictEqual(await p.run(() => window.signedIn), [[maria.key, "Maria-Lopez"]], "the same account");
  await p.close();
});

/** Type a name on the welcome step and press Join. */
const join = (p, name) => p.run((n) => {
  document.getElementById("fd-welcome-name").value = n;
  document.getElementById("fd-welcome-join").click();
}, name);

test("3. a taken name is said beside the box before anything is kept, and the 24 words follow", { skip, timeout: 90000 }, async () => {
  const p = await phone(serverThat({ ab12: "Maria-Lopez" }, ["Maria-8"]));
  await p.go("/start?welcome=1&return=/chat");
  await p.until(() => !document.getElementById("fd-welcome").hidden, "the welcome step");
  const why = (name) => EN.names.new_taken.replace("{{name}}", name);
  const told = (text) => location.pathname === "/start" && document.getElementById("fd-welcome-error").textContent === text;
  await join(p, "Maria Lopez");
  await p.until(told, "the reason beside the box", why("Maria-Lopez"));
  assert.deepStrictEqual(await p.run(() => [document.getElementById("fd-welcome-name").value, document.getElementById("fd-welcome-join").disabled, Object.keys(localStorage).filter((k) => /^humanity_(name|key|phrase)/.test(k))]),
    ["Maria-Lopez", false, []], "the name stands there to be changed, and nothing was kept");
  // Free when asked about, gone at the sign-in: back beside the box, the account kept and still new.
  await join(p, "Maria-8");
  await p.until(told, "the reason beside the box, after the sign-in", why("Maria-8"));
  await join(p, "Maria-9");
  await p.until(() => location.pathname === "/chat" && !!document.querySelector("#onboarding-overlay #ob-skip"), "the guide");
  await p.run(() => document.querySelector("#ob-skip").click());
  await p.until(() => !!document.querySelector("#ob-phrase-cover button"), "the 24 words, covered");
  // Shown while the button is held for three seconds, as a person holds it.
  await p.run(() => document.querySelector("#ob-phrase-cover button").dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, button: 0, pointerId: 1, isPrimary: true })));
  const words = await p.run(() => generateMnemonic());
  assert.strictEqual(words.split(" ").length, 24);
  await p.until((all) => all.split(" ").every((w) => document.getElementById("ob-phrase-cover").textContent.includes(w)), "their own 24 words", words);
  assert.strictEqual((await p.run(() => window.signedIn))[0][1], "Maria-9");
  await p.close();
});

test("4. the 24 words are shown until they were, and skipping stops at them", { skip, timeout: 60000 }, async () => {
  const p = await phone();
  await p.go("/chat#restore"); // the chat itself, with no account yet and nothing connecting
  await p.until(() => typeof showOnboardingWizard === "function" && !!window.HosKey, "the chat");
  assert.strictEqual(await p.run(async () => { HosKey.make(); return (await getOrCreateIdentity()).isNew; }), true);
  for (const where of ["/settings", "/chat#restore"]) {
    await p.go(where);
    await p.until(() => typeof getOrCreateIdentity === "function" && !!window.HosKey, where);
    assert.strictEqual(await p.run(async () => { await getOrCreateIdentity(); return (await getOrCreateIdentity()).isNew; }), true, `still new on ${where}, and at its second connect`);
  }
  const grid = () => /\b24\b/.test((document.getElementById("onboarding-overlay") || { textContent: "" }).textContent) && !!document.querySelector("#onboarding-overlay #ob-skip");
  await p.run(() => { showOnboardingWizard(Array(24).fill("word").join(" ")); });
  await p.until(() => !!document.querySelector("#onboarding-overlay #ob-skip"), "the guide");
  const first = await p.run(() => document.getElementById("onboarding-overlay").textContent);
  await p.run(() => { showOnboardingWizard(Array(24).fill("word").join(" ")); });
  assert.strictEqual(await p.run(() => document.querySelectorAll("#onboarding-overlay").length), 1, "a reconnect opens no second guide");
  await p.run(() => document.querySelector("#ob-skip").click());
  await p.until(grid, "the 24 words");
  const second = await p.run(() => document.getElementById("onboarding-overlay").textContent);
  assert.notStrictEqual(second, first);
  assert.strictEqual(await p.run(() => HosKey.phraseUnseen()), true, "still unseen while they stand there");
  await p.run(() => document.querySelector("#ob-skip").click());
  assert.deepStrictEqual(await p.run(() => [!!document.getElementById("onboarding-overlay"), HosKey.phraseUnseen()]), [false, false]);
  await p.run(() => { showOnboardingWizard(Array(24).fill("word").join(" ")); });
  assert.strictEqual(await p.run(() => !!document.getElementById("onboarding-overlay")), false, "once seen, it does not come back");
  // An account brought here with its words is not new.
  assert.strictEqual(await p.run(async () => { HosKey.make(); HosKey.store(new Uint8Array(32).fill(7)); return (await getOrCreateIdentity()).isNew; }), false);
  await p.close();
});
