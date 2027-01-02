// Nobody loses their account on the website (the first-hour walk of 2027-01-01, docs/design/first-hour-2027-01.md
// points 1 and 2), on the real pages in a real browser, on a phone, with a stand-in server that knows names as
// the relay does (src/relay/handlers/names_tests.rs holds the relay to the same answers):
//  1. in an empty browser, "Restore from recovery phrase" on the welcome step opens the box for the 24 words, and
//     the words alone lead into the account under its own name (the link led to the reading page, "There is no
//     channel #restore on this server", and the box wanted a name too);
//  2. an account a server has no name for is asked for one, and is told that it is back;
//  3. whoever picks a name that is taken is told beside the box, before anything is kept; the same when the
//     name goes at the last moment, at the sign-in;
//  4. one window before the first word: a name, and the chat is there with its message box, nothing over it.
//     The line over the box stays until the 24 words are saved: Later makes it small, a reload keeps it,
//     "I have saved them" takes it away;
//  5. the welcome step speaks the browser's language, and leaves a language somebody chose;
//  6. the whole way at once: a name, the chat, a first line that waits for the server's minute, counts down, outlives a
//     reload and is posted once by itself.
//
// Run: node --test scripts/tests/newcomer-way-back-web.test.js (in `just rig-tests`). HOS_WEB_DIR points it at
// another copy of web/. Seen red 2027-01-01 on the website as it was, all four: "never
// seen: /chat#restore; the page is /chat/read#restore"; and with that link mended, each for its own reason:
// 1 "never seen: the account, under its name", 2 "never seen: the welcome step again", 3 "never seen: the reason
// beside the box; the page is /chat". Tests 4 and 5, on the
// website before the one window (2027-01-01): 4 "never seen: the chat, with its line", 5 "never seen: the
// welcome step in French"; and 4 with the browser's card not waiting: "said once, not twice". 6, with the
// line never sent again: "never seen: the line at the server"; with it not kept over a reload: "never seen: the line
// again after a reload, still counting". The yes of test 4, with joining keeping none (2027-01-02): "joining is the yes, kept in this browser".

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
    addEventListener() {}
    removeEventListener() {}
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
    for (let i = 0; i < 2400; i++) {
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

test("1. the 24 words alone lead back into the account, under its name", { skip, timeout: 300000 }, async () => {
  const maria = await somebody();
  const p = await phone(serverThat({ [maria.key]: "Maria-Lopez" }));
  await comeBack(p, maria.words);
  await p.until(() => document.getElementById("account-name").textContent === "Maria-Lopez", "the account, under its name");
  const [signedIn, saved, isNew, line] = await p.run(() => [window.signedIn, localStorage.getItem("humanity_name"), HosKey.isNew(), !!document.getElementById("save-words")]);
  assert.deepStrictEqual(signedIn, [[maria.key, "Maria-Lopez"]]);
  assert.deepStrictEqual([saved, isNew, line], ["Maria-Lopez", false, false], "known again, and not met as somebody new: they have the words");
  await p.close();
});

test("2. an account this server has no name for is asked for one", { skip, timeout: 300000 }, async () => {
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

test("3. a taken name is said beside the box before anything is kept, and then the chat opens", { skip, timeout: 300000 }, async () => {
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
  await p.until(() => location.pathname === "/chat" && !!document.getElementById("save-words"), "the chat");
  assert.strictEqual((await p.run(() => window.signedIn))[0][1], "Maria-9");
  await p.close();
});

test("4. one window before the first word, and a line that stays until the 24 words are saved", { skip, timeout: 300000 }, async () => {
  const p = await phone(serverThat({}));
  await p.go("/start?welcome=1&return=/chat");
  await p.until(() => !document.getElementById("fd-welcome").hidden && !!window.HosNames, "the welcome step");
  await p.run(() => { const n = document.getElementById("fd-welcome-name"); n.value = "Maria 9"; n.dispatchEvent(new Event("input")); });
  assert.strictEqual(await p.run(() => document.getElementById("fd-welcome-error").textContent), EN.names.will_be.replace("{{name}}", "Maria-9"), "how the name will be written, while it is typed");
  // How old one must be stands over the box, its number filled in; joining is the yes (GitHub #285; scripts/tests/age-line-web.test.js).
  const age = require("../../data/rules/age.json").to_join;
  assert.strictEqual(await p.run(() => document.querySelector(".fd-welcome-age").textContent), EN.rules.age_line.replace("{{age}}", age), "how old one must be");
  assert.strictEqual(await p.run(() => localStorage.getItem("humanity_old_enough")), null, "nobody said yes yet");
  await join(p, "Maria 9");
  const box = () => { const r = document.getElementById("msg-input").getBoundingClientRect(); const e = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2); return !!e && e.id === "msg-input"; };
  await p.until(() => location.pathname === "/chat" && !!document.getElementById("save-words"), "the chat, with its line");
  assert.strictEqual(await p.run(() => localStorage.getItem("humanity_old_enough")), String(age), "joining is the yes, kept in this browser");
  await new Promise((r) => setTimeout(r, 2500)); // whatever would still open
  assert.deepStrictEqual([await p.run(box), await p.run(() => HosKey.isNew())], [true, false], "the message box is there to write in, and nothing stands over it");
  const line = () => p.run(() => { const l = document.getElementById("save-words"); return l && l.textContent; });
  const W = EN.save_words;
  assert.strictEqual(await line(), W.line + W.show + W.later);
  assert.strictEqual(await p.run(() => !!document.getElementById("storage-card")), false, "said once, not twice");
  const press = (key) => p.run((t) => [...document.querySelectorAll("#save-words button")].find((b) => b.textContent === t).click(), W[key]);
  await press("later");
  assert.strictEqual(await line(), W.short, "Later leaves a small one");
  await p.go("/chat");
  await p.until((t) => (document.getElementById("save-words") || {}).textContent === t, "the small line after a reload", W.short);
  await press("short");
  await p.until(() => !!document.querySelector("#sp-phrase-cover button"), "the 24 words, covered");
  // Shown while the button is held for three seconds, as a person holds it.
  const words = await p.run(() => generateMnemonic());
  assert.strictEqual(words.split(" ").length, 24);
  await p.until((all) => {
    // A cover drawn again has a new button, and whoever held the old one presses again.
    const cover = document.getElementById("sp-phrase-cover"), button = cover.querySelector("button");
    if (button && !button.heldByTest) { button.heldByTest = true; button.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, button: 0, pointerId: 1, isPrimary: true })); }
    return all.split(" ").every((w) => cover.textContent.includes(w));
  }, "their own 24 words", words);
  assert.strictEqual(await line(), W.short, "looking at them is not saving them");
  await p.run(() => document.querySelector(".phrase-cover-save").click());
  assert.strictEqual(await line(), null, "saved: the line is gone");
  await p.go("/chat");
  await p.until(() => window.signedIn.length === 1 && document.getElementById("account-name").textContent === "Maria-9", "signed in again");
  assert.strictEqual(await line(), null, "and stays gone");
  await p.close();
});

test("5. the welcome step speaks the browser's language, and leaves the one somebody chose", { skip, timeout: 300000 }, async () => {
  const words = (code) => require(path.join(__dirname, "..", "..", "data", "i18n", code + ".json")).front_door.welcome_title;
  const says = (t) => document.getElementById("fd-welcome-h").textContent === t;
  const p = await phone('Object.defineProperty(navigator, "languages", { get: () => ["fr-CA", "en-US"] });');
  await p.go("/start?welcome=1");
  await p.until(says, "the welcome step in French", words("fr"));
  await p.run(() => localStorage.setItem("humanity_language", "en"));
  await p.go("/start?welcome=1");
  await p.until(() => !document.getElementById("fd-welcome").hidden, "the welcome step");
  await new Promise((r) => setTimeout(r, 1000));
  assert.ok(await p.run(says, words("en")), "English was chosen, and stays");
  await p.close();
});

/** The stand-in server's main room: it takes the first line of this browser `waits` seconds after it first came, says so until then
 *  as the relay does (src/relay/handlers/chat_gate.rs `tell_wait`), and keeps what it took. Kept over a reload as a server's is. */
function room_(waits) {
  const kept = () => JSON.parse(sessionStorage.getItem("the_server") || '{"lines":[],"tries":[]}');
  const real = window.fetch;
  window.fetch = async (url, how) => (String(url).startsWith("/api/messages") ? new Response(JSON.stringify({ messages: kept().lines, cursor: 0 }), { headers: { "content-type": "application/json" } }) : real(url, how));
  const send = window.WebSocket.prototype.send;
  window.WebSocket.prototype.send = function (text) {
    const m = JSON.parse(text);
    send.call(this, text);
    if (m.type === "identify") this.say({ type: "channel_list", channels: [{ id: "general", name: "general", read_level: "anyone", post_level: "members" }] });
    if (m.type === "dm_fetch") this.say({ type: "dm_batch", to: m.from, ref: m.ref, messages: [], done: true });
    if (m.type !== "chat") return;
    const s = kept();
    s.tries.push([Date.now(), text]);
    const left = Math.ceil(waits - (Date.now() - s.tries[0][0]) / 1000);
    if (left > 0) this.say({ type: "chat_refused", to: m.from, timestamp: m.timestamp, reason: "new_account_wait", wait_s: left });
    else { s.lines.push(m); this.say(m); }
    sessionStorage.setItem("the_server", JSON.stringify(s));
  };
}

test("6. a newcomer's first words wait for the server's minute and go by themselves, over a reload too", { skip, timeout: 90000 }, async () => {
  const p = await phone(serverThat({}) + `(${room_})(9);`);
  await p.go("/start?welcome=1&return=/chat");
  await p.until(() => !document.getElementById("fd-welcome").hidden && !!window.HosNames, "the welcome step");
  await join(p, "Maria-9");
  await p.until(() => location.pathname === "/chat" && window.signedIn.length === 1 && activeChannel === "general" && channelList.length === 1, "the room");
  await p.run(() => { document.getElementById("msg-input").value = "Hello, I am new here"; return sendMessage(); });
  const said = () => [...document.querySelectorAll("#messages .message[data-from]")].map((m) => [m.textContent.includes("Hello, I am new here"), (m.querySelector(".line-status") || {}).textContent || null, m.classList.contains("line-not-sent"), !!m.querySelector(".sent-mark")]);
  const counts = () => { const s = document.querySelector("#messages .line-status"); const n = s && /^Sends by itself in (\d+) s$/.exec(s.textContent); return n ? Number(n[1]) : 0; };
  await p.until(() => { const s = document.querySelector("#messages .line-status"); return !!s && /^Sends by itself in \d+ s$/.test(s.textContent); }, "the seconds under the line");
  const first = await p.run(counts);
  await new Promise((r) => setTimeout(r, 2200));
  const later = await p.run(counts);
  assert.ok(first <= 10 && later > 0 && later <= first - 2, `it counts down: ${first}, then ${later}`);
  await p.go("/chat");
  await p.until(() => { const s = document.querySelector("#messages .line-status"); return !!s && /^Sends by itself in \d+ s$/.test(s.textContent); }, "the line again after a reload, still counting");
  assert.strictEqual(await p.run(() => document.querySelectorAll("#messages .message[data-from]").length), 1);
  await p.until(() => !!document.querySelector("#messages .message[data-from] .sent-mark"), "the line at the server");
  assert.deepStrictEqual(await p.run(said), [[true, null, false, true]], "posted once, and nothing red");
  const [tries, lines, tab] = await p.run(() => { const s = JSON.parse(sessionStorage.getItem("the_server")); return [s.tries, s.lines.length, sessionStorage.getItem("humanity_lines_waiting")]; });
  assert.deepStrictEqual([tries.length, tries[0][1] === tries[1][1], lines, tab], [2, true, 1, null], "asked twice with the same signed line, and the tab keeps nothing");
  await p.close();
});
