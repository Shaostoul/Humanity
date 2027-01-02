"use strict";
// The website's chat page looks like the desktop app's, rung 2 of "The website looks like the app"
// (operator, 2026-12-19: "The app is how the web should look with its widgets, styling, elements,
// etc."; docs/design/web-native-parity.md). The desktop's code is the reference:
// src/gui/pages/chat/left_panel.rs, chat/right_panel.rs, chat.rs (section_header,
// tinted_section_header_with_buttons, draw_channel_header) and widgets/button.rs.
//
// What it holds:
//  1. The left rail's sections are titled with the desktop's words and counts (Servers counts the
//     servers, Groups the groups, not the rooms or the old relay groups), no glyph in the words (the
//     triangle is the stylesheet's), each heading says open or closed, and its buttons carry the
//     desktop's names and hints. The scratch pad's row has the desktop's words.
//  2. The linked servers are server rows under this one, as the desktop lists every server in one
//     Servers section: no web-only "Federation" subheading, each row with its link dot and a hint.
//  3. An empty Groups section says the desktop's one line, with no buttons of its own in the list;
//     an empty DMs section its own line, the same look (.section-empty).
//  4. The member list is the desktop's: "Friends (n)", even at none, with its words when there is
//     nobody; this server's members under its address with the count; online people first and then
//     by name; a role's letter only among the members; which way the following goes, as arrows;
//     someone offline or blocked muted.
//  5. My code and Scan stand above the people, the universal button's primary look, and only there.
//  6. The stylesheets draw what the desktop draws: the rails' ground and width, the headings'
//     heights and colours, the rows' size, and one universal button (.hos-button) that Copy link,
//     Back and the composer's buttons use.
//  7. The DMs cog opens the desktop's menu (left_panel.rs, the DM settings popup): its title, Clear
//     all DMs and Delete my server mailbox as press-and-hold rows with their words and hints, and the
//     DM switch, waiting greyed until the server has answered and then saying how it stands; the
//     switch closes the menu. The mailbox delete is no longer a row in the conversation list.
//
// Seen red 2026-12-19 on main's web/ at 0f15d8f78 (HOS_WEB_DIR), all seven: 1 "the DMs heading has
// the desktop's words", 2 "no Federation subheading", 3 "the page's Groups placeholder is one
// element", 4 "Friends, with its count", 4b "the count shows at none too", 5 "My code and Scan above
// the people", 6 "#sidebar: the rails are the desktop's: 220 px, 150 to 400". Test 7 and test 3's DMs
// line, added the same day after the live look, red on main at 91eff145f: 7 "the cog opens a menu",
// 3 "the page's Groups placeholder is one element" (there the class was still .groups-placeholder,
// and the DMs line an inline style).

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const { MEMBER_SCRIPTS, membersTold } = require("./members-web.js");

const ROOT = path.join(__dirname, "..", "..");
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, "web");
const EN = JSON.parse(fs.readFileSync(path.join(ROOT, "data", "i18n", "en.json"), "utf8"));
const word = (key, vars) => {
  const w = key.split(".").reduce((o, k) => (o ? o[k] : undefined), EN);
  return typeof w === "string" ? w.replace(/\{\{(\w+)\}\}/g, (_m, v) => String(vars && v in vars ? vars[v] : "")) : key;
};
const read = (rel) => fs.readFileSync(path.join(WEB, rel), "utf8");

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

function fakeStorage() {
  const m = new Map();
  return {
    getItem: (k) => (m.has(k) ? m.get(k) : null),
    setItem: (k, v) => m.set(k, String(v)),
    removeItem: (k) => m.delete(k),
    clear: () => m.clear(),
  };
}

const settle = () => new Promise((r) => setImmediate(r));

// ── A small element model: enough for the left rail's builder (initUnifiedLeftSidebar) ──
// Simple selectors only: .class, #id, [attr] and [attr="value"], compounds of them, and one
// descendant step ("a b").
function parseCompound(sel) {
  const out = { classes: [], attrs: [], id: null };
  const re = /\.([\w-]+)|#([\w-]+)|\[([\w-]+)(?:="([^"]*)")?\]/g;
  let m;
  while ((m = re.exec(sel))) {
    if (m[1]) out.classes.push(m[1]);
    else if (m[2]) out.id = m[2];
    else out.attrs.push([m[3], m[4]]);
  }
  return out;
}
function matchesCompound(el, c) {
  if (c.id && el.id !== c.id) return false;
  if (!c.classes.every((k) => el.classList.contains(k))) return false;
  return c.attrs.every(([k, v]) => {
    const have = el.getAttribute(k);
    return have !== null && (v === undefined || have === v);
  });
}
function matches(el, selector) {
  const parts = selector.trim().split(/\s+/).map(parseCompound);
  if (!matchesCompound(el, parts[parts.length - 1])) return false;
  if (parts.length === 1) return true;
  for (let p = el.parentNode; p; p = p.parentNode) if (p.classList && matchesCompound(p, parts[0])) return true;
  return false;
}
function makeElement(tag, registry) {
  const attrs = {};
  const classes = new Set();
  const el = {
    tagName: String(tag).toUpperCase(), children: [], parentNode: null, style: {}, dataset: {},
    textContent: "", innerHTML: "", onclick: null, type: "",
    get id() { return attrs.id || ""; },
    set id(v) { attrs.id = String(v); registry.set(String(v), el); },
    get className() { return [...classes].join(" "); },
    set className(v) { classes.clear(); String(v).split(/\s+/).filter(Boolean).forEach((k) => classes.add(k)); },
    classList: {
      add: (...ks) => ks.forEach((k) => classes.add(k)),
      remove: (...ks) => ks.forEach((k) => classes.delete(k)),
      contains: (k) => classes.has(k),
      toggle: (k, on) => { const want = on === undefined ? !classes.has(k) : !!on; if (want) classes.add(k); else classes.delete(k); return want; },
    },
    setAttribute(k, v) {
      if (k === "id") { el.id = v; return; }
      if (k === "class") { el.className = v; return; }
      attrs[k] = String(v);
      if (k.startsWith("data-")) el.dataset[k.slice(5).replace(/-(\w)/g, (_m, c) => c.toUpperCase())] = String(v);
    },
    getAttribute(k) {
      if (k === "class") return el.className;
      if (k.startsWith("data-") && !(k in attrs)) {
        const d = el.dataset[k.slice(5).replace(/-(\w)/g, (_m, c) => c.toUpperCase())];
        return d === undefined ? null : String(d);
      }
      return k in attrs ? attrs[k] : null;
    },
    appendChild(c) { if (c.parentNode) c.parentNode.removeChild(c); c.parentNode = el; el.children.push(c); return c; },
    removeChild(c) { el.children = el.children.filter((x) => x !== c); c.parentNode = null; return c; },
    insertBefore(c, ref) {
      if (c.parentNode) c.parentNode.removeChild(c);
      c.parentNode = el;
      const at = ref ? el.children.indexOf(ref) : -1;
      if (at < 0) el.children.push(c); else el.children.splice(at, 0, c);
      return c;
    },
    insertAdjacentElement(_where, c) { if (el.parentNode) el.parentNode.insertBefore(c, el.parentNode.children[el.parentNode.children.indexOf(el) + 1] || null); return c; },
    get firstChild() { return el.children[0] || null; },
    querySelectorAll(sel) {
      const out = [];
      // Only this model's elements: a stand-in another script put in (the Notices' row) is skipped.
      const walk = (n) => n.children.forEach((c) => { if (typeof c.tagName !== "string") return; if (matches(c, sel)) out.push(c); walk(c); });
      walk(el);
      return out;
    },
    querySelector(sel) { return el.querySelectorAll(sel)[0] || null; },
    remove() { if (el.parentNode) el.parentNode.removeChild(el); if (registry.get(attrs.id) === el) registry.delete(attrs.id); },
    _on: {},
    addEventListener(type, fn) { (el._on[type] = el._on[type] || []).push(fn); },
    dispatch(type) { (el._on[type] || []).forEach((fn) => fn({ type, target: el })); },
  };
  return el;
}

/** The chat page's scripts, as web/chat/index.html loads them up to the voice rooms (the right
 *  rail's drawing), with the elements the rails need kept, and the timers queued, not run. */
function loadChat(federated) {
  const registry = new Map();
  const kept = (id) => { const e = makeElement("div", registry); e.id = id; return e; };
  const sidebar = kept("sidebar");
  for (const id of ["sidebar-tabs", "tab-dms", "tab-groups", "tab-servers"]) sidebar.appendChild(kept(id));
  const serverList = kept("server-list");
  const peerList = kept("peer-list");
  kept("dm-list");
  const document = new Proxy({}, {
    get(_t, p) {
      if (p === "getElementById") return (id) => registry.get(id) || (["sidebar-unified-left", "unified-scratch-row", "dm-settings-menu", "dm-notify-switch"].includes(id) ? null : anything());
      if (p === "createElement") return (tag) => (String(tag).toLowerCase() === "canvas" ? anything() : makeElement(tag, registry));
      if (p === "querySelector") return () => null;
      if (p === "querySelectorAll") return () => [];
      return anything();
    },
  });
  const timers = [];
  const fetchImpl = (url) => (String(url).startsWith("/api/federation/servers")
    ? Promise.resolve({ ok: true, status: 200, json: async () => federated || [] })
    : Promise.reject(new Error("no network in tests")));
  const serviceWorker = { register: () => Promise.resolve({ scope: "/" }), ready: new Promise(() => {}), controller: null, addEventListener() {} };
  const ctx = {
    console: { log() {}, warn() {}, error() {}, info() {}, debug() {} },
    document,
    navigator: new Proxy({}, { get: (_t, p) => (p === "serviceWorker" ? serviceWorker : anything()), has: () => true }),
    location: { hash: "", host: "united-humanity.us", protocol: "https:", pathname: "/chat", search: "", origin: "https://united-humanity.us", reload() {} },
    localStorage: fakeStorage(),
    sessionStorage: fakeStorage(),
    fetch: fetchImpl,
    setTimeout: (cb) => { timers.push(cb); return timers.length; }, clearTimeout: () => {}, setInterval: () => 0, clearInterval: () => {},
    WebSocket: Object.assign(function () { return anything(); }, { OPEN: 1, CONNECTING: 0, CLOSED: 3 }),
    addEventListener: () => {}, removeEventListener: () => {}, matchMedia: () => anything(),
    requestAnimationFrame: () => 0, Notification: anything(), innerWidth: 1280, innerHeight: 800,
    crypto: globalThis.crypto, btoa: globalThis.btoa, atob: globalThis.atob,
    TextEncoder, TextDecoder, URLSearchParams, URL,
    CSS: { escape: (s) => String(s) },
  };
  ctx.window = ctx;
  ctx.self = ctx;
  vm.createContext(ctx);
  const run = (rel) => vm.runInContext(fs.readFileSync(path.join(WEB, rel), "utf8"), ctx, { filename: rel });
  for (const rel of ["shared/i18n-en.js", "shared/i18n.js", "shared/safe-markup.js", "shared/icons.js", "shared/events.js", "shared/roles.js",
    "shared/friend-pass.js", "shared/reach.js", "shared/block.js", "shared/strict-json.js", "shared/key-store.js", "chat/crypto.js", "chat/chat-dm-store.js",
    "chat/view/timestampPill.js", "chat/view/messageRow.js", "shared/chat-access.js", "shared/room-headings.js", "shared/chat-commands.js", "shared/message-links.js", "shared/names.js", ...MEMBER_SCRIPTS, "shared/keys-once.js", "chat/app.js", "chat/chat-my-name.js", "chat/chat-messages.js",
    "chat/chat-dms.js", "chat/chat-social.js", "chat/chat-groups-p2p.js", "shared/notify-rules.js", "chat/chat-notify.js",
    "chat/chat-ui.js", "chat/chat-voice-rooms.js"]) {
    run(rel);
  }
  ctx.esc = (str) => String(str).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
  return { ctx, timers, registry, serverList, peerList };
}

const ME = "a1".repeat(32);
const ANN = "b2".repeat(32);
const BEN = "c3".repeat(32);
const CY = "d4".repeat(32);
const ZED = "e5".repeat(32);

test("1. the left rail's headings have the desktop's words and counts, and say open or closed", async () => {
  const { ctx, timers, registry } = loadChat([{ server_id: "pg", name: "public.guide", url: "https://public.guide", trust_tier: 2, status: "online" }]);
  vm.runInContext("window._p2pGroups = [{ group_id: 'g1', name: 'Garden', members: [] }, { group_id: 'g2', name: 'Tools', members: [] }];", ctx);
  vm.runInContext("renderServerList", ctx)();
  for (let i = 0; i < 5; i++) await settle();
  const init = timers.find((cb) => cb && cb.name === "initUnifiedLeftSidebar");
  assert.ok(init, "the page queues the left rail");
  init();
  const rail = registry.get("sidebar-unified-left");
  assert.ok(rail, "the rail is built");
  const sections = rail.querySelectorAll(".unified-section[data-sid]");
  assert.deepStrictEqual(sections.map((s) => s.getAttribute("data-sid")), ["dms", "groups", "servers"], "the desktop's order: " + JSON.stringify(rail.children.map((c) => [c.className, c.getAttribute("data-sid")])));
  const label = (sid) => rail.querySelector(`[data-sid="${sid}"]`).querySelector(".uh-toggle");
  assert.strictEqual(label("dms").textContent, word("chat.left_panel.dms_section", { count: 0 }), "the DMs heading has the desktop's words");
  assert.strictEqual(label("groups").textContent, word("chat.left_panel.groups_section", { count: 2 }), "Groups counts the groups");
  assert.strictEqual(label("servers").textContent, word("chat.left_panel.servers_section", { count: 2 }), "Servers counts this server and the linked one, not the rooms");
  for (const sid of ["dms", "groups", "servers"]) {
    assert.ok(!/[\u25b8\u25be]/.test(label(sid).textContent), `${sid}: no glyph in the words (the triangle is the stylesheet's)`);
    assert.strictEqual(label(sid).getAttribute("aria-expanded"), "true", `${sid}: the heading says it is open`);
    assert.strictEqual(label(sid).getAttribute("data-tip-desc"), word("chat.page.section_arrow_hint"), `${sid}: its hint`);
  }
  const buttons = (sid) => rail.querySelector(`[data-sid="${sid}"]`).querySelectorAll(".uh-act-btn");
  assert.deepStrictEqual(buttons("groups").map((b) => [b.getAttribute("data-tip-title"), b.getAttribute("data-tip-desc")]),
    [[word("chat.modals.create_group_title"), word("chat.left_panel.create_group_hint")], [word("chat.modals.join_group_title"), word("chat.left_panel.join_group_hint")]],
    "the Groups buttons have the desktop's names and hints");
  assert.deepStrictEqual(buttons("servers").map((b) => b.getAttribute("aria-label")), [word("chat.modals.add_server_title")], "Servers has the desktop's Add Server");
  assert.deepStrictEqual(buttons("dms").map((b) => b.getAttribute("data-tip-desc")), [word("chat.left_panel.dm_settings_hint")], "DMs has its settings");
  const scratch = registry.get("unified-scratch-row");
  assert.strictEqual(scratch.textContent, word("chat.left_panel.scratchpad"), "the scratch pad's row has the desktop's words");
  // Folding a section: the heading says so.
  label("groups").onclick();
  assert.strictEqual(label("groups").getAttribute("aria-expanded"), "false", "folded, the heading says it is closed");
});

test("2. the linked servers are server rows under this one: no Federation subheading", async () => {
  const { ctx, serverList } = loadChat([{ server_id: "pg", name: "public.guide", url: "https://public.guide", trust_tier: 2, status: "online" }]);
  vm.runInContext("renderServerList", ctx)();
  for (let i = 0; i < 5; i++) await settle();
  vm.runInContext("renderServerList", ctx)();
  const html = serverList.innerHTML;
  assert.ok(html.includes("public.guide"), "the linked server is listed");
  assert.ok(!/>\s*Federation\s*</.test(html), "no Federation subheading");
  const at = html.indexOf('data-federated-url="https://public.guide"');
  const row = html.slice(html.lastIndexOf("<div", at), html.indexOf("</div>", at));
  assert.ok(row.includes('class="server-group-header"'), "drawn as this server's row is: " + row);
  assert.ok(row.includes(`data-tip-desc="${word("chat.linked_server_hint")}"`), "with its hint");
  const rest = html.slice(at, html.indexOf("</div>", html.indexOf("</div>", at) + 1));
  assert.ok(rest.includes("srv-dot srv-dot-up"), "its link dot, green while it answers: " + rest);
  assert.ok(rest.includes("collapse-blank"), "the triangle's place left blank (its rooms are on its own website)");
  assert.ok(!/[\u{1F7E2}\u{1F7E1}\u{1F535}\u26AA\u{1F534}\u26AB]/u.test(rest), "no coloured emoji for its tier or state");
  const own = html.slice(html.indexOf('data-server-toggle="Humanity"'), html.indexOf("</div>", html.indexOf('data-server-toggle="Humanity"')));
  assert.ok(own.includes("srv-dot srv-dot-up") && !own.includes("\u{1F7E2}"), "this server's row has the same dot, no emoji: " + own);
});

test("3. an empty Groups section says the desktop's one line, with no buttons of its own", () => {
  const { ctx, registry } = loadChat([]);
  const html = read("chat/index.html");
  const placeholder = /<div class="section-empty"[^>]*>([^<]*)<\/div>/.exec(html);
  assert.ok(placeholder, "the page's Groups placeholder is one element");
  assert.strictEqual(placeholder[1].trim(), word("chat.left_panel.no_groups"), "No groups yet, alone");
  assert.ok(placeholder[0].includes('data-i18n="chat.left_panel.no_groups"'), "by key");
  // The list as the page redraws it (chat-social.js renderGroupList), with no groups and no
  // organisations' chats.
  vm.runInContext("window._p2pGroups = []; window._p2pGroupsFetched = true;", ctx);
  vm.runInContext("renderGroupList", ctx)();
  const drawn = registry.get("tab-groups").innerHTML;
  assert.strictEqual(drawn, `<div class="section-empty">${word("chat.left_panel.no_groups")}</div>`, "drawn, the same one line and nothing else: " + drawn);
  // An empty DMs section: its own line, the same look, and no mailbox row under it.
  vm.runInContext("renderDmList", ctx)();
  const dms = registry.get("dm-list").innerHTML;
  assert.strictEqual(dms, `<div class="section-empty">${word("chat.left_panel.no_dms")}</div>`, "the empty DMs line: " + dms);
});

function members(users, setup) {
  const { ctx, peerList } = loadChat([]);
  vm.runInContext(`myKey = ${JSON.stringify(ME)}; myName = 'Me';`, ctx);
  if (setup) vm.runInContext(setup, ctx);
  vm.runInContext("hosMembers.onMembers", ctx)(membersTold(ctx, users));
  return { html: peerList.innerHTML, ctx };
}
const sectionOf = (html, id) => {
  const at = html.indexOf(`data-usid="${id}"`);
  const next = html.indexOf('<div class="unified-section', at + 1);
  return html.slice(at, next < 0 ? undefined : next);
};
const headingOf = (sec) => (/<button class="unified-header"[^>]*>([^<]*)<\/button>/.exec(sec) || [])[1];
const rowsOf = (sec) => [...sec.matchAll(/<div class="(unified-row[^"]*)" data-username="([^"]*)" data-id="[^"]*" data-pubkey="([^"]*)"(?: title="([^"]*)")?>([\s\S]*?)<\/div>/g)]
  .map((m) => ({ cls: m[1], name: m[2], key: m[3], title: m[4] || "", inner: m[5] }));

test("4. the member list is the desktop's: Friends (n), this server's members, online first", () => {
  const users = [
    { public_key: ZED, name: "Zed", role: "", online: false },
    { public_key: CY, name: "cy", role: "", online: true },
    { public_key: BEN, name: "Ben", role: "mod", online: true },
    { public_key: ANN, name: "Ann", role: "admin", online: true },
    { public_key: ME, name: "Me", role: "", online: true },
  ];
  // Ben and I follow each other (friends); I follow Cy; Ann follows me.
  const { html } = members(users, `myFollowing = new Set([${JSON.stringify(BEN)}, ${JSON.stringify(CY)}]); myFollowers = new Set([${JSON.stringify(BEN)}, ${JSON.stringify(ANN)}]);`);
  const friends = sectionOf(html, "friends");
  assert.strictEqual(headingOf(friends), word("chat.right_panel.friends_section", { count: 1 }), "Friends, with its count");
  const server = sectionOf(html, "server-main");
  assert.strictEqual(headingOf(server), "united-humanity.us (5)", "this server's members under its address, with the count");
  const rows = rowsOf(server);
  assert.deepStrictEqual(rows.map((r) => r.name), ["Ann", "Ben", "cy", "Me", "Zed"], "online people first, then by name (letter case aside)");
  const by = (name, list) => list.find((r) => r.name === name);
  assert.ok(by("Zed", rows).cls.split(" ").includes("offline"), "someone offline is muted");
  assert.ok(/status-dot offline/.test(by("Zed", rows).inner), "with the offline dot");
  assert.ok(/role-badge role-admin[^>]*>A</.test(by("Ann", rows).inner), "a role's letter among the members");
  const ben = by("Ben", rowsOf(friends));
  assert.ok(ben && !/role-badge/.test(ben.inner), "not among Friends (a role is one server's)");
  assert.ok(/follow-way follow-both/.test(ben.inner) && ben.title === word("chat.right_panel.friends_tip"), "friends: both ways, and the desktop's words");
  assert.ok(/follow-way follow-right/.test(by("cy", rows).inner) && by("cy", rows).title === word("chat.right_panel.you_follow_tip"), "I follow Cy: the right arrow");
  assert.ok(/follow-way follow-left/.test(by("Ann", rows).inner) && by("Ann", rows).title === word("chat.right_panel.follows_you_tip"), "Ann follows me: the left arrow");
  assert.ok(!/follow-way/.test(by("Me", rows).inner), "no arrow on my own row");
  assert.ok(!html.includes("\u25be") && !html.includes("\u25b8"), "no glyph in the headings (the triangle is the stylesheet's)");
  assert.ok(!/#555|#ccc/.test(html), "no colours written into the markup");
});

test("4b. with nobody among Friends, the desktop's words for it", () => {
  const { html } = members([{ public_key: ME, name: "Me", role: "", online: true }]);
  const friends = sectionOf(html, "friends");
  assert.strictEqual(headingOf(friends), word("chat.right_panel.friends_section", { count: 0 }), "the count shows at none too");
  assert.ok(friends.includes(`<div class="people-empty">${word("chat.right_panel.no_friends")}</div>`), "and its words: " + friends);
});

test("5. My code and Scan stand above the people, the universal button's primary look, and only there", () => {
  const html = read("chat/index.html");
  const codes = html.indexOf('class="people-codes"');
  assert.ok(codes > 0 && codes < html.indexOf('id="peer-list"') && codes > html.indexOf('id="right-sidebar"'), "My code and Scan above the people");
  const block = html.slice(codes, html.indexOf("</div>", codes));
  assert.ok(/class="hos-button primary"[^>]*data-on-click="openMyCode\(\)"[^>]*data-i18n="chat.people.my_code"[^>]*data-i18n-tip="chat.people.my_code_hint"/.test(block), "My code: primary, its words and hint by key");
  assert.ok(/class="hos-button primary"[^>]*data-on-click="scanCode\(\)"[^>]*data-i18n="scan.button"[^>]*data-i18n-tip="scan.button_hint"/.test(block), "Scan: primary, its words and hint by key");
  const identity = html.slice(html.indexOf('id="my-identity"'), html.indexOf('id="identity-security"'));
  assert.ok(!identity.includes("openMyCode()") && !identity.includes("scanCode()"), "not a second time in the account menu");
});

test("6. the stylesheets draw what the desktop draws", () => {
  const css = read("chat/sidebar.css").replace(/\r\n/g, "\n").replace(/\/\*[\s\S]*?\*\//g, "");
  const decls = (selector) => {
    const all = [...css.matchAll(/([^{}]+)\{([^{}]*)\}/g)].filter((m) => m[1].split(",").map((s) => s.trim()).includes(selector));
    assert.ok(all.length, `a rule for ${selector}`);
    return all.map((m) => m[2]).join(";").replace(/\s+/g, " ");
  };
  for (const rail of ["#sidebar", "#right-sidebar"]) {
    const d = decls(rail);
    assert.ok(/width: 220px/.test(d) && /min-width: 150px/.test(d) && /max-width: 400px/.test(d), `${rail}: the rails are the desktop's: 220 px, 150 to 400`);
    assert.ok(/background: var\(--bg-sidebar-dark\)/.test(d) && /padding: 0/.test(d), `${rail}: its dark ground, nothing inside the edge`);
  }
  const left = decls(".sidebar-unified-left .unified-section > .unified-header");
  assert.ok(/height: 28px/.test(left) && /calc\(r \+ 15\)/.test(left) && /font-weight: var\(--text-weight\)/.test(left) && /font-size: var\(--text-sm\)/.test(left), "the left headings: 28 px, the section colour 15 brighter, small and regular: " + left);
  assert.ok(/gap: var\(--space-sm\)/.test(decls(".sidebar-unified-left")), "the desktop's item spacing between the sections");
  const right = decls("#right-sidebar .unified-section > .unified-header");
  assert.ok(/height: 32px/.test(right) && /background: var\(--bg-tertiary\)/.test(right) && /font-weight: var\(--text-weight\)/.test(right), "the right headings: 32 px in the tertiary colour, regular: " + right);
  const row = decls(".unified-row");
  assert.ok(/font-size: var\(--text-base\)/.test(row) && /var\(--item-padding\)/.test(row), "a person's row: the body size, item_padding in");
  assert.ok(/var\(--status-dot-size\)/.test(decls(".status-dot")), "the presence dot's size is the theme's");
  const theme = read("shared/theme.css").replace(/\r\n/g, "\n");
  for (const kind of ["primary", "secondary", "ghost"]) assert.ok(theme.includes(`.hos-button.${kind} {`), `the universal button's ${kind} look`);
  assert.ok(/--button-pad-x: [\d.]+px;/.test(theme) && /--button-pad-y: [\d.]+px;/.test(theme), "its padding from theme.ron");
  const html = read("chat/index.html");
  assert.ok(/id="send-btn" class="hos-button primary"/.test(html) && /id="attach-btn" class="hos-button secondary"/.test(html), "Send primary, Attach secondary");
  for (const id of ["composer-search-btn", "composer-pins-btn", "help-btn"]) assert.ok(new RegExp(`id="${id}" class="hos-button ghost`).test(html), `${id}: the ghost look`);
  assert.ok(read("chat/app.js").includes('class="hos-button ghost ch-copy-link"'), "Copy link: the ghost look");
});

test("7. the DMs cog opens the desktop's menu: Clear all DMs, the mailbox, the DM switch", () => {
  const { ctx, registry } = loadChat([]);
  vm.runInContext("openDmSettings", ctx)();
  const menu = registry.get("dm-settings-menu");
  assert.ok(menu, "the cog opens a menu");
  assert.ok(menu.classList.contains("hos-popup"), "the shared popup's look");
  assert.strictEqual(menu.children[0].textContent, word("chat.left_panel.dm_settings"), "its title");
  assert.strictEqual(menu.children[1].tagName, "HR", "then a line");
  const holdRow = (id, idle, held, tip) => {
    const row = registry.get(id);
    assert.ok(row && row.classList.contains("hos-hold"), id + ": a press-and-hold row");
    assert.deepStrictEqual(row.children.map((c) => [c.className, c.textContent]),
      [["hold-ring", ""], ["hold-idle", word(idle)], ["hold-held", word(held)]], id + ": its ring and words");
    assert.strictEqual(row.getAttribute("data-tip-desc"), word(tip), id + ": its hint");
  };
  holdRow("dm-clear-hold", "chat.left_panel.clear_dms", "chat.left_panel.clear_dms_holding", "chat.left_panel.clear_dms_tip");
  holdRow("purge-mailbox-btn", "chat.left_panel.purge_mailbox", "chat.left_panel.purge_mailbox_holding", "chat.left_panel.purge_mailbox_tip");
  const sw = registry.get("dm-notify-switch");
  assert.strictEqual(sw.textContent, word("notifications.dm_wait"), "before the server answered, the switch waits");
  assert.strictEqual(sw.getAttribute("aria-disabled"), "true", "greyed");
  assert.strictEqual(sw.getAttribute("data-tip-desc"), word("notifications.dm_wait_hint"), "and says why");
  sw.dispatch("click");
  assert.ok(registry.get("dm-settings-menu"), "a press while it waits does nothing");
  vm.runInContext("HosChatNotify", ctx).prefsData({ type: "notification_prefs_data", dm: false });
  assert.strictEqual(sw.textContent, word("notifications.dm_off"), "the server's answer: the switch says how it stands");
  assert.strictEqual(sw.getAttribute("aria-disabled"), "false", "and can be pressed");
  assert.strictEqual(sw.getAttribute("data-tip-desc"), word("notifications.kind_dm_hint"), "with its hint");
  sw.dispatch("click");
  assert.ok(!registry.get("dm-settings-menu"), "pressing it closes the menu");
  vm.runInContext("openDmSettings", ctx)();
  assert.ok(registry.get("dm-settings-menu"), "the cog opens it again");
  vm.runInContext("openDmSettings", ctx)();
  assert.ok(!registry.get("dm-settings-menu"), "and closes it when it is open");
});

// Seen red 2027-01-01 on updateStats as it was: "{{messages}} msgs · {{online}} online" from a server with too much to do.
test("8. the numbers in the header stand there when the server sends them, and never as their own placeholders", async () => {
  const { ctx, registry } = loadChat([]);
  const stats = { id: "stats", textContent: "" };
  registry.set("stats", stats);
  const after = async (ok, body) => {
    ctx.fetch = () => Promise.resolve({ ok, json: () => Promise.resolve(body) });
    await vm.runInContext("updateStats", ctx)();
    return stats.textContent;
  };
  const good = word("chat.header_stats", { messages: 12, online: 3 });
  assert.strictEqual(await after(true, { total_messages: 12, connected_peers: 3 }), good);
  for (const [ok, body] of [[false, { error: "busy" }], [true, {}], [true, { total_messages: 12 }], [false, { total_messages: 1, connected_peers: 1 }]]) {
    assert.strictEqual(await after(ok, body), good, "the last numbers stay: " + JSON.stringify(body));
  }
});
