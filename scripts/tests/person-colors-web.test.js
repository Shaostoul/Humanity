// The colour of each person's name and picture (2026-12-25). The operator, of #global: "I feel like we should make
// the user names different color from the text. Even the unverified/verified."
//
// Run: node --test scripts/tests/person-colors-web.test.js   (in `just rig-tests`)
//
// What it proves of the website (the app's half: crates/humanity-protocol/src/did.rs,
// src/gui/theme/people_tests.rs and src/gui/pages/chat/person_color_tests.rs, against the same fixture):
//  1. A key has the hue the shared fixture says, and names and pictures are drawn in the colours it says.
//  2. In every ready-made theme, light ones too, every name of all 360 hues is read by WCAG's 4.5 to 1 on
//     everything a name stands on; and theme.css carries the lightness worked out for its two looks.
//  3. In the chat a name has its person's colour by their key: a new name keeps it, the same name under another
//     key has another, a bot and the page's own words have none; somebody quoted has theirs too; a line from
//     another server goes by the name on it.
//  4. The pages that draw names load the script after what it asks for.
//  5. The sent mark is in the green of what went well, not in grey.
//  6. The room that is open is read in every ready-made theme (BUG-NEW-4: in the light ones it was dark on dark).
//
// Seen red 2026-12-25 against copies of web/ (HOS_WEB_DIR), each with one thing broken: the hue taken from the
// key's own letters and not from its id (1), names left as light as their pictures (1 and 2), a name coloured by
// its letters (3), a line from another server by its server alone (3), the visitors' page without the script (4),
// the sent mark in grey (5), the sheet without the light page's row (6: "light: the open room is 1.10 to 1").

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const { MEMBER_SCRIPTS } = require("./members-web.js");

const ROOT = path.join(__dirname, "..", "..");
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, "web");
const read = (rel) => fs.readFileSync(path.join(WEB, rel), "utf8").replace(/\r\n/g, "\n");
const FX = JSON.parse(fs.readFileSync(path.join(__dirname, "fixtures", "person-colors-v1.json"), "utf8"));
const H = require(path.join(WEB, "shared", "theme-values.js"));
Object.assign(globalThis, { HosTheme: H, HosAddLink: require(path.join(WEB, "shared", "add-link.js")), HosBlake3: require(path.join(WEB, "shared", "blake3.js")) });
const P = require(path.join(WEB, "shared", "person-color.js"));
const rgb = (hex) => H.parts(hex).slice(0, 3);

test("1. a key has its hue, and names and pictures their colours, as in the app", () => {
  assert.ok(FX.keys.length >= 5 && FX.texts.length >= 4 && FX.drawn.length >= 6);
  for (const k of FX.keys) {
    assert.equal(HosAddLink.idOfKey(k.key, HosBlake3.hash), k.id, k.what + ": its id");
    assert.equal(P.hueOfKey(k.key), k.hue, k.what + ": its hue");
    assert.equal(P.hueOf(k.id), k.hue, k.what + ": a list that has only the id agrees");
  }
  for (const t of FX.texts) assert.equal(P.hueOf(t.text), t.hue, JSON.stringify(t.text));
  for (const c of FX.drawn) {
    assert.equal(H.people.nameLight(c.strength, c.light, c.grounds.map(rgb)), c.name_light, c.what);
    const at = (light) => c.names.map((_, k) => H.people.hex(light, c.strength, k * 45));
    assert.deepEqual([at(c.name_light), at(c.light)], [c.names, c.pictures], c.what);
  }
});

const GEN = require(path.join(ROOT, "scripts", "gen-theme-css.js"));
const dark = GEN.themeValues(GEN.parseTheme(fs.readFileSync(GEN.RON_PATH, "utf8")));
const themes = JSON.parse(fs.readFileSync(path.join(ROOT, "data", "gui", "looks", "themes.json"), "utf8")).themes;
const light = Object.assign({}, dark, themes.find((t) => t.id === "light").values);
const isLight = (theme) => H.isLight(theme.values.bg_primary || "#000000");
/** Everything a ready-made theme says, its page's own values under what it changes. */
const lookOf = (theme) => Object.assign({}, isLight(theme) ? light : dark, theme.values);

test("2. every name is read in every ready-made theme, and theme.css has the numbers worked out for it", () => {
  assert.ok(themes.length >= 6);
  for (const theme of themes) {
    const look = lookOf(theme);
    const css = H.css(look, () => undefined);
    for (const [grounds, name] of [[H.people.GROUNDS, "--person-name-light"], [H.people.DM_GROUNDS, "--person-name-light-dm"]]) {
      assert.ok(css[name], theme.id + ": " + name + " is worked out");
      for (const ground of grounds) for (let hue = 0; hue < 360; hue++) {
        const seen = H.contrast(rgb(H.people.hex(+css[name], look.person_strength, hue)), rgb(look[ground]));
        assert.ok(seen >= 4.5, `${theme.id}: a name of hue ${hue} on ${ground} is ${seen.toFixed(2)} to 1`);
      }
    }
  }
  const sheet = read("shared/theme.css"), at = sheet.indexOf(':root[data-theme="light"]'), blocks = [[sheet.slice(0, at), dark], [sheet.slice(at), light]];
  for (const [block, look] of blocks) for (const name of ["--person-name-light", "--person-name-light-dm"]) {
    assert.equal(new RegExp("^\\s*" + name + ": ([\\d.]+);", "m").exec(block)?.[1], H.css(look, () => undefined)[name], name + " in theme.css");
  }
  // Another ground alone, as somebody chooses one, brings another lightness along.
  assert.notEqual(H.css({ bg_primary: "#ffffff" }, (n) => light[n])["--person-name-light"], H.css({ bg_primary: "#000000" }, (n) => dark[n])["--person-name-light"]);
});

// ── The chat itself, on a page that takes everything and keeps what it was given ──
function anything() {
  return new Proxy(function () {}, {
    get(_t, prop) {
      if (prop === Symbol.toPrimitive) return () => "";
      if (prop === Symbol.iterator) return function* () {};
      if (prop === "then") return undefined;
      return prop === "length" ? 0 : anything();
    },
    set: () => true, has: () => true, apply: () => anything(), construct: () => anything(),
  });
}
const escapeText = (s) => String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
function element(tag) {
  return new Proxy({ tag, style: {}, dataset: {}, className: "", textContent: "" }, {
    get(t, prop) {
      if (prop === "then") return undefined;
      if (prop === "firstChild") return null;
      if (prop === "innerHTML") return "innerHTML" in t ? t.innerHTML : escapeText(t.textContent);
      if (prop === "toDataURL") return () => "data:,picture";
      return prop in t ? t[prop] : anything();
    },
    set(t, prop, v) { t[prop] = v; return true; },
  });
}
function chat() {
  const drawn = [], keep = new Map();
  const storage = () => { const m = new Map(); return { getItem: (k) => m.get(k) ?? null, setItem: (k, v) => m.set(k, String(v)), removeItem: (k) => m.delete(k) }; };
  const doc = new Proxy({}, { get: (_t, prop) => (prop === "createElement" ? element : prop === "getElementById" ? (id) => keep.get(id) || keep.set(id, element("div")).get(id) : prop === "querySelectorAll" ? () => [] : anything()), set: () => true });
  const ctx = {
    console: { log() {}, warn() {}, error() {}, info() {}, debug() {} }, document: doc, navigator: anything(), location: { hash: "", host: "localhost", protocol: "https:", pathname: "/chat", search: "", reload() {} },
    localStorage: storage(), sessionStorage: storage(), indexedDB: anything(), fetch: () => Promise.reject(new Error("no network in tests")),
    setTimeout: () => 0, clearTimeout() {}, setInterval: () => 0, clearInterval() {}, WebSocket: Object.assign(function () { return anything(); }, { OPEN: 1 }),
    addEventListener() {}, removeEventListener() {}, matchMedia: () => anything(), requestAnimationFrame: () => 0, innerWidth: 1280, innerHeight: 800,
    crypto: globalThis.crypto, TextEncoder, TextDecoder, URL, URLSearchParams, btoa, atob, Notification: anything(), Audio: function () { return anything(); },
  };
  ctx.window = ctx.self = ctx;
  vm.createContext(ctx);
  const run = (rel) => vm.runInContext(read(rel), ctx, { filename: rel });
  for (const rel of ["shared/i18n-en.js", "shared/i18n.js", "shared/safe-markup.js", "shared/events.js", "shared/roles.js", "chat/view/timestampPill.js", "chat/view/messageRow.js", "shared/chat-access.js", "shared/chat-commands.js",
    "shared/message-links.js", "shared/names.js", "shared/key-store.js", ...MEMBER_SCRIPTS, "chat/app.js", "chat/chat-my-name.js", "chat/chat-messages.js", "chat/chat-dms.js"]) run(rel);
  for (const name of ["hosIcon", "roleBadge", "updateStats", "isMobile"]) if (typeof ctx[name] !== "function") ctx[name] = () => "";
  ctx.wirePillPopup = ctx.wireMessageMenu = ctx.openPillPopup = () => {};
  ctx.appendMessage = (el) => drawn.push(el.innerHTML);
  vm.runInContext("(me) => { myKey = me; myName = 'Me_1'; activeChannel = 'global'; ws = { readyState: 1, send() {} }; }", ctx)("a1".repeat(32));
  return { drawn, fn: (name) => vm.runInContext(name, ctx) };
}
const ANN = "b2".repeat(32), BEN = "c3".repeat(32);

test("3. in the chat a name has its person's colour, by their key", () => {
  const c = chat(), add = (name, key, words, reply) => c.fn("addChatMessage")(name, words, 1e12 + c.drawn.length, key, true, true, reply || null, null, false, null);
  const color = (html, cls) => (new RegExp(`<span class="${cls}[^"]*"[^>]*style="([^"]*)"`).exec(html) || [])[1] || "";
  add("Ann", ANN, "I am Ann");
  add("Robin the new", ANN, "so I took another name");
  add("Ann", BEN, "no, I am", { from: ANN, from_name: "Robin the new", content: "I am Ann", timestamp: 1e12 });
  add("Weather", "bot_weather", "rain");
  const [ann, renamed, other, bot] = c.drawn, own = (key) => "color:" + P.ink(P.hueOfKey(key));
  assert.notEqual(own(ANN), own(BEN));
  assert.ok(color(ann, "author").includes(own(ANN)), "Ann's colour: " + color(ann, "author"));
  assert.ok(color(renamed, "author").includes(own(ANN)), "kept under another name");
  assert.ok(color(other, "author").includes(own(BEN)), "the same name, somebody else");
  assert.ok(color(other, "reply-indicator-author").includes(own(ANN)), "and somebody quoted has theirs");
  assert.ok(!/color:/.test(color(bot, "author")), "a bot is no one person");
  assert.ok(new RegExp(`class="identicon"[^>]*${P.style(P.hueOfKey(ANN), "picture").trim().replace(/[()*]/g, "\\$&")}`).test(ann), "the picture stands on the same colour");
  // Two people of one other server: its key is the same on both.
  for (const name of ["Ann", "Ben"]) c.fn("drawFederatedLine")({ server_id: "9f9f", server_name: "Far away", from_name: name, content: "hello", timestamp: 2e12, channel: "global" }, true);
  const [there, two] = c.drawn.slice(-2);
  assert.ok(color(there, "author").includes(P.ink(P.hueOf("fed:9f9f:Ann (Far away)"))), "by the name on it: " + color(there, "author"));
  assert.notEqual(color(there, "author"), color(two, "author"));
  assert.deepEqual([P.hueOfKey(""), P.hueOfKey("bot_x"), P.hueOfKey("__system__"), P.hueOfKey("fed:9f9f")], [null, null, null, null]);
});

test("4. every page that draws names loads the colours after what they are worked out from", () => {
  for (const [page, needs] of [["chat/index.html", ["blake3.js", "add-link.js", "theme-values.js"]], ["chat/read.html", ["theme-values.js"]], ["pages/theme.html", ["theme-values.js"]]]) {
    const html = read(page), at = (name) => html.search(new RegExp(`<script[^>]*src="/shared/${name.replace(".", "\\.")}`)), own = at("person-color.js");
    assert.ok(own > 0, page + " loads it");
    for (const name of needs) assert.ok(at(name) > 0 && at(name) < own, `${page}: ${name} first`);
  }
});

test("5. the sent mark is green, as what went well is", () => {
  const rule = /\.message > \.sent-mark \{([^}]*)\}/.exec(read("chat/messages.css"));
  assert.match(rule[1], /color: var\(--success\)/);
});

test("6. the room that is open is read in every ready-made theme", () => {
  const css = read("chat/sidebar.css"), row = ".sidebar-unified-left #tab-servers .channel-item.active {";
  const wash = /calc\(r \/ (\d+) \+ (\d+)\)/.exec(css.slice(css.indexOf("\n" + row)));
  const laid = new RegExp("\n" + (':root[data-theme="light"] ' + row).replace(/[.[\]{]/g, "\\$&") + " background: color-mix\\(in srgb, var\\(--accent\\) (\\d+)%, var\\(--server-row-bg\\)\\)").exec(css);
  assert.ok(wash, "the dark page's row");
  for (const theme of themes) {
    const look = lookOf(theme), accent = rgb(look.accent), rest = rgb(look.server_row_bg);
    const open = isLight(theme) && laid ? accent.map((a, k) => (a * laid[1] + rest[k] * (100 - laid[1])) / 100) : accent.map((a) => a / wash[1] + +wash[2]);
    const seen = H.contrast(rgb(look.text_primary), open);
    assert.ok(seen >= 4.5, `${theme.id}: the open room is ${seen.toFixed(2)} to 1`);
    assert.ok(open.reduce((sum, v, k) => sum + Math.abs(v - rest[k]), 0) >= 30, theme.id + ": and told from the others");
  }
});
