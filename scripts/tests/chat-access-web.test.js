// Chat access levels on the website (2026-11-02, docs/design/chat-access.md), run under Node.
//
//   node --test scripts/tests/chat-access-web.test.js       (in `just rig-tests`)
//
// What it proves:
//  1. web/shared/chat-access.js gives every answer of the shared fixture
//     (scripts/tests/fixtures/chat-access-v1.json), as the Rust rules do (chat_access.rs).
//  2. The read-only view for a visitor without a name (web/chat/read.html + read.js) lists the
//     channels the server says anyone may read, draws their posts as plain words with names, and
//     has no box to type in; its one button opens the welcome step; /chat sends a browser with no
//     key there; search engines are asked not to keep it.
//  3. The chat's line above the box says who can read the channel, and what I may post, by the
//     channel's levels and my rank; a direct message has none.
//  4. A poster below verified has their links, pictures and files drawn as plain words.
//  5. The Server settings page's Channels panel draws each channel's two pickers in one grid under
//     its column titles, and the one Save at the end of the titles runs the registry's
//     channels.access for every changed row, with a line per row (since 2026-12-19).
//
// The page scripts run as in the browser, in one shared global scope (node:vm), on the stand-in
// document of files-web-harness.js where they build elements, and a stub elsewhere.
// HOS_WEB_DIR points it at another copy of web/ (used to see each test red).
//
// Seen red 2026-11-02, one break at a time in a copy of web/: the twin counting only https:// links
// (test 1, "links in see https://a.example and HTTP://b.example"); the twin letting a verified member
// call @everyone (test 1, the mass_mention row); read.js writing a post as markup (test 2, "the page
// set innerHTML"); /chat sending a keyless visitor to the welcome step again (test 2); the line above
// the box without its second part (test 3, "Anyone, then the one-link rule") and without its badge
// (test 3, "the level badge first"); formatBody linking an unverified poster's address (test 4, "no
// link, picture or card"); the admin panel sending a fixed read level (test 5, "Save runs
// channels.access with what was picked").

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const H = require("./files-web-harness.js");
const ROOT = H.ROOT;
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, "web");
const A = require(path.join(WEB, "shared", "chat-access.js"));
const { MEMBER_SCRIPTS } = require("./members-web.js");
const FX = JSON.parse(fs.readFileSync(path.join(ROOT, "scripts", "tests", "fixtures", "chat-access-v1.json"), "utf8"));
const EN = JSON.parse(fs.readFileSync(path.join(ROOT, "data", "i18n", "en.json"), "utf8"));

/** en.json's words by key, [[term]] marks shown as their words. */
function t(key) {
  const v = key.split(".").reduce((o, k) => (o && typeof o === "object" ? o[k] : undefined), EN);
  return typeof v === "string" ? v.replace(/\[\[([^\]|]+)(?:\|[^\]]+)?\]\]/g, "$1") : key;
}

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

const all = (root) => { const out = []; const walk = (n) => { for (const c of n.children) { out.push(c); walk(c); } }; walk(root); return out; };

test("1. the website's rules give every answer of the shared fixture", () => {
  const rank = (w) => A.RANKS[w];
  for (const [role, trust, want] of FX.roles) assert.strictEqual(A.rankForMember(role, trust), rank(want), "role " + JSON.stringify(role));
  for (const [read, who, want] of FX.reads) assert.strictEqual(A.mayRead(read, rank(who)), want, "read " + read + " by " + who);
  for (const [read, post, want] of FX.normalized) assert.strictEqual(A.normalizedPost(read, post), want, "normalized " + read + "/" + post);
  for (const [content, n] of FX.links) assert.strictEqual(A.linksIn(content), n, "links in " + content);
  for (const [content, yes] of FX.attachments) assert.strictEqual(A.carriesAttachment(content), yes, "attachment in " + content);
  for (const [content, yes] of FX.mass_mentions) assert.strictEqual(A.massMention(content), yes, "a call on everyone in " + content);
  for (const p of FX.posts) assert.strictEqual(A.postRefusal(p.read, p.post, rank(p.rank), p.content), p.refusal, "post " + JSON.stringify(p));
  assert.strictEqual(A.readPurpose(FX.purpose[0], FX.purpose[1]), FX.purpose[2]);
  assert.strictEqual(A.MAIN_CHANNEL, FX.main_channel, "the channel every server has, as the Rust twin names it");
  assert.strictEqual(A.readLevel("public"), "members", "a word that names no level is the safe default");
});

// ── 2. The read-only view ──

const READ_HTML = fs.readFileSync(path.join(WEB, "chat", "read.html"), "utf8");
const IDS = ["read-tabs", "read-refresh", "read-list", "read-status", "read-join"];

async function bootRead(answers) {
  const doc = H.fakeDocument();
  for (const id of IDS) {
    const e = doc.createElement(id === "read-refresh" ? "button" : id === "read-join" ? "a" : "div");
    e.setAttribute("id", id);
    if (id === "read-refresh") doc.getElementById("read-tabs").appendChild(e);
    else doc.body.appendChild(e);
  }
  const asked = [];
  const fetch = (url) => {
    asked.push(String(url));
    const p = String(url).split("?")[0];
    const body = answers[p];
    const a = typeof body === "function" ? body(String(url)) : body;
    if (a === undefined || a === 401) return Promise.resolve({ ok: false, status: a || 404, json: () => Promise.resolve({ error: "no" }) });
    return Promise.resolve({ ok: true, status: 200, json: () => Promise.resolve(JSON.parse(JSON.stringify(a))) });
  };
  const ctx = { document: doc, fetch, console, Date, URLSearchParams, encodeURIComponent, URL, TextEncoder };
  ctx.window = ctx;
  ctx.i18n = { t, hint: (el, key) => { el.setAttribute("data-i18n-tip", key); el.setAttribute("data-tip-desc", t(key)); return el; } };
  vm.createContext(ctx);
  for (const rel of ["shared/message-links.js", "shared/room-headings.js", "shared/theme-values.js", "shared/person-color.js", "chat/read.js"]) vm.runInContext(fs.readFileSync(path.join(WEB, rel), "utf8"), ctx, { filename: rel });
  await H.settle();
  return { doc, asked, ctx };
}

test("2. a visitor without a name reads the channels anyone may read, as plain words, with no box to type in", async () => {
  const posts = [
    { type: "chat", from: "", from_name: "ann", content: "see https://a.example and more", timestamp: 1_792_800_000_000, channel: "global" },
    { type: "chat", from: "", from_name: "bob", content: "<b>not markup</b>", timestamp: 1_792_800_060_000, channel: "global" },
  ];
  const { doc, asked } = await bootRead({
    "/api/channels": { channels: [{ id: "global", name: "global" }, { id: "announcements", name: "announcements" }] },
    "/api/messages": (u) => (u.includes("channel=global") ? { messages: posts, cursor: 2 } : { messages: [], cursor: 0 }),
  });
  const tabs = all(doc.getElementById("read-tabs")).filter((e) => e.className === "read-tab");
  assert.deepStrictEqual(tabs.map((b) => b.textContent), ["#global", "#announcements"], "the channels the server lists");
  assert.strictEqual(tabs[0].getAttribute("aria-selected"), "true", "the first is open");
  assert.strictEqual(tabs[0].getAttribute("data-i18n-tip"), "chat_read.channel_hint", "each with its hint");
  assert.ok(asked.some((u) => u.startsWith("/api/messages?channel=global")), "it reads #global without a key");
  for (const u of asked) assert.ok(u.startsWith("/api/"), "only this server: " + u);
  const rows = all(doc.getElementById("read-list")).filter((e) => e.className === "read-line");
  assert.strictEqual(rows.length, 2);
  rows.reverse(); // the page has the newest first
  assert.ok(rows[0].textContent.startsWith("ann"), "the poster's name");
  assert.ok(rows[0].textContent.includes("see https://a.example and more"), "the words as written (a file by its name: chat-read-files-web.test.js)");
  assert.ok(rows[1].textContent.includes("<b>not markup</b>"), "words from the server stay words");
  const made = all(doc.body).map((e) => e.tagName);
  for (const tag of ["A", "IMG", "TEXTAREA", "INPUT", "VIDEO", "AUDIO"]) {
    assert.ok(!made.includes(tag) || (tag === "A" && made.filter((x) => x === "A").length === 1), "no " + tag + " made from a post (the one A is the join button)");
  }
  // The page itself: no box to type in, the one button, and no search engine keeping it.
  assert.ok(!/<textarea|<input/i.test(READ_HTML), "read.html has no box to type in");
  assert.ok(READ_HTML.includes('href="/start?welcome=1&amp;return=/chat"') && READ_HTML.includes('data-i18n="chat_read.join"'), "Choose a name to join in opens the welcome step and comes back to the chat");
  assert.ok(/<meta name="robots" content="noindex/.test(READ_HTML), "search engines are asked not to keep people's words");
  // /chat sends a browser with no key here.
  // (the preflight runs from web/chat/index-preflight.js since the page keeps no inline script, 2026-11-20)
  const index = fs.readFileSync(path.join(WEB, "chat", "index-preflight.js"), "utf8");
  assert.ok(index.includes("location.replace('/chat/read' + hash)"), "/chat sends a visitor with no key to the read-only view (a link's channel kept: chat-links-web.test.js 6)");
});

test("2b. an empty channel and a server with none say so", async () => {
  const empty = await bootRead({ "/api/channels": { channels: [{ id: "global", name: "global" }] }, "/api/messages": { messages: [], cursor: 0 } });
  assert.strictEqual(empty.doc.getElementById("read-status").textContent, t("chat_read.empty"));
  const none = await bootRead({ "/api/channels": { channels: [] } });
  assert.strictEqual(none.doc.getElementById("read-status").textContent, t("chat_read.no_channels"));
  assert.ok(!none.asked.some((u) => u.startsWith("/api/messages")), "nothing is read when nothing may be");
});

// ── 3 and 4. The chat page ──

function loadChat() {
  const doc = H.fakeDocument();
  const audience = doc.createElement("div");
  audience.setAttribute("id", "chat-audience");
  doc.body.appendChild(audience);
  const document = new Proxy({}, {
    get(_t, p) {
      if (p === "createElement") return (tag) => doc.createElement(tag);
      if (p === "createTextNode") return (s) => doc.createTextNode(s);
      if (p === "getElementById") return (id) => (id === "chat-audience" ? audience : anything());
      return anything();
    },
  });
  const ctx = {
    console: { log() {}, warn() {}, error() {}, info() {}, debug() {} },
    document, navigator: anything(),
    location: { hash: "", host: "u.example", origin: "https://u.example", protocol: "https:", pathname: "/chat", search: "", reload() {} },
    localStorage: anything(), sessionStorage: anything(),
    fetch: () => Promise.reject(new Error("no network in tests")),
    setTimeout: () => 0, clearTimeout: () => {}, setInterval: () => 0, clearInterval: () => {},
    WebSocket: Object.assign(function () { return anything(); }, { OPEN: 1, CONNECTING: 0, CLOSED: 3 }),
    addEventListener: () => {}, removeEventListener: () => {}, matchMedia: () => anything(),
    requestAnimationFrame: () => 0, Notification: anything(),
    crypto: new Proxy(anything(), { get: (t, p) => (p === "getRandomValues" ? (a) => globalThis.crypto.getRandomValues(a) : t[p]) }), // safe-markup.js's handler tokens
    TextEncoder, TextDecoder, URLSearchParams, URL, CustomEvent: function () {},
  };
  ctx.window = ctx;
  ctx.self = ctx;
  vm.createContext(ctx);
  const run = (rel) => vm.runInContext(fs.readFileSync(path.join(WEB, rel), "utf8"), ctx, { filename: rel });
  run("shared/i18n-en.js");
  run("shared/i18n.js");
  run("shared/safe-markup.js"); // as the pages load it in their <head> (hosArg, hosNum, hosOn; 2026-11-20)
  run("shared/events.js");
  run("shared/chat-access.js");
  run("shared/keep-time.js"); // how long a room keeps its messages (2026-12-24), the same way
  run("shared/chat-commands.js"); // what a typed command is (2026-12-21), as web/chat/index.html loads it before app.js
  run("shared/message-links.js"); // what in a message is a link (2026-12-22), before app.js the same way
  run("shared/names.js"); // the name rules (2026-12-22), the same way
  run("shared/key-store.js");
  for (const rel of MEMBER_SCRIPTS) run(rel); // who is on the server (2026-12-24), before app.js the same way
  run("shared/keys-once.js");
  run("chat/app.js");
  run("chat/chat-my-name.js"); // who I am here, and what a command does
  ctx.hosIcon = () => "";
  // app.js escapes through an element's innerHTML; the stand-in elements refuse it, so a plain escaper stands in.
  ctx.esc = (str) => String(str).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
  const set = (js) => vm.runInContext(js, ctx);
  return { ctx, audience, set };
}

test("3. the line above the box says who can read the channel and what I may post", () => {
  const { audience, set } = loadChat();
  set("myKey = 'me'; activeDmPartner = null; activeChannel = 'global'; peerData = { me: { public_key: 'me', role: '' } };");
  set("channelList = [{ id: 'global', name: 'global', read_level: 'anyone', post_level: 'members' }, { id: 'lounge', name: 'lounge', read_level: 'members', post_level: 'members' }, { id: 'announcements', name: 'announcements', read_level: 'anyone', post_level: 'mods' }];");
  set("renderAudienceLine()");
  assert.strictEqual(audience.hidden, false);
  assert.strictEqual(audience.textContent.trim(), t("chat.access_read_anyone") + " " + t("chat.access_one_link"), "Anyone, then the one-link rule for a member below verified");
  const badge = all(audience).find((e) => e.className.includes("ch-level"));
  assert.ok(badge && badge.getAttribute("data-level") === "anyone", "the level badge first (6.1)");
  assert.strictEqual(badge.getAttribute("data-tip-desc"), "Who can read: Anyone. Who can post: Members.", "its hint says who can read and post");
  assert.strictEqual(badge.getAttribute("role"), "img");
  const term = all(audience).find((e) => e.getAttribute("data-term"));
  assert.ok(term && term.getAttribute("data-term") === "verified_member", "its word verified opens the Verified glossary card");

  set("activeChannel = 'lounge'; peerData.me.role = 'verified'; renderAudienceLine()");
  assert.strictEqual(audience.textContent.trim(), t("chat.access_read_members"), "a Members channel, for a verified member: no more");

  set("activeChannel = 'announcements'; peerData.me.role = ''; renderAudienceLine()");
  assert.strictEqual(all(audience).find((e) => e.className.includes("ch-level")).getAttribute("data-tip-desc"), "Who can read: Anyone. Who can post: Moderators and admins.");
  assert.strictEqual(audience.textContent.trim(), t("chat.access_read_anyone") + " " + t("chat.access_post_mods"), "why I cannot post here");

  // The channel list draws the same badge (chat-ui.js, from app.js chatLevelBadgeHtml).
  const listBadge = set("chatLevelBadgeHtml(channelList[2])");
  assert.ok(listBadge.includes('data-level="anyone"') && listBadge.includes('data-tip-desc="Who can read: Anyone. Who can post: Moderators and admins."'), "the channel list's badge: " + listBadge);
  assert.ok(fs.readFileSync(path.join(WEB, "chat", "chat-ui.js"), "utf8").includes("chatLevelBadgeHtml(ch) +"), "chat-ui.js puts it beside each channel's name");
  set("activeDmPartner = 'someone'; renderAudienceLine()");
  assert.strictEqual(audience.hidden, true, "a direct message is no channel");

  const index = fs.readFileSync(path.join(WEB, "chat", "index.html"), "utf8");
  assert.ok(index.indexOf('id="chat-audience"') > 0 && index.indexOf('id="chat-audience"') < index.indexOf('id="input-area"'), "just above the box you type in");
  assert.ok(index.indexOf('src="/shared/chat-access.js') < index.indexOf('src="/chat/app.js'), "the rules load before app.js");
});

// BUG-469 (2026-12-24): the same line then says how long the room keeps its messages, from the
// server's own number (GET /api/server-operator). Seen red 2026-12-24 against the website before:
// "A.keptWords is not a function"; and with only the page's part taken out, "asked once" (left []).
test("3b. the line above the box says how long the room keeps its messages", async () => {
  const { ctx, audience, set } = loadChat();
  const asked = [];
  ctx.fetch = (url) => { asked.push(url); return Promise.resolve({ ok: true, json: () => Promise.resolve({ keeps: { room_message_minutes: 525600 } }) }); };
  set("myKey = 'me'; activeDmPartner = null; activeChannel = 'global'; peerData = { me: { public_key: 'me', role: 'verified' } };");
  set("channelList = [{ id: 'global', name: 'global', read_level: 'anyone', post_level: 'members' }, { id: 'quick', name: 'quick', read_level: 'anyone', post_level: 'members', keep_minutes: 5 }];");
  set("renderAudienceLine(); renderAudienceLine();");
  assert.strictEqual(audience.textContent.trim(), t("chat.access_read_anyone"), "nothing is said while the server has not answered");
  await new Promise((r) => setImmediate(r));
  assert.deepStrictEqual(asked, ["/api/server-operator"], "asked once");
  assert.strictEqual(audience.textContent.trim(), t("chat.access_read_anyone") + " Messages here are kept for one year. Pinned ones stay.");
  set("activeChannel = 'quick'; renderAudienceLine();");
  assert.strictEqual(audience.textContent.trim(), t("chat.access_read_anyone") + " Messages here are kept for 5 minutes. Pinned ones stay.", "a room's own time");
});

test("4. a poster below verified has links, pictures and files drawn as plain words", () => {
  const { ctx, set } = loadChat();
  set("myKey = 'me'; activeDmPartner = null; activeChannel = 'global'; peerData = { ann: { role: '' }, vic: { role: 'verified' } };");
  const body = (from) => vm.runInContext("formatBody", ctx)("see https://a.example and https://u.example/uploads/1_cat.png", from);
  const plain = body("ann");
  assert.ok(!plain.includes("<a ") && !plain.includes("img-placeholder") && !plain.includes("file-card"), "no link, picture or card: " + plain);
  assert.ok(plain.includes("https://a.example"), "the address is there to read");
  const verified = body("vic");
  assert.ok(verified.includes("<a ") && verified.includes("img-placeholder"), "a verified poster's link and picture: " + verified);
  set("activeDmPartner = 'ann'");
  assert.ok(body("ann").includes("<a "), "in a direct message links are drawn as before");
});

// ── 5. The Server settings page's Channels panel ──

// One Save for the table (2026-12-19), the operator: "Can we change this channel section to a single
// save button. We can put the save button at the end of the row with the column titles. Also you see
// the column displacement from admins and moderators? We should fix that." Seen red 2026-12-19 on
// server-settings-console.js as it was (a Save on every row, each row its own flex line): "one grid
// holds the titles and the rows, so every column lines up under its title".
test("5. the Server settings page's Channels panel: one Save at the end of the titles, every changed row saved, a line per row", async () => {
  const doc = H.fakeDocument();
  const list = doc.createElement("div");
  list.setAttribute("id", "channels-list");
  const statusEl = doc.createElement("div");
  statusEl.setAttribute("id", "channels-status");
  doc.body.append(list, statusEl);
  const ran = [];
  const chan = (id, read, post) => ({ id, name: id, read_level: read, post_level: post, pinned_text: "About #" + id, heading: id === "news" ? "Papers" : "", keep_minutes: id === "announcements" ? 0 : null });
  const view = { server_keep_minutes: 525600, pinned_text_ceiling: 1000, heading_ceiling: 40, channels: [chan("announcements", "anyone", "mods"), chan("lounge", "members", "members"), chan("news", "members", "members")], read_levels: A.READ_LEVELS, post_levels: A.POST_LEVELS };
  const ctx = { document: doc, console };
  ctx.window = ctx;
  const tp = (key, vars) => t(key).replace(/\{\{(\w+)\}\}/g, (_m, k) => (vars && k in vars ? String(vars[k]) : ""));
  ctx.i18n = { t: tp, tn: (key, n) => tp(key + (n === 1 ? ".one" : ".other"), { n }), hint: (el, key) => { el.setAttribute("data-i18n-tip", key); el.setAttribute("data-tip-desc", t(key)); return el; } };
  ctx.HosAdminActions = {
    adminRun: async (action, inputs) => {
      ran.push([action, inputs]);
      if (inputs.channel === "news") throw new Error("There is no channel #news.");
      if (!inputs.channel) { view.server_keep_minutes = inputs.minutes; return { message: "done", data: JSON.parse(JSON.stringify(view)) }; }
      const c = view.channels.find((x) => x.id === inputs.channel);
      if (action === "channels.length") c.max_chars = inputs.max_chars;
      else if (action === "channels.pinned_text") c.pinned_text = inputs.text;
      else if (action === "channels.keep") c.keep_minutes = inputs.minutes < 0 ? null : inputs.minutes;
      else if (action === "channels.heading") c.heading = inputs.heading;
      else { c.read_level = inputs.read; c.post_level = inputs.post; }
      return { message: "done", data: JSON.parse(JSON.stringify(view)) };
    },
  };
  vm.createContext(ctx);
  vm.runInContext(fs.readFileSync(path.join(WEB, "shared", "keep-time.js"), "utf8"), ctx, { filename: "keep-time.js" });
  vm.runInContext(fs.readFileSync(path.join(WEB, "pages", "server-settings-console.js"), "utf8"), ctx, { filename: "server-settings-console.js" });
  ctx.hosAdminChannels.renderChannels(JSON.parse(JSON.stringify(view)));

  const grid = all(list).find((e) => e.className.includes("channel-access-grid"));
  assert.ok(grid, "one grid holds the titles and the rows, so every column lines up under its title");
  const rows = all(grid).filter((e) => e.className.includes("channel-access-row"));
  const titles = rows[0];
  assert.ok(titles.className.includes("channel-access-titles"), "the first row is the column titles");
  const saves = all(list).filter((e) => e.tagName === "BUTTON");
  assert.strictEqual(saves.length, 1, "one Save for the whole table");
  assert.ok(all(titles).includes(saves[0]), "the column titles' row holds no Save");
  const save = saves[0];
  assert.strictEqual(save.textContent, t("admin.channels_save"));
  assert.strictEqual(save.getAttribute("data-i18n-tip"), "admin.channels_save_hint", "with its hint");
  assert.strictEqual(save.disabled, true, "Save is greyed while nothing has changed");
  const cells = (row) => row.children.length;
  assert.ok(rows.every((r) => cells(r) === 5), "every row, the titles' included, has the same five cells");

  const rowOf = (id) => rows.find((r) => r.getAttribute("data-channel") === id);
  const lounge = rowOf("lounge");
  assert.ok(lounge && lounge.textContent.includes("#lounge"), "the channel's row");
  const selects = (row) => all(row).filter((e) => e.tagName === "SELECT");
  assert.strictEqual(selects(lounge).length, 2, "Who can read and Who can post");
  assert.deepStrictEqual(selects(lounge).map((s) => s.value), ["members", "members"], "each shows the channel's level");
  assert.deepStrictEqual(all(selects(lounge)[1]).map((o) => o.textContent), [t("chat.level_members"), t("chat.level_verified"), t("chat.level_mods")]);
  assert.strictEqual(selects(lounge)[0].getAttribute("data-i18n-tip"), "admin.channels_read_hint", "with its hint");

  selects(lounge)[0].value = "anyone";
  selects(lounge)[0].dispatch("change");
  assert.strictEqual(save.disabled, false, "a change makes Save live");
  selects(lounge)[1].value = "mods";
  selects(lounge)[1].dispatch("change");
  selects(rowOf("news"))[1].value = "verified";
  selects(rowOf("news"))[1].dispatch("change");
  // A channel's own longest line (GitHub #85, BUG-602): its number box, saved by channels.length.
  const lengthBox = (row) => all(row).find((e) => e.tagName === "INPUT" && e.className.includes("srv-number"));
  assert.ok(lengthBox(lounge), "each row has its Longest line box");
  assert.strictEqual(lengthBox(lounge).value, "0", "0: each poster's role limit");
  assert.strictEqual(lengthBox(lounge).getAttribute("data-i18n-tip"), "server_settings.page.channel_max_chars_box_hint", "with its hint");
  lengthBox(lounge).value = "10000";
  lengthBox(lounge).dispatch("input");
  // The text pinned at a channel's top (chat-channels.md section 8): its own line under the row.
  // Seen red 2026-12-24 with the page not sending it: "one Save sends every changed row, ...".
  const pinnedBoxes = () => all(list).filter((e) => e.tagName === "TEXTAREA");
  assert.deepStrictEqual(pinnedBoxes().map((e) => e.value), ["About #announcements", "About #lounge", "About #news"], "each channel's pinned text, under its row");
  assert.strictEqual(pinnedBoxes()[1].getAttribute("maxlength"), "1000", "as long as the server keeps");
  assert.strictEqual(pinnedBoxes()[1].getAttribute("data-i18n-tip"), "server_settings.page.pinned_text_hint", "with its hint");
  pinnedBoxes()[1].value = "  Games and rest.\nBe kind.  ";
  pinnedBoxes()[1].dispatch("input");
  // How long a channel keeps its messages (section 9), under its pinned text, and the server's own
  // time under them all; before Save it says what a shorter time deletes. Seen red 2026-12-24 with the
  // time not sent, with "as the server" sent as 0 (forever), and with no warning ("what goes at once, ...").
  const keepLines = () => all(list).filter((e) => e.className === "channel-keep");
  const keepOf = (line) => { const [n, u] = all(line).filter((e) => e.tagName === "INPUT" || e.tagName === "SELECT"); return { n, u, warn: all(line).find((e) => e.className === "channel-keep-warn").textContent }; };
  assert.strictEqual(keepLines().length, 4, "one under each channel, and the server's own");
  assert.deepStrictEqual(keepLines().map((l) => keepOf(l).u.value), ["forever", "server", "server", "days"], "as the server until a channel is given its own");
  const choose = (line, unit, n) => { const k = keepOf(line); k.u.value = unit; k.u.dispatch("change"); k.n.value = String(n); k.n.dispatch("input"); };
  choose(keepLines()[1], "minutes", 15);
  assert.strictEqual(keepOf(keepLines()[1]).warn, tp("keep_time.shorter_room", { name: "lounge", time: "15 minutes" }), "what goes at once, said before Save");
  choose(keepLines()[0], "server", 30); // sent as such, never as forever
  assert.strictEqual(keepOf(keepLines()[0]).warn, tp("keep_time.shorter_room", { name: "announcements", time: t("keep_time.year") }), "nor does going by the server pass unsaid");
  choose(keepLines()[3], "days", 700);
  assert.strictEqual(keepOf(keepLines()[3]).warn, "", "a longer time deletes nothing");
  // The heading a channel stands under in the list of rooms (section 10). Seen red 2026-12-24 with it
  // not sent, and with its box without a hint or an end.
  const headingBoxes = () => all(list).filter((e) => e.className === "hos-text channel-heading");
  assert.deepStrictEqual(headingBoxes().map((e) => e.value), ["", "", "Papers"], "each channel's heading");
  assert.strictEqual(headingBoxes()[1].getAttribute("maxlength"), "40", "as long as the server keeps");
  assert.strictEqual(headingBoxes()[1].getAttribute("data-i18n-tip"), "server_settings.page.heading_hint", "with its hint");
  headingBoxes()[1].value = " The ship ";
  headingBoxes()[1].dispatch("input");
  save.click();
  await H.settle();
  // Compared as JSON: the inputs objects were made in the page's own realm.
  assert.strictEqual(
    JSON.stringify(ran),
    JSON.stringify([["channels.keep", { channel: "announcements", minutes: -1 }], ["channels.access", { channel: "lounge", read: "anyone", post: "mods" }], ["channels.length", { channel: "lounge", max_chars: 10000 }], ["channels.pinned_text", { channel: "lounge", text: "Games and rest.\nBe kind." }], ["channels.keep", { channel: "lounge", minutes: 15 }], ["channels.heading", { channel: "lounge", heading: "The ship" }], ["channels.access", { channel: "news", read: "members", post: "verified" }], ["channels.keep", { minutes: 1008000 }]]),
    "one Save sends every changed row, and only those, with what was picked"
  );
  const lines = all(statusEl).filter((e) => e.tagName === "P");
  assert.deepStrictEqual(
    lines.map((l) => [l.className, l.textContent]),
    [
      ["ok", tp("server_settings.page.channels_saved_row", { name: "announcements", what: t("keep_time.label") })],
      ["ok", tp("server_settings.page.channels_saved_row", { name: "lounge", what: t("chat.level_read_label") + ", " + t("chat.level_post_label") + ", " + t("server_settings.page.col_max_chars") + ", " + t("server_settings.page.pinned_text") + ", " + t("keep_time.label") + ", " + t("server_settings.page.heading") })],
      ["err", tp("server_settings.page.channels_not_saved_row", { name: "news", why: "There is no channel #news." })],
      ["ok", tp("keep_time.server_saved", { time: "700 days" })],
    ],
    "a line per row: what it saved, or what failed and why"
  );
  const after = all(list).filter((e) => e.className.includes("channel-access-row") && e.getAttribute("data-channel"));
  const now = (id) => selects(after.find((r) => r.getAttribute("data-channel") === id)).map((s) => s.value);
  assert.deepStrictEqual(now("lounge"), ["anyone", "mods"], "the table draws the server's answer");
  assert.deepStrictEqual(now("news"), ["members", "verified"], "a row that failed keeps what was picked");
  const saveAfter = all(list).find((e) => e.tagName === "BUTTON");
  assert.strictEqual(saveAfter.disabled, false, "and Save stays live for it");

  const adminHtml = fs.readFileSync(path.join(WEB, "pages", "server-settings.html"), "utf8");
  assert.ok(adminHtml.includes('id="channels-panel"') && adminHtml.includes('id="channels-list"'), "server-settings.html has the panel");
  assert.match(adminHtml, /\.channel-access-grid\s*\{[^}]*display:\s*grid[^}]*grid-template-columns:\s*repeat\(5, max-content\)/, "the table is one grid of five columns, each as wide as its widest cell");
  assert.match(adminHtml, /\.channel-access-row\s*\{\s*display:\s*contents;/, "each row lays its cells into the grid's columns");
  assert.ok(adminHtml.indexOf('src="/shared/i18n.js"') < adminHtml.indexOf("/shared/shell.js"), "the words load before the shell");
});
// ── 6. A room that is gone ──

// docs/design/chat-channels.md section 2: a browser whose last room was #general (its
// humanity_channel) when the server renamed it to #global, or a room an admin deleted, lands in
// #global once the channel list arrives, else in the first room listed; a room that is there, a
// direct message and a group stay where they are. No name is carried over: what any deleted room
// does. Seen red 2026-11-02 with landIfRoomGone's call taken out of updateChannelList: "a room
// that is gone lands in #global" (actual 'general').
test("6. a room that is gone lands in #global, else in the first room listed", () => {
  const { ctx, set } = loadChat();
  // What switchChannel calls from the chat's other scripts, and the history it fetches.
  for (const f of ["renderDmList", "loadPinsForChannel", "loadReactionsForChannel", "renderGroupList"]) ctx[f] = () => {};
  ctx.loadHistory = () => Promise.resolve();
  ctx.messageReactions = {};
  set("myKey = 'me'; activeDmPartner = null; activeChannel = 'general'; peerData = { me: { public_key: 'me', role: '' } };");
  const rooms = "[{ id: 'announcements', name: 'announcements' }, { id: 'local', name: 'local' }, { id: 'global', name: 'global' }, { id: 'feedback', name: 'feedback' }]";
  set("updateChannelList(" + rooms + ")");
  assert.strictEqual(set("activeChannel"), "global", "a room that is gone lands in #global");
  set("activeChannel = 'deleted'; updateChannelList([{ id: 'announcements', name: 'announcements' }, { id: 'local', name: 'local' }])");
  assert.strictEqual(set("activeChannel"), "announcements", "without #global, the first room listed");
  set("activeChannel = 'local'; updateChannelList(" + rooms + ")");
  assert.strictEqual(set("activeChannel"), "local", "a room that is there stays");
  set("activeChannel = 'deleted'; activeDmPartner = 'ann'; updateChannelList(" + rooms + ")");
  assert.strictEqual(set("activeChannel"), "deleted", "a direct message is no room of the server's");
});
