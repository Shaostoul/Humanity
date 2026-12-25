// A LINE GOES WHERE IT WAS WRITTEN, AND IS DRAWN THERE ONCE (2026-12-25, BUG-749 and BUG-752 in docs/BUGS.md):
// the website's chat scripts as in the browser (chat-send-harness.js), held at each wait between Send and the
// socket (the recovery-phrase check, their key card, the seal, the signature) while another conversation opens.
// Run: node --test scripts/tests/send-target-web.test.js   (in `just rig-tests`)
"use strict";
const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const { loadChat, settle, WEB } = require("./chat-send-harness.js");

/** Ann's page with the conversation `where` open; `hold(name)` makes that function wait until `let(name)`. */
function page(where) {
  const p = loadChat();
  const doors = new Map();
  p.sealed = [];
  p.drawn = [];
  Object.assign(p.ctx, {
    recoveryPhraseGuardStops: async () => false,
    getPeerEcdhPublic: () => "their key",
    pqSignChatMessage: async () => "signed",
    pqBuildDmPuts: async (text, to, ts) => {
      p.sealed.push([to, text]);
      return to ? { recipientPut: { type: "dm_put", to, content: text }, selfPut: { type: "dm_put", to: "me", content: text }, inner: { from: "me", to, ts, text } } : null;
    },
    addDmMessage: (author, body, ts, from, to) => p.drawn.push(["dm:" + to, body]),
    addChatMessage: (author, body) => p.drawn.push(["on screen", body]),
    upsertDmConversation: () => {},
  });
  p.open = (to) => p.set(to.startsWith("#")
    ? `activeDmPartner = null; activeDmPartnerName = ''; activeChannel = ${JSON.stringify(to.slice(1))};`
    : `activeDmPartner = ${JSON.stringify(to)}; activeDmPartnerName = ${JSON.stringify(to)};`);
  p.set("ws._identityAccepted = true; identityConfirmed = true;");
  p.hold = (name) => {
    const real = p.ctx[name];
    p.ctx[name] = (...a) => new Promise((go) => doors.set(name, () => go(real(...a))));
  };
  p.go = async (name) => { doors.get(name)(); await settle(); };
  // Send pressed; not awaited, since a held wait below ends only when the test lets it.
  p.send = async (text) => { p.input.value = text; p.set("sendMessage()"); await settle(); };
  p.open(where);
  return p;
}
const texts = (p, type) => p.sent.filter((m) => m.type === type).map((m) => [m.to || m.channel, m.content]);

test("a message goes to the person it was written to, whoever is opened while it waits", async () => {
  for (const door of ["recoveryPhraseGuardStops", "pqBuildDmPuts"]) {
    for (const other of ["cy", "#garden"]) {
      const p = page("bea");
      p.hold(door);
      await p.send("for Bea alone");
      p.open(other);
      p.input.value = "begun to somebody else";
      await p.go(door);
      assert.deepEqual(texts(p, "chat"), [], `${door}, then ${other}: never posted in a room`);
      assert.deepEqual(p.sealed, [["bea", "for Bea alone"]], `${door}, then ${other}: sealed to Bea`);
      assert.deepEqual(texts(p, "dm_put").filter(([to]) => to !== "me"), [["bea", "for Bea alone"]], `${door}, then ${other}: sent to Bea`);
      assert.deepEqual(p.drawn, [], `${door}, then ${other}: not drawn in what is open now`);
      assert.equal(p.input.value, "begun to somebody else", "and what was typed since stays");
    }
  }
});

test("waiting for their key card: it goes to them, not to whoever was opened meanwhile", async () => {
  const p = page("bea");
  let here = null;
  p.ctx.getPeerEcdhPublic = () => null;
  p.ctx.hosKeyCards = { ensure: (who) => new Promise((go) => { here = () => go("the key of " + who); }), say() {}, onConversationOpened() {} };
  await p.send("for Bea alone");
  p.open("cy");
  here();
  await settle();
  assert.deepEqual(p.sealed, [["bea", "for Bea alone"]]);
  assert.deepEqual(p.drawn, []);
});

test("a line for a room goes to that room, whichever is opened while it is signed", async () => {
  for (const door of ["recoveryPhraseGuardStops", "pqSignChatMessage"]) {
    for (const other of ["#garden", "bea"]) {
      const p = page("#general");
      p.hold(door);
      await p.send("for General");
      p.open(other);
      await p.go(door);
      assert.deepEqual(texts(p, "chat"), [["general", "for General"]], `${door}, then ${other}`);
      assert.deepEqual([p.sealed, p.drawn], [[], []], `${door}, then ${other}: not drawn in what is open now`);
    }
  }
});

test("a line for a group goes to that group, typed or a file's marker, whatever is opened while it is checked", async () => {
  const group = (id) => `activeP2pGroup = { id: '${id}', epoch: 1, epochKey: new Uint8Array(32) };`;
  for (const other of [group("two"), "activeP2pGroup = null; activeChannel = 'garden';"]) {
    for (const press of ["sendMessage()", "sendComposedContent('for group one')"]) {
      const p = page("#general");
      p.set(group("one"));
      p.hold("recoveryPhraseGuardStops");
      p.input.value = "for group one";
      p.set(press);
      await settle();
      p.set(other);
      await p.go("recoveryPhraseGuardStops");
      const went = p.posted.filter((x) => x.includes("group_msg_v1"));
      assert.equal(went.length, 1, press);
      assert.ok(went[0].includes('"group":"one"') && went[0].includes("for group one"), press + ": " + went[0]);
      assert.deepEqual([texts(p, "chat"), p.drawn], [[], []], press + ": not in what is open now");
    }
  }
});

test("a line for an organisation goes to that organisation, whichever is opened while it is checked", async () => {
  const p = page("#general");
  const said = [];
  p.ctx.recoveryPhraseGuardStops = async () => false;
  vm.runInContext(fs.readFileSync(path.join(WEB, "chat", "chat-orgs.js"), "utf8"), p.ctx, { filename: "chat-orgs.js" });
  p.ctx.HosOrgEngine = { me: async () => null, sayLine: async (id, text) => { said.push([id, text]); } };
  p.set("activeOrgChat = { id: 'one', lineIds: new Map() };");
  p.hold("recoveryPhraseGuardStops");
  await p.send("for organisation one");
  p.set("activeOrgChat = { id: 'two', lineIds: new Map() };");
  await p.go("recoveryPhraseGuardStops");
  assert.deepEqual(said, [["one", "for organisation one"]]);
});

test("a reply goes to the thread it was written in, whichever is opened while it is signed", async () => {
  for (const door of ["recoveryPhraseGuardStops", "pqSignChatMessage"]) {
    const p = page("#general");
    const rows = [];
    p.ctx.putThreadMessage = (_, m) => { rows.push(m.body); return {}; };
    p.set("currentThread = { from: 'bea', author: 'Bea', timestamp: 5, body: 'hello' };");
    p.hold(door);
    p.thread.value = "for Bea's thread";
    p.set("sendThreadReply()");
    await settle();
    p.open("#garden");
    p.set("currentThread = { from: 'cy', author: 'Cy', timestamp: 6, body: 'soil' };");
    await p.go(door);
    const went = p.sent.filter((m) => m.type === "chat");
    assert.deepEqual(went.map((m) => [m.channel, m.reply_to.from, m.reply_to.timestamp]), [["general", "bea", 5]], door);
    assert.deepEqual([rows, p.drawn], [[], []], door + ": not drawn in what is open now");
  }
});

test("a public file uploaded for a room is not sent in the conversation opened meanwhile", async () => {
  for (const other of ["bea", "#garden", null]) {
    const p = page("#general");
    p.ctx.uploadImage = async () => "/uploads/1_a.png";
    p.hold("uploadImage");
    p.set("sendAttachment({ name: 'a.png', size: 1 })");
    await settle();
    if (other) p.open(other);
    await p.go("uploadImage");
    assert.deepEqual([p.sealed, texts(p, "chat")], [[], other ? [] : [["general", "/uploads/1_a.png"]]], String(other));
    assert.equal(p.notices.filter((n) => n.includes("another conversation was opened")).length, other ? 1 : 0);
  }
});

test("a message is drawn once, though its conversation is drawn again while it is kept", async () => {
  // Kept first and drawn a moment later: a mailbox read, or a click on the conversation, in between
  // draws the whole conversation from the store, that message with it.
  for (const from of ["me", "bea"]) {
    const p = loadChat({ realDms: true });
    const rows = [], store = [];
    let kept = null;
    p.ctx.appendMessage = (el) => rows.push(el.dataset.from + " " + el.dataset.timestamp);
    const keep = (m) => { store.push(m); return new Promise((go) => { kept = () => go(true); }); };
    const real = p.set("hosDmStore");
    for (const [k, value] of Object.entries({ ready: true, readOnly: true, conversation: () => store, insert: keep, markRead() {}, summaries: () => [], isFriendPeer: () => true })) Object.defineProperty(real, k, { value });
    Object.assign(p.ctx, {
      recoveryPhraseGuardStops: async () => false, getPeerEcdhPublic: () => "their key", dmMailboxFetching: () => false,
      pqBuildDmPuts: async (text, to, ts) => ({ inner: { from: "me", to, ts, text } }),
      pqOpenDmEnvelope: async () => ({ from: "bea", to: "me", ts: 77, text: "hello" }),
      hosOutbox: { keepDm: (peer, built) => keep(built.inner), flush() {}, showDm() {} },
    });
    for (const f of ["blockScreenDm", "ingestDmControl", "ingestContactRequest", "ingestGroupReport", "reachScreenDm"]) p.ctx[f] = () => false;
    p.set("identityConfirmed = true; activeDmPartner = 'bea'; activeDmPartnerName = 'Bea';");
    if (from === "me") { p.input.value = "hello"; p.set("sendMessage()"); } else p.set("handleDmNew({ type: 'dm_new', id: 1, content: 'sealed' })");
    await settle();
    assert.equal(store.length, 1, from + ": it is being kept");
    p.set("renderDmConversationFromStore('bea')");
    kept();
    await settle();
    assert.equal(rows.length, 1, from + ": drawn once, " + rows.join("; "));
    p.set("renderDmConversationFromStore('bea')");
    assert.equal(rows.length, 2, from + ": and drawn again with the conversation");
  }
});
