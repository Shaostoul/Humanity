// The links in a chat message on the website (2026-12-22, GitHub #94), run under Node:
//
//   node --test scripts/tests/message-links-web.test.js      (in `just rig-tests`)
//
// The server's bot writes a release post with a named link, `[Release notes](<address>)`. The chat
// drew it as typed, and the address in it kept the `>)`, so it opened a page that is not there.
//
// What it proves:
//  1. The chat (web/chat/app.js formatBody over web/shared/message-links.js) draws every message of
//     the shared fixture (scripts/tests/fixtures/message-links-v1.json) with the words and the links
//     the desktop app gives (src/gui/widgets/msg_links.rs reads the same file).
//  2. A poster below verified gets no link, only words with the whole address.
//  3. The bot's post as it is sent: its bold and its one link, and a named picture is a link.
//  4. The visitor's read view shows a named link's address beside its words; both pages load the
//     rules before the script that uses them.
//  5. A stranger's named link is held with the rest (web/shared/warnings.js), its site still shown.
//  6. The room left behind leaves nothing in a private view (GitHub #93): the scratch pad, a direct
//     message, a group and an organisation's chat show no line about who can read a channel and no
//     pins of it, a group's links are links whoever wrote them, and the server's channel list,
//     sent again on a reconnect, leaves an open private view's header and box as they are.
//
// Seen red: each test names what it said.

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const H = require("./files-web-harness.js");
const ROOT = H.ROOT;
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, "web");
const FX = JSON.parse(fs.readFileSync(path.join(ROOT, "scripts", "tests", "fixtures", "message-links-v1.json"), "utf8"));
const L = require(path.join(WEB, "shared", "message-links.js"));
const W = require(path.join(WEB, "shared", "warnings.js"));
const { MEMBER_SCRIPTS } = require("./members-web.js");
const VIC = "vic"; // verified: their links show
const ANN = "ann"; // below verified: their links stay plain words

function anything() {
  return new Proxy(function () {}, {
    get: (t, p) => (p === Symbol.toPrimitive ? () => "" : p === Symbol.iterator ? function* () {} : p === "length" ? 0 : p === "then" ? undefined : anything()),
    set: () => true, apply: () => anything(), construct: () => anything(),
  });
}

/** The chat page's scripts over a stand-in page whose one real element is the line above the box. */
function loadChat() {
  const doc = H.fakeDocument();
  const audience = doc.createElement("div");
  const pins = doc.createElement("section");
  pins.classList = { toggle() {} }; // the stand-in's elements have none
  const real = { "chat-audience": audience, "room-pinned": pins };
  const document = new Proxy({}, {
    get: (_t, p) => (p === "createElement" ? (tag) => doc.createElement(tag) : p === "createTextNode" ? (s) => doc.createTextNode(s)
      : p === "getElementById" ? (id) => real[id] || anything() : anything()),
  });
  const ctx = {
    console: { log() {}, warn() {}, error() {}, info() {}, debug() {} },
    document, navigator: anything(), localStorage: anything(), sessionStorage: anything(), Notification: anything(),
    location: { hash: "", host: "u.example", origin: "https://u.example", protocol: "https:", pathname: "/chat", search: "", reload() {} },
    fetch: () => Promise.reject(new Error("no network in tests")),
    setTimeout: () => 0, clearTimeout() {}, setInterval: () => 0, clearInterval() {}, requestAnimationFrame: () => 0,
    WebSocket: Object.assign(function () { return anything(); }, { OPEN: 1, CONNECTING: 0, CLOSED: 3 }),
    addEventListener() {}, removeEventListener() {}, matchMedia: () => anything(),
    crypto: globalThis.crypto, TextEncoder, TextDecoder, URLSearchParams, URL, CustomEvent: function () {},
  };
  ctx.window = ctx;
  ctx.self = ctx;
  vm.createContext(ctx);
  for (const rel of ["shared/i18n-en.js", "shared/i18n.js", "shared/safe-markup.js", "shared/events.js", "shared/chat-access.js",
    "shared/message-links.js", "chat/pinned-text.js", "shared/names.js", "shared/chat-commands.js", "shared/key-store.js", ...MEMBER_SCRIPTS, "shared/keys-once.js", "chat/app.js", "chat/chat-my-name.js", "chat/chat-messages.js"]) {
    vm.runInContext(fs.readFileSync(path.join(WEB, rel), "utf8"), ctx, { filename: rel });
  }
  ctx.hosIcon = () => "";
  ctx.renderDmList = () => {}; // chat-dms.js's, which this test does not load
  // app.js escapes through an element's innerHTML; the stand-in elements refuse it, so a plain escaper stands in.
  ctx.esc = (s) => String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/'/g, "&#39;").replace(/"/g, "&quot;");
  const set = (js) => vm.runInContext(js, ctx);
  set("myKey = 'me'; activeDmPartner = null; activeChannel = 'global'; peerData = { ann: { role: '' }, vic: { role: 'verified' }, me: { role: '' } };");
  set("channelList = [{ id: 'global', name: 'global', read_level: 'anyone', post_level: 'members', pinned_text: 'Be kind.' }];");
  return { ctx, set, audience, pins, body: (text, from) => vm.runInContext("formatBody", ctx)(text, from) };
}

const unesc = (s) => s.replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&quot;/g, '"').replace(/&#39;/g, "'").replace(/&amp;/g, "&");
const wordsOf = (html) => unesc(html.replace(/<[^>]*>/g, ""));
const linksOf = (html) => [...html.matchAll(/<a href="([^"]*)"[^>]*>([^<]*)<\/a>/g)].map((m) => [unesc(m[2]), unesc(m[1])]);

test("1. every message of the shared fixture is drawn with the words and links the desktop app gives", () => {
  const chat = loadChat();
  for (const c of [...FX.cases, ...FX.code]) {
    const html = chat.body(c.text, VIC);
    assert.deepStrictEqual(linksOf(html), c.links, c.why + ": its links, in " + html);
    assert.strictEqual(wordsOf(html), c.shown, c.why + ": its words");
    assert.ok(!html.includes("\x00"), c.why + ": nothing set aside is left behind");
  }
  assert.ok(FX.cases.length > 15, "the fixture is read");
});

test("2. a poster below verified has words and whole addresses, and nothing to click", () => {
  const chat = loadChat();
  for (const c of FX.cases) {
    const html = chat.body(c.text, ANN);
    const plain = c.plain === undefined ? c.text : c.plain;
    assert.ok(!html.includes("<a "), c.why + ": no link: " + html);
    assert.strictEqual(wordsOf(html), plain, c.why + ": its plain words in the chat");
    assert.strictEqual(L.plainWords(c.text), plain, c.why + ": and in the read view");
  }
  assert.strictEqual(L.plainWords(FX.code[0].text), FX.code[0].plain, "a code span stays as typed");
});

test("3. the bot's release post as it is sent, a named picture, a link in bold", () => {
  const chat = loadChat();
  const post = "\u{1F680} **v0.1595.0**: Rooms hold their air \u00b7 [Release notes](<https://github.com/Shaostoul/Humanity/releases/tag/v0.1595.0>)";
  const html = chat.body(post, "bot_deploy");
  assert.strictEqual(wordsOf(html), "\u{1F680} v0.1595.0: Rooms hold their air \u00b7 Release notes (github.com)");
  assert.deepStrictEqual(linksOf(html), [["Release notes", "https://github.com/Shaostoul/Humanity/releases/tag/v0.1595.0"]]);
  assert.ok(html.includes("<strong>v0.1595.0</strong>"));
  assert.ok(html.includes('<span class="link-site">(github.com)</span>'), "its site beside it, muted (messages.css)");
  assert.ok(html.includes('target="_blank" rel="noopener"'), "it opens a tab of its own, which cannot reach this one");
  const bold = chat.body("**https://a.example/x**", VIC);
  assert.deepStrictEqual(linksOf(bold), [["https://a.example/x", "https://a.example/x"]], "bold round an address is not the address's: " + bold);
  assert.ok(bold.startsWith("<strong>") && bold.endsWith("</strong>"), bold);
  assert.deepStrictEqual(linksOf(chat.body("[my picture](https://a.example/a.png)", VIC)), [["my picture", "https://a.example/a.png"]], "a named picture is a link");
  assert.ok(chat.body("https://a.example/a.png", VIC).includes('data-img-url="https://a.example/a.png"'), "a picture's own address is still a picture");
  assert.deepStrictEqual(linksOf(chat.body("https://www.webpages.example/x", VIC)), [["https://www.webpages.example/x", "https://www.webpages.example/x"]], "a site named like a picture kind is a link");
  assert.ok(linksOf(chat.body("[<img src=x onerror=alert(1)>](https://a.example/?q=\"><b>)", VIC)).every((l) => !/onerror/.test(l[1])) && !chat.body("[<img src=x onerror=alert(1)>](https://a.example/1)", VIC).includes("<img"), "words are escaped");
});

// Seen red 2026-12-22 with the preview cut from the quote's markup: `the quote's bold` ran on past it.
test("3b. a long quote's short preview is its words, never half a tag", () => {
  const chat = loadChat();
  const html = chat.body("> **" + "a long quote ".repeat(12) + "** end\nafter", VIC);
  const preview = /<span class="quote-preview">([\s\S]*?)<span class="quote-expand">/.exec(html)[1];
  assert.ok(!preview.includes("<"), "the quote's bold stays out of its preview: " + preview);
  assert.ok(preview.startsWith("a long quote ") && preview.endsWith("\u2026"), preview);
  assert.strictEqual((html.match(/<strong>/g) || []).length, (html.match(/<\/strong>/g) || []).length, "every bold that opens closes");
  const mention = chat.body("> " + "word ".repeat(9) + "@SomebodyWithAName " + "word ".repeat(30), VIC);
  assert.ok(/<span class="quote-preview">[^<]*@SomebodyWithAName[^<]*<span class="quote-expand">/.test(mention), mention);
});

test("4. the visitor's read view, and the order the pages load the rules in", () => {
  const read = fs.readFileSync(path.join(WEB, "chat", "read.js"), "utf8");
  assert.ok(read.includes("fillWords(words, HosMessageLinks.plainWords(msg.content))"), "plain words, as text (a file of this server by its name: chat-read-files-web.test.js)");
  assert.strictEqual(L.plainWords(undefined), "", "a post with no words");
  for (const [page, user] of [["index.html", "/chat/app.js"], ["read.html", "/chat/read.js"]]) {
    const html = fs.readFileSync(path.join(WEB, "chat", page), "utf8");
    const at = html.indexOf('src="/shared/message-links.js');
    assert.ok(at > 0 && at < html.indexOf('src="' + user), page + " loads the rules before " + user);
  }
});

test("5. a stranger's named link is held, with its site to read", () => {
  const chat = loadChat();
  chat.set("activeDmPartner = 'stranger'");
  const held = W.holdLinksHtml(chat.body("[your bank](https://other.example/login)", "stranger"));
  assert.ok(!/<a[^>]*\shref=/.test(held) && held.includes('data-held-href="https://other.example/login"'), held);
  assert.strictEqual(wordsOf(held), "your bank (other.example)");
});

// Seen red 2026-12-22 with app.js and chat-messages.js as they were: "the scratch pad: no line about
// who can read" (the line of #global stayed), and in a group "ann's link is a link"; with the
// channel list drawing whatever is open, "a direct message: its header and box stay"; 2026-12-24 with
// the text pinned at the room's top left standing, "the scratch pad: and nothing pinned at its top".
test("6. a private view shows nothing of the room left behind", async () => {
  const chat = loadChat();
  const redrawn = [];
  const list = { type: "channel_list", channels: [{ id: "global", name: "global", read_level: "anyone", post_level: "members" }] };
  const inRoom = () => { chat.set("activeDmPartner = null; window.activeP2pGroup = null; window.activeOrgChat = null; activeChannel = 'global'; updateInputForChannel(); renderPinnedText()"); assert.strictEqual(chat.audience.hidden, false, "#global says who can read it"); assert.ok(!chat.pins.hidden && chat.pins.textContent.includes("Be kind."), "and has its text pinned at its top"); };
  const views = {
    "the scratch pad": "switchChannel('__scratch__')",
    "a direct message": "activeDmPartner = 'ann'; leaveRoomForPrivateView()",
    "a group": "window.activeP2pGroup = { id: 'g' }; leaveRoomForPrivateView()",
    "an organisation's chat": "window.activeOrgChat = { id: 'o' }; leaveRoomForPrivateView()",
  };
  for (const [name, open] of Object.entries(views)) {
    inRoom();
    chat.set(open);
    assert.strictEqual(chat.audience.hidden, true, name + ": no line about who can read");
    assert.strictEqual(chat.audience.textContent, "", name + ": and no words left in it");
    assert.ok(chat.pins.hidden && chat.pins.textContent === "", name + ": and nothing pinned at its top");
    assert.strictEqual(linksOf(chat.body("https://a.example/x", ANN)).length, 1, name + ": ann's link is a link");
  }
  inRoom();
  Object.assign(chat.ctx, { updateChannelHeader: () => redrawn.push("header"), updateInputForChannel: () => redrawn.push("box") });
  await chat.ctx.handleMessage(list);
  assert.deepStrictEqual(redrawn, ["header", "box"], "in #global the list draws the room's header and box");
  chat.set("activeDmPartner = 'ann'");
  await chat.ctx.handleMessage(list);
  assert.strictEqual(redrawn.length, 2, "a direct message: its header and box stay");
  // Each of them calls it once its view is the one open.
  for (const [file, opened] of [["chat-dms.js", "activeDmPartner = partnerKey;"], ["chat-groups-p2p.js", "window.activeP2pGroup = { id: groupId"], ["chat-orgs.js", "window.activeOrgChat = { id: orgId"]]) {
    const js = fs.readFileSync(path.join(WEB, "chat", file), "utf8");
    const at = js.indexOf(opened);
    assert.ok(at > 0 && js.indexOf("leaveRoomForPrivateView()", at) > at, file + " takes the room's parts away after its view opens");
  }
});

// The @names in a line (2026-12-22, docs/design/names.md, /shared/names.js mentions): somebody here,
// in any alphabet and any capitals, a bot's space written as a dash; nobody else, and nothing inside
// an address. Seen red on the picture's address, which the highlight's markup broke in two.
test("7. an @name lights up when somebody here goes by it, and never inside an address", () => {
  const chat = loadChat();
  chat.set("myName = 'Ada'; peerData = { me: { display_name: 'Ada' }, a: { display_name: '小明' }, b: { display_name: 'Deploy Bot' }, vic: { display_name: 'Vic', role: 'verified' } };");
  const lit = (text) => [...chat.body(text, VIC).matchAll(/<span class="([^"]*)" data-mention="([^"]*)">@([^<]*)<\/span>/g)].map((m) => (m[1].includes("mention-me") ? "me:" : "") + m[2]);
  assert.deepStrictEqual(lit("@ADA, @小明你好 and @deploy-bot; not @nobody, @Adam or ada@vic"), ["me:ADA", "小明", "deploy-bot"]);
  assert.strictEqual(wordsOf(chat.body("Hi @小明, <b>", VIC)), "Hi @小明, <b>");
  const html = chat.body("https://pics.example/@vic/__a__.png", VIC);
  assert.ok(html.includes('data-img-url="https://pics.example/@vic/__a__.png"'), html);
  chat.set("peerData = {};");
  assert.deepStrictEqual(lit("@anybody here"), ["anybody"], "before the list of people has come");
});
