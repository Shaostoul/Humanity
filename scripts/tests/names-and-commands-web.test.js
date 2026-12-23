// Who you are on the website, and what a typed command does (2026-12-21, GitHub #87, #89 and #91;
// docs/design/accounts-on-a-server.md 2.7), run under Node:
//
//   node --test scripts/tests/names-and-commands-web.test.js      (in `just rig-tests`)
//
//  1. The server's `my_name` is who this page is: kept, and named in the message box before a post.
//  2. A change made elsewhere is said here; a refusal only where it was asked for.
//  3. A command in a room goes to the server as itself and draws no line of mine; one that does not
//     exist goes nowhere, and says so.
//  4. In a direct message, a group or an organisation's chat no command is sent as words.
//  5. A path or a lone slash is words. A thread reply that is a command is no reply.
//  6. /help opens the help window wherever it is typed; the server is asked only while the list is
//     missing.
//  7. The quick actions offer only commands that exist, and the help is the one list.
//
// Seen red 2026-12-21, each with its own line taken out of a copy of web/ (HOS_WEB_DIR): app.js's
// `case 'my_name'` (1: the message box says "Message #global"); sendMessage's takeRoomCommand (3: a
// line of mine drawn for /users, /me sent); chat-ui.js's stopPrivateCommand (4, the direct message:
// "/users" was routed to Bea); chat-groups-p2p.js's (4, the group: posted); sendThreadReply's (5).
"use strict";
const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const { loadChat, settle, ROOT, WEB } = require("./chat-send-harness.js");
const LIST = JSON.parse(fs.readFileSync(path.join(ROOT, "data", "chat_commands.json"), "utf8"));
const WORDS = require("./words.js");

/** The chat, signed in as QA-Tester in #global, with the list of commands here; `drawn` the lines of mine. */
async function signedIn(name = "QA-Tester") {
  const page = loadChat();
  page.ctx.fetch = async (url) => ({ ok: true, json: async () => (String(url).includes("chat_commands") ? LIST : {}) });
  await settle(); // the page's own ask, at its load, was answered with no list
  await vm.runInContext("HosChatCommands.load()", page.ctx);
  page.drawn = [];
  page.ctx.addChatMessage = (who, words) => page.drawn.push(words);
  page.set("identityConfirmed = true; myKey = 'me'; channelList = [{ id: 'global', name: 'global' }]; activeChannel = 'global';");
  page.told = (msg) => { page.notices.length = 0; vm.runInContext("(m) => handleMessage(m)", page.ctx)(Object.assign({ type: "my_name", name: null, was: null, asked: null, refused: null }, msg)); };
  page.told({ name });
  page.sent.length = 0;
  return page;
}

test("1. the server says who I am, and the message box names me before I post", async () => {
  const page = await signedIn();
  assert.strictEqual(vm.runInContext("myName", page.ctx), "QA-Tester");
  assert.strictEqual(page.input.placeholder, "Post as QA-Tester in #global");
  assert.strictEqual(page.ctx.localStorage.getItem("humanity_name"), "QA-Tester");
  assert.deepStrictEqual(page.notices, [], "signing in as myself is not news");
  // Entered under another name: the server knows this key already, and the page says so.
  page.set("nameEntered = 'Grok-Bot';");
  page.told({ name: "QA-Tester" });
  assert.deepStrictEqual(page.notices, [WORDS.t("names.known_as", { name: "QA-Tester" })]);
});

test("2. a change made on another page is said here; a no only where it was asked", async () => {
  const page = await signedIn();
  page.told({ name: "Grok-Bot", was: "QA-Tester", asked: "Grok-Bot" });
  assert.strictEqual(page.input.placeholder, "Post as Grok-Bot in #global");
  assert.deepStrictEqual(page.notices, [WORDS.t("names.changed", { name: "Grok-Bot", was: "QA-Tester" })]);
  page.told({ name: "Grok-Bot", asked: "Ada", refused: "taken" });
  assert.deepStrictEqual(page.notices, [], "asked in Settings, answered in Settings");
  await page.type("/nick Ada");
  page.told({ name: "Grok-Bot", asked: "Ada", refused: "taken" });
  assert.deepStrictEqual(page.notices, [WORDS.t("names.refused.taken")]);
  await page.type("/nick Ad\u00e1");
  page.told({ name: "Grok-Bot", asked: "Ad\u00e1", refused: "alike", close_to: "Ada" });
  assert.deepStrictEqual(page.notices, [WORDS.t("names.refused.alike", { name: "Ada" })], "it says whose name it is too close to");
  assert.strictEqual(vm.runInContext("myName", page.ctx), "Grok-Bot", "a no changes nothing");
});

test("3. a command in a room is sent as itself and drawn as nothing; an unknown one goes nowhere", async () => {
  const page = await signedIn();
  await page.type("/users");
  assert.deepStrictEqual(page.sent.map((m) => [m.type, m.content]), [["chat", "/users"]]);
  assert.deepStrictEqual(page.drawn, [], "no line of mine for a command");
  assert.strictEqual(page.input.value, "", "and the box is empty");
  page.sent.length = 0;
  for (const line of ["/me waves", "/bio I test things", "/hepl"]) {
    page.notices.length = 0;
    await page.type(line);
    assert.deepStrictEqual(page.notices, [WORDS.t("chat.commands.unknown")], line);
  }
  assert.deepStrictEqual([page.sent, page.drawn], [[], []], "nothing sent, nothing drawn");
  // The list did not load: the server is asked, and it never posts one either.
  const without = loadChat();
  without.set("identityConfirmed = true; activeChannel = 'global'; channelList = [{ id: 'global', name: 'global' }];");
  await without.type("/hepl");
  assert.deepStrictEqual(without.sent.filter((m) => m.type === "chat").map((m) => m.content), ["/hepl"]);
});

test("4. a command typed to a person, a group or an organisation is stopped, and stays in the box", async () => {
  for (const open of ["activeDmPartner = 'bea';", "window.activeP2pGroup = { id: 'g1', name: 'Hikers', epoch: 1, epochKey: 'K' };"]) {
    const page = await signedIn();
    page.posted.length = 0;
    page.set(open);
    for (const line of ["/users", "/nick Ada", "/me waves"]) {
      page.notices.length = 0;
      await page.type(line);
      assert.deepStrictEqual(page.notices, [WORDS.t("chat.commands.not_here")], open + " " + line);
      assert.strictEqual(page.input.value, line, "still there to change");
    }
    assert.deepStrictEqual([page.sent, page.routed, page.posted.filter((p) => p.includes("/users") || p.includes("waves"))], [[], [], []], open);
  }
  // An organisation's composer is over these (chat-orgs.js, not loaded here): the same two asks first.
  const orgs = fs.readFileSync(path.join(WEB, "chat", "chat-orgs.js"), "utf8");
  const send = orgs.slice(orgs.indexOf("sendMessage = async function"));
  assert.ok(send.indexOf("takeWebsiteCommand(text) || stopPrivateCommand(text)) return;") < send.indexOf("sendToOrgChat(text)"), "asked before anything is sent");
});

test("5. a path is words, and a command is never a thread's reply", async () => {
  const page = await signedIn();
  for (const line of ["/uploads/1_a.png", "/home/me is where it is", "/ so it goes"]) {
    page.sent.length = 0;
    await page.type(line);
    assert.deepStrictEqual(page.sent.filter((m) => m.type === "chat").map((m) => m.content), [line]);
  }
  page.sent.length = 0;
  page.set("currentThread = { from: 'bea', author: 'Bea', timestamp: 5, body: 'hello' };");
  for (const [line, goes] of [["/users", ["/users"]], ["/me waves", []]]) {
    page.sent.length = 0;
    page.thread.value = line;
    await vm.runInContext("sendThreadReply()", page.ctx);
    await settle();
    assert.deepStrictEqual(page.sent.map((m) => m.content), goes);
    assert.ok(page.sent.every((m) => !m.reply_to), "no reply");
  }
});

test("6. /help opens the help window, in a room and to a person", async () => {
  for (const open of ["", "activeDmPartner = 'bea';"]) {
    const page = await signedIn();
    const window_ = page.ctx.document.getElementById("help-modal-overlay");
    page.set(open);
    await page.type("/Help");
    assert.ok(window_.classList.contains("open"), "open: " + open);
    assert.deepStrictEqual([page.input.value, page.sent, page.drawn, page.notices], ["", [], [], []], open);
  }
  const without = loadChat();
  without.set("identityConfirmed = true; activeChannel = 'global'; channelList = [{ id: 'global', name: 'global' }];");
  await without.type("/help");
  assert.deepStrictEqual(without.sent.filter((m) => m.type === "chat").map((m) => m.content), ["/help"], "no list here: the server's own answer");
});

test("7. the quick actions offer only commands there are, and both pages draw the one list", () => {
  const every = new Set(LIST.groups.flatMap((g) => g.commands.map((c) => c.cmd)));
  const palette = JSON.parse(fs.readFileSync(path.join(ROOT, "data", "commands.json"), "utf8"));
  const offered = palette.categories.flatMap((c) => c.items).filter((i) => i.cmd).map((i) => i.cmd.trim());
  assert.ok(offered.length > 10);
  assert.deepStrictEqual(offered.filter((c) => !every.has(c)), [], "no such command");
  // The website's own are what chat-ui.js does.
  const ui = fs.readFileSync(path.join(WEB, "chat", "chat-ui.js"), "utf8");
  const own = ui.slice(ui.indexOf("function takeWebsiteCommand("), ui.indexOf("// The composer: a claim"));
  for (const c of LIST.groups.find((g) => g.id === "website").commands) assert.ok(own.includes("'" + c.cmd + "'") || own.includes("'" + c.cmd + " '"), c.cmd + " is done by the website");
  const app = fs.readFileSync(path.join(WEB, "chat", "app.js"), "utf8");
  for (const c of LIST.groups.find((g) => g.id === "scratchpad").commands) assert.ok(app.includes("case '" + c.cmd + "'"), c.cmd + " is done by the scratch pad");
  for (const page of ["chat/index.html", "pages/settings.html"]) {
    const html = fs.readFileSync(path.join(WEB, page), "utf8");
    assert.ok(html.includes("data-chat-commands") && html.includes("/shared/chat-commands.js?v="), page + " draws the list");
    const named = [...html.matchAll(/<code>(\/[a-z-]+)/g)].map((m) => m[1]);
    assert.ok(named.length < 5 && named.every((c) => every.has(c)), page + " keeps no list of its own: " + named);
  }
});
