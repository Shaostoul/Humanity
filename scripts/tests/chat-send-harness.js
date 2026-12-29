// The website's chat with its scripts run as in the browser, one shared global scope over a stand-in
// page, for the tests of what a typed line does (claim-typed-web.test.js, names-and-commands-web.test.js):
// what the socket was sent, what was posted, what reached the router to a person or a group, and what
// the app said. The two modules chat-groups-p2p.js imports are stand-ins whose group message carries
// its plaintext. HOS_WEB_DIR points it at another copy of web/.
"use strict";
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const H = require("./files-web-harness.js");
const { MEMBER_SCRIPTS } = require("./members-web.js");
const ROOT = H.ROOT;
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, "web");

function anything() {
  const fn = function () {};
  return new Proxy(fn, {
    get(_t, prop) {
      if (prop === Symbol.toPrimitive) return () => "";
      if (prop === Symbol.iterator) return function* () {};
      if (prop === "then") return undefined;
      if (prop === "length") return 0;
      return anything();
    },
    set: () => true,
    has: () => true,
    apply: () => anything(),
    construct: () => anything(),
  });
}

function keeper(extra) {
  const kept = Object.assign({
    innerHTML: "", dataset: {}, style: {}, listeners: {},
    addEventListener(type, f) { (kept.listeners[type] = kept.listeners[type] || []).push(f); },
  }, extra || {});
  return new Proxy(kept, { get: (o, p) => (p in o ? o[p] : anything()), set: (o, p, v) => { o[p] = v; return true; } });
}

function fakeStorage() {
  const m = new Map();
  return { getItem: (k) => (m.has(k) ? m.get(k) : null), setItem: (k, v) => m.set(k, String(v)), removeItem: (k) => m.delete(k), clear: () => m.clear() };
}

/** The two modules chat-groups-p2p.js imports: a group message's submission carries its plaintext. */
const STAND_INS = {
  "/shared/pq-object.js": { buildGroupMsgV1: async ({ groupId, plaintext }) => ({ objectId: "built", submission: { object_type: "group_msg_v1", group: groupId, plaintext } }) },
  "/shared/vendor/noble-pq.bundle.js": { blake3: { create: () => ({ update() { return this; }, digest: () => new Uint8Array(32) }) } },
};

const settle = async () => { for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r)); };

/** The chat page's scripts (chat-ui.js unless `withoutUi`), signed in, the socket open; `realDms`: a
 *  direct conversation is drawn from the store as it is, its rows elements that take any markup. */
function loadChat(opts = {}) {
  const doc = H.fakeDocument();
  const input = keeper({ value: "", disabled: false, focus() {} });
  const thread = keeper({ value: "", disabled: false, focus() {} });
  const els = { messages: keeper(), "msg-input": input, "thread-input": thread, "send-btn": keeper({ disabled: false }), "channel-header": keeper(), "server-list": keeper() };
  const document = new Proxy({}, {
    get(_t, p) {
      if (p === "getElementById") return (id) => els[id] || doc.getElementById(id) || anything();
      if (p === "createElement") return (tag) => (opts.realDms ? keeper({ className: "" }) : doc.createElement(tag));
      if (p === "createTextNode") return (s) => doc.createTextNode(s);
      if (p === "body") return doc.body;
      if (p === "readyState") return "complete";
      if (p === "addEventListener" || p === "removeEventListener") return () => {};
      return anything();
    },
  });
  const posted = [];
  const serviceWorker = { register: () => Promise.resolve({ scope: "/" }), ready: new Promise(() => {}), controller: null, addEventListener() {} };
  const navigator = new Proxy({}, { get: (_t, p) => (p === "serviceWorker" ? serviceWorker : anything()), has: () => true });
  const ctx = {
    console: { log() {}, warn() {}, error() {}, info() {}, debug() {} },
    document, navigator, location: { hash: "", pathname: "/chat", search: "", host: "united-humanity.us", protocol: "https:", origin: "https://united-humanity.us", reload() {} },
    history: { state: null, replaceState() {}, pushState() {} },
    localStorage: fakeStorage(), sessionStorage: fakeStorage(),
    fetch: async (url, o) => { posted.push(String(url) + " " + String((o && o.body) || "")); return { ok: true, status: 200, json: async () => ({}), text: async () => "" }; },
    setTimeout: () => 0, clearTimeout: () => {}, setInterval: () => 0, clearInterval: () => {},
    WebSocket: Object.assign(function () { return anything(); }, { OPEN: 1, CONNECTING: 0, CLOSED: 3 }),
    addEventListener: () => {}, removeEventListener: () => {}, matchMedia: () => anything(),
    requestAnimationFrame: () => 0, Notification: anything(), innerWidth: 1280, innerHeight: 800,
    crypto: globalThis.crypto, btoa: globalThis.btoa, atob: globalThis.atob, prompt: () => null,
    TextEncoder, TextDecoder, URLSearchParams, URL, CustomEvent: function () {},
    __testImport: async (spec) => STAND_INS[spec],
  };
  ctx.window = ctx;
  ctx.self = ctx;
  vm.createContext(ctx);
  const run = (rel, change) => {
    const src = fs.readFileSync(path.join(WEB, rel), "utf8");
    vm.runInContext(change ? change(src) : src, ctx, { filename: rel });
  };
  const files = ["shared/safe-markup.js", "shared/i18n-en.js", "shared/i18n.js", "shared/events.js", "shared/roles.js", "shared/friend-pass.js", "shared/reach.js", "shared/block.js",
    "shared/strict-json.js", "shared/key-store.js", "chat/crypto.js", "chat/chat-dm-store.js", "chat/view/timestampPill.js", "chat/view/messageRow.js",
    "shared/key-card.js", "shared/chat-access.js", "shared/room-headings.js", "shared/chat-links.js", "shared/chat-commands.js", "shared/message-links.js", "shared/names.js", ...MEMBER_SCRIPTS, "shared/keys-once.js", "chat/app.js", "chat/chat-my-name.js", "chat/chat-messages.js", "chat/chat-dms.js", "chat/chat-social.js",
    "chat/chat-groups-p2p.js", "shared/notify-rules.js", "chat/chat-notify.js", "chat/chat-ui.js"];
  for (const rel of files) {
    if (opts.withoutUi && rel === "chat/chat-ui.js") continue;
    if (!fs.existsSync(path.join(WEB, rel))) continue;
    run(rel, rel === "chat/chat-groups-p2p.js" ? (s) => s.replace(/\bimport\(/g, "__testImport(") : null);
  }
  ctx.hosIcon = () => "";
  ctx.generateIdenticon = () => ""; // the stand-in page has no canvas
  ctx.addChatMessage = () => {};     // a sent line's echo on screen is not what this test reads
  ctx.esc =(str) => String(str).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
  for (const f of ["loadHistory", "loadPinsForChannel", "loadReactionsForChannel", "renderScratchPadNotes", ...(opts.realDms ? [] : ["renderDmConversationFromStore"])]) ctx[f] = () => Promise.resolve();
  const notices = [];
  ctx.addNotice = (text) => notices.push(String(text));
  ctx.addSystemMessage = (text) => notices.push(String(text));
  // The app's own lines (app.js appLine, the claim help among them) arrive as drawn elements.
  ctx.appendMessage = (el) => notices.push(String(el && el.textContent));
  const sent = [];
  const set = (js) => vm.runInContext(js, ctx);
  set("myKey = 'me'; myName = 'Me'; myIdentity = { canSign: true }; myDilithiumSecret = new Uint8Array(4); peerData = { me: { public_key: 'me', role: '' }, bea: { public_key: 'bea', display_name: 'Bea', role: '' } };");
  vm.runInContext("(s) => { ws = s; }", ctx)({ readyState: 1, send: (s) => sent.push(JSON.parse(s)) });
  ctx.pqSignMessage = async () => new Uint8Array(8);
  // What reaches the router the DM and group sends go through, counted (it still runs).
  const routed = [];
  if (typeof ctx.sendComposedContent === "function") {
    const real = ctx.sendComposedContent;
    ctx.sendComposedContent = async (c) => { routed.push(String(c)); return real(c); };
  }
  const type = async (text) => { input.value = text; await vm.runInContext("sendMessage()", ctx); await settle(); };
  return { ctx, set, input, thread, sent, posted, routed, notices, type };
}

module.exports = { loadChat, settle, WEB, ROOT };
