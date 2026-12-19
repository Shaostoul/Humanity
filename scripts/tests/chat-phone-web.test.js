// The website's chat on a phone (2026-11-27; docs/design/chat-layout.md, "The phone layout", rung
// 5): the desktop app's phone layout (src/gui/pages/chat/phone.rs, phone_header.rs,
// composer_tools.rs) mirrored under the chat's phone width. The operator, 2026-11-27: "We still
// want to work on the phone since we need it to be usable to have people test it for us."
//
// What it holds, from the files themselves (web/chat/phone.css, chat-phone.js, index.html and the
// stylesheets around them; HOS_WEB_DIR points it at another copy of web/, used to see it red):
//   - ONE ROW above the messages under the site's menu: the page's own header row and the server
//     strip fold into the room bar (the Rooms arrow, "server / # room" over the description, the
//     room menu), and the room header's own row is not drawn there;
//   - the rows above the messages at most a fifth of the operator's phone (843 of its 915 points
//     visible): the site's menu as phones draw it, plus the room bar;
//   - the box on its own row across the whole width, and Attach, the message tools and Send in one
//     row under it, the search, the pins, the help and the command palette in the tools menu;
//   - a desktop unchanged: the phone's controls hidden outside the phone width;
//   - every word by key (data/i18n/en.json), each control with its hint.
//
// RED FIRST (2026-11-27): run against web/ before the change (HOS_WEB_DIR at a copy of main's web/)
// all eight tests failed, the stylesheet's on "web/chat/phone.css is missing" and the title's on
// "Cannot find module '...\web\chat\chat-phone.js'"; with phone.css present but the room bar's
// height left out, "the rows above the messages take 37 + undefined of 843".
//
// Run: node --test scripts/tests/chat-phone-web.test.js

"use strict";

const { test } = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");

const ROOT = path.join(__dirname, "..", "..");
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, "web");
const read = (rel) => {
  const p = path.join(WEB, rel);
  assert.ok(fs.existsSync(p), `web/${rel} is missing`);
  return fs.readFileSync(p, "utf8");
};
const EN = JSON.parse(fs.readFileSync(path.join(ROOT, "data", "i18n", "en.json"), "utf8"));
const word = (key) => key.split(".").reduce((o, k) => (o ? o[k] : undefined), EN);

/** The operator's phone, in CSS pixels: 412 wide, 915 tall, 843 between its bars. */
const PHONE = { width: 412, visible: 843 };

/** The rules of a stylesheet's text: [{ media, selector, decls }], one level of @media. */
function rules(css) {
  const out = [];
  const text = css.replace(/\/\*[\s\S]*?\*\//g, "");
  let i = 0;
  const block = (from) => {
    let depth = 0;
    for (let j = from; j < text.length; j++) {
      if (text[j] === "{") depth++;
      else if (text[j] === "}" && --depth === 0) return j;
    }
    return text.length;
  };
  const parse = (body, media) => {
    const re = /([^{}]+)\{([^{}]*)\}/g;
    let m;
    while ((m = re.exec(body))) {
      const decls = {};
      for (const d of m[2].split(";")) {
        const k = d.indexOf(":");
        if (k > 0) decls[d.slice(0, k).trim()] = d.slice(k + 1).trim();
      }
      for (const sel of m[1].split(",")) out.push({ media, selector: sel.trim(), decls });
    }
  };
  while (i < text.length) {
    const at = text.indexOf("@media", i);
    if (at < 0) {
      parse(text.slice(i), "");
      break;
    }
    parse(text.slice(i, at), "");
    const open = text.indexOf("{", at);
    const close = block(open);
    parse(text.slice(open + 1, close), text.slice(at + 6, open).trim());
    i = close + 1;
  }
  return out;
}

/** The declarations for `selector` (exact) under `media` ("" for none), merged in order. */
function declsOf(all, selector, media) {
  const d = {};
  for (const r of all) if (r.selector === selector && r.media === media) Object.assign(d, r.decls);
  return d;
}

const PHONE_MEDIA = "(max-width: 640px)";
const px = (v) => {
  const m = /^(-?[\d.]+)px/.exec(String(v || ""));
  return m ? Number(m[1]) : undefined;
};

test("the chat's phone width is the one the chat's other stylesheets use", () => {
  for (const f of ["chat/layout.css", "chat/inputs.css", "chat/sidebar.css", "chat/phone.css"]) {
    assert.ok(read(f).includes("@media " + PHONE_MEDIA), `web/${f} has no ${PHONE_MEDIA} rules`);
  }
});

test("one row above the messages: the page's header and the server strip fold into the room bar", () => {
  const css = rules(read("chat/phone.css"));
  const header = declsOf(css, "#chat-screen > header", PHONE_MEDIA);
  assert.strictEqual(header.height, "0", "the page's own header row still takes room on a phone");
  const strip = declsOf(css, "body.chat-phone #hos-server-strip", PHONE_MEDIA);
  assert.strictEqual(strip.height, "0", "the server strip still takes room on the phone's chat");
  const bar = declsOf(css, "#room-bar", PHONE_MEDIA);
  assert.strictEqual(bar.display, "flex", "the room bar is not one row");
  assert.ok(px(bar.height) && px(bar.height) <= 50, `the room bar is ${bar.height} tall, more than one row a finger tall`);
  assert.match(declsOf(css, "#room-bar #channel-header", PHONE_MEDIA).display || "", /none/, "the room header's own row is still drawn on a phone");
  for (const id of ["#room-bar-rooms", "#room-bar-menu"]) {
    const d = declsOf(css, id, PHONE_MEDIA);
    assert.ok(px(d.width) >= 44 && px(d.height) >= 44, `${id} is smaller than a finger (${d.width} x ${d.height})`);
  }
  const line = declsOf(css, "#room-bar-line", PHONE_MEDIA);
  assert.strictEqual(line["text-overflow"], "ellipsis", "a long server and room run out of the title's line");
  assert.strictEqual(line["white-space"], "nowrap", "the title wraps onto a second row");
});

// The operator, 2026-12-19: "On the dedicated chat page we have two locations where it shows what
// server is our active one. The top just under the life button that we want to get rid of". On a
// computer's width the Chat page (and the chat box, which is the same page) draws no server strip;
// on a phone's width it still folds into the room bar (the test above). Seen red 2026-12-19 on
// layout.css as it was, which hid the strip only in the chat box: "the Chat page draws the server
// strip on a computer's width".
test("on a computer's width the Chat page draws no server strip: its rooms list names the server", () => {
  const css = rules(read("chat/layout.css"));
  const strip = declsOf(css, "#hos-server-strip", "(min-width: 641px)");
  assert.match(strip.display || "", /^none/, "the Chat page draws the server strip on a computer's width");
});

test("the rows above the messages take at most a fifth of the operator's phone", () => {
  // The site's menu as phones draw it (shell.js: the nav's spacer under 768 px).
  const shell = read("shared/shell.js");
  const nav = /@media \(max-width: 768px\)[\s\S]*?\.hub-nav-spacer \{ height: (\d+)px; \}/.exec(shell);
  assert.ok(nav, "the site's menu height on a phone was not found in shell.js");
  const bar = declsOf(rules(read("chat/phone.css")), "#room-bar", PHONE_MEDIA);
  const above = Number(nav[1]) + px(bar.height) + 1; // the room bar's line under it
  assert.ok(above <= PHONE.visible / 5, `the rows above the messages take ${nav[1]} + ${bar.height} of ${PHONE.visible}`);
});

test("the box has its own row across the width, and Attach, the tools and Send a row under it", () => {
  const css = rules(read("chat/phone.css"));
  const box = declsOf(css, "#composer-box", PHONE_MEDIA);
  assert.strictEqual(box["flex-wrap"], "wrap", "the composer's controls share the box's row");
  const input = declsOf(css, "#composer-box #msg-input", PHONE_MEDIA);
  assert.strictEqual(input.order, "-1", "the box is not first");
  assert.match(input.flex || "", /^1 0 100%$/, "the box does not take the whole row");
  for (const id of ["#cmd-palette-btn", "#composer-search-btn", "#composer-pins-btn", "#help-btn"]) {
    assert.strictEqual(declsOf(css, "#composer-box " + id, PHONE_MEDIA).display, "none", `${id} still stands in the phone's composer (it belongs in the tools menu)`);
  }
  const tools = declsOf(css, "#composer-box #composer-tools-btn", PHONE_MEDIA);
  assert.match(tools.display || "", /flex/, "the message tools are not shown on a phone");
  const order = (id) => Number(declsOf(css, "#composer-box " + id, PHONE_MEDIA).order);
  assert.ok(order("#attach-btn") < order("#composer-tools-btn") && order("#composer-tools-btn") < order("#send-btn"), "the row is not Attach, the tools, then Send");
  assert.strictEqual(declsOf(css, "#composer-box #send-btn", PHONE_MEDIA)["margin-left"], "auto", "Send is not at the row's end");
  for (const id of ["#composer-box #attach-btn", "#composer-box #composer-tools-btn", "#composer-box #send-btn"]) {
    assert.ok(px(declsOf(css, id, PHONE_MEDIA)["min-height"]) >= 44, `${id} is shorter than a finger`);
  }
});

test("a desktop is unchanged: the phone's controls are hidden outside the phone width", () => {
  const css = rules(read("chat/phone.css"));
  for (const id of ["#room-bar-rooms", "#room-bar-title", "#room-bar-menu", "#composer-tools-btn"]) {
    assert.strictEqual(declsOf(css, id, "").display, "none", `${id} shows on a desktop`);
  }
  // Nothing outside the phone width touches the page's header, the strip or the room header.
  for (const r of css.filter((r) => r.media === "")) {
    assert.ok(!/header|hos-server-strip|channel-header|composer-box/.test(r.selector), `phone.css styles ${r.selector} on a desktop`);
  }
});

test("the page carries the room bar, the tools button, the stylesheet and the script", () => {
  const html = read("chat/index.html");
  for (const id of ["room-bar", "room-bar-rooms", "room-bar-title", "room-bar-line", "room-bar-desc", "room-bar-menu", "room-bar-list", "composer-tools-btn", "composer-tools-list"]) {
    assert.ok(html.includes(`id="${id}"`), `index.html has no #${id}`);
  }
  // The room header stays inside the room bar, so its own code keeps drawing it.
  const bar = html.indexOf('id="room-bar"');
  assert.ok(bar > 0 && html.indexOf('id="channel-header"') > bar, "the room header is not inside the room bar");
  assert.ok(/href="\/chat\/phone\.css\?v=\d+"/.test(html), "index.html does not load phone.css");
  assert.ok(/src="\/chat\/chat-phone\.js\?v=\d+"/.test(html), "index.html does not load chat-phone.js");
  // Each phone control names its words and its hint by key.
  for (const [id, aria, tip] of [["room-bar-rooms", "chat.phone.rooms", "chat.phone.rooms_hint"], ["room-bar-menu", "chat.phone.menu", "chat.phone.menu_hint"], ["composer-tools-btn", "chat.phone.tools", "chat.phone.tools_hint"]]) {
    const tag = new RegExp(`<button id="${id}"[^>]*>`).exec(html);
    assert.ok(tag, `#${id} is not a button`);
    assert.ok(tag[0].includes(`data-i18n-aria-label="${aria}"`), `#${id} does not name its words by key`);
    assert.ok(tag[0].includes(`data-i18n-tip="${tip}"`), `#${id} has no hint by key`);
  }
});

test("the title reads 'server / # room', and a conversation keeps its own name", () => {
  const P = require(path.join(WEB, "chat", "chat-phone.js"));
  assert.strictEqual(P.phoneTitle("united-humanity.us", "# general"), "united-humanity.us / # general");
  assert.strictEqual(P.phoneTitle("united-humanity.us", "  # general \n "), "united-humanity.us / # general");
  assert.strictEqual(P.phoneTitle("united-humanity.us", "DM: Ada"), "DM: Ada");
  assert.strictEqual(P.phoneTitle("", "# general"), "# general");
  assert.strictEqual(P.phoneTitle("united-humanity.us", ""), "united-humanity.us");
  assert.strictEqual(P.PHONE_MAX_PX, 640, "chat-phone.js and the stylesheets disagree on the phone width");
});

test("every menu item's words and hint are in English by key", () => {
  const P = require(path.join(WEB, "chat", "chat-phone.js"));
  const items = P.ROOM_ITEMS.concat(P.TOOL_ITEMS);
  assert.ok(items.some(([id]) => id === "switch") && items.some(([id]) => id === "info"), "the room menu lost Switch server or About this room");
  for (const id of ["search", "pins", "commands", "palette"]) {
    assert.ok(P.TOOL_ITEMS.some(([i]) => i === id), `the message tools lost ${id}`);
  }
  for (const [id, k, h] of items) {
    assert.strictEqual(typeof word(k), "string", `${id}: ${k} is not in data/i18n/en.json`);
    assert.strictEqual(typeof word(h), "string", `${id}: ${h} is not in data/i18n/en.json`);
  }
});
