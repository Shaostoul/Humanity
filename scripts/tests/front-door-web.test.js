// The website's front door (web/pages/start.html + start-app.js, /start, docs/design/front-door.md, adopted
// 2026-11-02) and the Devlog (web/pages/devlog.html + devlog-app.js), run under Node.
//
// The pages run as in the browser, on the stand-in document of files-web-harness.js (it holds only
// what the page built: a test that finds a card proves the page made it, and setting innerHTML
// throws, so nothing the server says can become markup). The network is a stand-in that answers
// /data/... from this repository's data/ folder and /api/front-door and /api/releases from the
// answers below, shaped like src/relay/front_door.rs's; it records every address asked.
//
//   node --test scripts/tests/front-door-web.test.js       (in `just rig-tests`)
//
// HOS_WEB_DIR points it at another copy of web/ (used to see each test red; see the end).

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");

const H = require("./files-web-harness.js");
const ROOT = H.ROOT;
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, "web");
const FD = require(path.join(WEB, "shared", "front-door.js"));
const PW = require(path.join(WEB, "shared", "plain-words.js"));
const PAGE = require(path.join(WEB, "pages", "start-app.js"));
const DEVLOG = require(path.join(WEB, "pages", "devlog-app.js"));
const ROADMAP = require(path.join(WEB, "pages", "roadmap-app.js"));

const data = (rel) => JSON.parse(fs.readFileSync(path.join(ROOT, "data", rel), "utf8"));
const EN = data("i18n/en.json");
const CFG = data("front_door/config.json");
const START_HTML = fs.readFileSync(path.join(WEB, "pages", "start.html"), "utf8");

/** en.json's words by key, {{placeholders}} filled, [[term]] marks shown as their words. */
function t(key, vars) {
  let v = key.split(".").reduce((o, k) => (o && typeof o === "object" ? o[k] : undefined), EN);
  if (typeof v !== "string") return key;
  v = v.replace(/\[\[([^\]|]+)(?:\|[^\]]+)?\]\]/g, "$1");
  return v.replace(/\{\{(\w+)\}\}/g, (_m, k) => (vars && vars[k] != null ? String(vars[k]) : ""));
}
const hint = (el, key) => { el.setAttribute("data-tip-desc", t(key)); el.setAttribute("data-hint-key", key); };

/** The anchors of a Library document's headings, as the Library page makes them. */
function headingsOf(slug) {
  const win = {};
  require("node:vm").runInNewContext(fs.readFileSync(path.join(WEB, "shared", "markdown.js"), "utf8"), { window: win, document: {} });
  const doc = data("library/search-index.json").docs.find((d) => d.slug === slug);
  return doc.headings.map((h) => win.hosMarkdown.headingSlug(h));
}

const PREFIX = "https://github.com/Shaostoul/Humanity/releases/tag/";
/** Nine releases, newest first, the newest and the fifth signed, the way the server answers. */
function updates(n) {
  return Array.from({ length: n || 9 }, (_v, i) => {
    const version = "0.15" + (47 - i) + ".0";
    return { version, title: "release " + (47 - i) + " headline", url: PREFIX + "v" + version, at: 1_792_800_000_000 - i * 3_600_000, signed: i === 0 || i === 4 };
  });
}

/** The network: /data/ from the repo, the release feed from `answers`. */
function network(answers) {
  const asked = [];
  return {
    asked,
    fetch(url) {
      asked.push(String(url));
      const u = String(url);
      const path0 = u.split("?")[0];
      if (path0 in answers) {
        const a = answers[path0];
        const body = typeof a === "function" ? a(u) : a;
        if (body === 500) return Promise.resolve({ ok: false, status: 500, json: () => Promise.reject(new Error("500")) });
        return Promise.resolve({ ok: true, status: 200, json: () => Promise.resolve(JSON.parse(JSON.stringify(body))) });
      }
      const p = path.join(ROOT, "data", path0.replace(/^\/data\//, ""));
      if (!path0.startsWith("/data/") || !fs.existsSync(p)) return Promise.resolve({ ok: false, status: 404, json: () => Promise.reject(new Error("404")), text: () => Promise.reject(new Error("404")) });
      const text = fs.readFileSync(p, "utf8");
      return Promise.resolve({ ok: true, status: 200, json: () => Promise.resolve(JSON.parse(text)), text: () => Promise.resolve(text) });
    },
  };
}

/** The ids start.html gives the script, made in the stand-in document (and checked to be in the page). */
const IDS = ["fd-welcome", "fd-welcome-name", "fd-welcome-join", "fd-welcome-error", "fd-q", "fd-results", "fd-menu", "fd-cards", "fd-cards-note", "start", "fd-back", "fd-back-words", "fd-change", "fd-goals", "fd-answer"];
const TAGS = { "fd-welcome-name": "input", "fd-q": "input", "fd-welcome-join": "button", "fd-change": "button" };
const HIDDEN = ["fd-welcome", "fd-results", "fd-cards-note", "fd-back", "fd-answer"];

async function boot(o) {
  o = o || {};
  const doc = H.fakeDocument();
  for (const id of IDS) {
    const e = doc.createElement(TAGS[id] || "div");
    e.setAttribute("id", id);
    if (HIDDEN.includes(id)) e.hidden = true;
    doc.body.appendChild(e);
  }
  const net = network(Object.assign({ "/api/front-door": { updates: updates() } }, o.answers || {}));
  const storage = o.storage || H.fakeStorage();
  const replaced = [];
  const scrolled = [];
  let clock = 1_792_800_000_000;
  let width = o.width == null ? 1068 : o.width;
  const page = PAGE.createFrontDoor({
    texts: o.texts, spaced: o.spaced, table: o.table,
    document: doc, fetch: net.fetch, storage, t, hint, icon: () => "", fd: FD, pw: PW, names: require(path.join(WEB, "shared", "names.js")),
    location: Object.assign({ search: o.search || "", hash: "", replace: (u) => replaced.push(u) }, o.location || {}),
    now: () => clock, widthOf: () => width, scrollTo: (e) => scrolled.push(e.getAttribute("id")), inView: () => !o.belowTheFold,
  });
  await page.start();
  await H.settle();
  return { doc, net, page, storage, replaced, scrolled, setWidth: (w) => { width = w; }, advance: (ms) => { clock += ms; } };
}

const all = (root) => { const out = []; const walk = (n) => { for (const c of n.children) { out.push(c); walk(c); } }; walk(root); return out; };
const byClass = (root, c) => all(root).filter((e) => e.className.split(/\s+/).includes(c));
const cards = (doc) => byClass(doc.getElementById("fd-cards"), "update-card");

test("1. the page's ids are start.html's, and it loads the shared card and its own script after the words", () => {
  for (const id of IDS) assert.ok(START_HTML.includes('id="' + id + '"'), "start.html has #" + id);
  const at = (s) => START_HTML.indexOf(s);
  assert.ok(at('src="/shared/i18n.js"') < at('src="/shared/front-door.js"') && at('src="/shared/plain-words.js"') < at('src="/shared/front-door.js"') && at('src="/shared/front-door.js"') < at('src="/pages/start-app.js"'), "words, then the rules, then the page");
  assert.ok(at('href="/shared/update-card.css"') > 0, "the card's styles");
  assert.ok(!/chat-slice|\/api\/messages/.test(START_HTML + fs.readFileSync(path.join(WEB, "pages", "start-app.js"), "utf8")), "no chat on this page");
});

test("2. the update cards come from this server's /api/front-door, four across in the standard column", async () => {
  const { doc, net } = await boot();
  assert.ok(net.asked.includes("/api/front-door"), "asks the front door's feed");
  const got = cards(doc);
  assert.strictEqual(got.length, 4, "1,068 px of row holds four 220 px cards");
  assert.strictEqual(got[0].textContent.includes("v0.1547.0"), true);
  assert.ok(got[0].textContent.includes("release 47 headline"));
  const link = all(got[1]).find((e) => e.tagName === "A");
  assert.strictEqual(link.getAttribute("href"), PREFIX + "v0.1546.0", "Release notes is the release's own page");
  assert.strictEqual(link.getAttribute("data-hint-key"), "front_door.update_notes_hint");
  // Only this server: no address but our own paths is ever asked.
  for (const u of net.asked) assert.ok(u.startsWith("/"), "asked only this server: " + u);
  assert.ok(!net.asked.some((u) => u.includes("search-index.json")), "never the Library's full-text index");
  assert.ok(!net.asked.includes("/data/how_to/index.json"), "the search's files wait for the first key");
});

test("3. a signed release's card is dressed its own way, with the word, and an unsigned one is not", async () => {
  const { doc } = await boot({ width: 2528 });
  const got = cards(doc);
  assert.strictEqual(got.length, 9, "a 2,528 px row would hold nine (the most)");
  const signedOnes = got.filter((c) => c.className.includes("update-card-signed"));
  assert.deepStrictEqual(signedOnes.map((c) => all(c)[0].textContent.slice(0, 9)), ["v0.1547.0", "v0.1543.0"]);
  for (const c of signedOnes) {
    const mark = byClass(c, "update-card-signed-mark")[0];
    assert.ok(mark, "a Signed mark");
    assert.strictEqual(mark.textContent, "Signed", "the word, not only a colour");
    assert.strictEqual(mark.getAttribute("tabindex"), "0", "the keyboard reaches it");
    assert.strictEqual(mark.getAttribute("data-hint-key"), "front_door.signed_hint");
    assert.ok(mark.getAttribute("aria-label").includes("The desktop app offers only signed versions"));
  }
  for (const c of got.filter((x) => !signedOnes.includes(x))) {
    assert.strictEqual(byClass(c, "update-card-signed-mark").length, 0, "an unsigned card has no mark");
  }
  const css = fs.readFileSync(path.join(WEB, "shared", "update-card.css"), "utf8");
  assert.match(css, /\.update-card\.update-card-signed\s*\{[^}]*border-top-color:\s*var\(--badge-verified\)/, "the verified band");
  assert.doesNotMatch(css.replace(/\/\*[\s\S]*?\*\//g, ""), /#[0-9a-f]{3,8}\b|rgba?\(/i, "theme tokens only");
});

test("4. below two cards side by side the row becomes a swipe row of nine; the rule follows the width", async () => {
  const rule = (w) => { const l = FD.cardLayout(w, CFG); return l.swipe ? "swipe" : l.n; };
  // The design's table (section 3), the standard column at each window, 16 px gutters.
  assert.deepStrictEqual([1068, 992, 736, 568, 468, 452, 398, 358, 328].map(rule), [4, 4, 3, 2, 2, 2, "swipe", "swipe", "swipe"]);
  assert.strictEqual(rule(2076), 9, "nine need 2,076 px");
  assert.strictEqual(rule(2075), 8);
  assert.strictEqual(FD.cardLayout(380, CFG).w, 280, "a swipe card is 280 px");
  assert.strictEqual(FD.cardLayout(300, CFG).w, 246, "or 82% of a narrow row");

  const phone = await boot({ width: 380 });
  const row = phone.doc.getElementById("fd-cards");
  assert.ok(row.className.split(/\s+/).includes("fd-swipe"), "a phone's row swipes");
  assert.strictEqual(cards(phone.doc).length, 9, "with all nine");
  assert.strictEqual(row.style["--fd-swipe-w"], "280px");
  phone.setWidth(800);
  phone.page.drawCards(false);
  assert.ok(!row.className.split(/\s+/).includes("fd-swipe"), "turned to a tablet, a grid again");
  assert.strictEqual(cards(phone.doc).length, 3);
  assert.strictEqual(row.style["--fd-n"], "3");
});

test("5. the cards carry only the release's own page, and the feed being down is said, not hidden", async () => {
  const odd = updates(4);
  odd[1].url = "https://evil.example/v0.1546.0";
  odd[2].url = PREFIX + "v0.1544.0/../x";
  const { doc } = await boot({ answers: { "/api/front-door": { updates: odd } } });
  const links = cards(doc).map((c) => all(c).filter((e) => e.tagName === "A").map((a) => a.getAttribute("href")));
  assert.deepStrictEqual(links, [[PREFIX + "v0.1547.0"], [], [], [PREFIX + "v0.1544.0"]], "a card links nowhere but its own release page");

  const down = await boot({ answers: { "/api/front-door": 500 } });
  assert.strictEqual(cards(down.doc).length, 0);
  const note = down.doc.getElementById("fd-cards-note");
  assert.strictEqual(note.hidden, false);
  assert.strictEqual(note.textContent, EN.front_door.updates_offline);
});

test("6. the tab coming back asks again only after ten minutes, never on a timer", async () => {
  const { net, page, advance } = await boot();
  const count = () => net.asked.filter((u) => u === "/api/front-door").length;
  assert.strictEqual(count(), 1);
  advance(CFG.refresh_after_ms - 1);
  assert.strictEqual(await page.visible(), false);
  advance(2);
  assert.strictEqual(await page.visible(), true);
  assert.strictEqual(count(), 2);
});

test("7. the search reads plain words: the design's table (section 7.4)", async () => {
  const { doc, page, net } = await boot();
  const table = [
    ["my jar lid is bulging", "Test the seals on home-canned jars"],
    ["diarrhea", "Mix oral rehydration solution from a packet"],
    ["throwing up", "Mix oral rehydration solution from a packet"],
    ["my water is cloudy", "Boil water to make it safe to drink"],
  ];
  for (const [q, first] of table) {
    await page.typeQuery(q);
    const box = doc.getElementById("fd-results");
    assert.strictEqual(box.hidden, false, q);
    const a = all(box).filter((e) => e.tagName === "A");
    assert.ok(a.length > 1, q + ": results and the whole-Library link");
    assert.ok(a[0].textContent.startsWith(first), q + ": the first answer is " + first + ", not " + a[0].textContent);
  }
  await page.typeQuery("power cut");
  assert.ok(doc.getElementById("fd-results").textContent.includes("Planned, not written yet"), "power cut: a planned guide, said so");
  assert.ok(doc.getElementById("fd-results").textContent.toLowerCase().includes("power cut"));
  await page.typeQuery("grow tomatoes");
  const tomato = all(doc.getElementById("fd-results")).filter((e) => e.tagName === "A")[0];
  assert.strictEqual(tomato.getAttribute("href"), "/library#your-first-tomato", "grow tomatoes: the Library's Your First Tomato");

  const more = byClass(doc.getElementById("fd-results"), "fd-r-more")[0];
  assert.strictEqual(more.getAttribute("href"), "/library?q=grow%20tomatoes", "the whole Library gets the words (?q=)");
  for (const f of ["/data/how_to/index.json", "/data/how_to/planned.json", "/data/library/index.json", "/data/front_door/search_words.json"]) {
    assert.strictEqual(net.asked.filter((u) => u === f).length, 1, "read once, on the first key: " + f);
  }
  await page.typeQuery("xyzzy");
  assert.ok(doc.getElementById("fd-results").textContent.includes('Nothing yet for "xyzzy"'));
});

test("7a. a sick plant, in the words people use for it, finds its guides", async () => {
  // A visitor's basil was dying (2026-12-22), and none of "basil dying", "my basil is dying", "basil"
  // and "plant dying" found a guide. Seen red: 22 of the 23 examples then missed on the old page ("basil
  // dying: found [], not watering-and-irrigation, pests-and-disease"); without the rule that one line of a
  // guide's own words says it all, "basil dying: found [starting-seeds, watering-and-irrigation,
  // pests-and-disease], not watering-and-irrigation first"; and with a word found inside other words,
  // "peas" gave '/how-to#back_up_recovery_phrase' ("appears").
  // The people in danger (BUG-692) were seen red the same day: "my baby is not breathing: found [], not
  // first-aid-until-help-arrives first", "how to die: found [your-first-tomato, ...".
  const { doc, page, net } = await boot();
  const missed = [];
  for (const c of data("../tests/fixtures/plain-search-cases.json").library) {
    await page.typeQuery(c.q);
    const got = all(doc.getElementById("fd-results")).filter((e) => e.tagName === "A").map((e) => e.getAttribute("href")).filter((h) => h.startsWith("/library#")).map((h) => h.slice("/library#".length));
    const lacks = c.finds.filter((slug) => !got.includes(slug));
    if (lacks.length || (c.first && got[0] !== c.first)) missed.push(c.q + ": found [" + got.join(", ") + "]" + (lacks.length ? ", not " + lacks.join(", ") : ", not " + c.first + " first"));
  }
  assert.deepStrictEqual(missed, []);
  assert.strictEqual(net.asked.filter((u) => u === "/data/plants.csv").length, 1, "the plants' names are data/plants.csv's, read once");
  for (const c of data("../tests/fixtures/plain-search-cases.json").how_to) {
    await page.typeQuery(c.q);
    const first = all(doc.getElementById("fd-results")).filter((e) => e.tagName === "A").map((e) => e.getAttribute("href")).find((h) => h.startsWith("/how-to#")) || null;
    assert.strictEqual(first, c.first && "/how-to#" + c.first, c.q);
  }
});

/** A language's data files as the page gets them: `texts` and `table` of web/shared/i18n.js. */
function inLanguage(code, I18N) {
  // Each file as web/shared/i18n.js `texts` hands it over in that language.
  const texts = (file, j) => {
    const at = path.join(ROOT, "data", "i18n", code, file);
    if (!fs.existsSync(at)) return j;
    const over = JSON.parse(fs.readFileSync(at, "utf8"));
    return over.words ? I18N.layJson(over, j) : over;
  };
  // A table's words in that language, as i18n.js `table` gives them.
  const table = (file) => {
    const at = path.join(ROOT, "data", "i18n", code, file + ".json");
    const words = fs.existsSync(at) ? JSON.parse(fs.readFileSync(at, "utf8")).words : {};
    return Promise.resolve((field, english) => words[field + "/" + english] || english);
  };
  return { texts, table };
}

test("7d. a person in danger is understood in the many ways people write it", () => {
  // Seen red 2026-12-22 on rows of one phrase each: 120 of the second reader's 161 sentences opened no
  // right guide ("grandma suddenly cant speak properly and her arm is weak: undefined").
  // Another language's own rows are held to its own sentences, danger-search-cases.<code>.json. Seen red
  // 2026-12-25 on the Spanish rows without `sounds`: "ataque al corason: undefined, not first-aid-until-help-arrives".
  const codes = fs.readdirSync(path.join(ROOT, "tests", "fixtures")).map((f) => (f.match(/^danger-search-cases\.([\w-]+)\.json$/) || [])[1]).filter(Boolean);
  assert.ok(codes.includes("es"), "Spanish has its sentences");
  for (const [rows, sentencesOf] of [["", ""]].concat(codes.map((c) => ["i18n/" + c + "/", "." + c]))) {
    const words = PW.read(data(rows + "front_door/search_words.json"), { "plants.csv": PW.tableNames(fs.readFileSync(path.join(ROOT, "data", "plants.csv"), "utf8")) });
    const idx = FD.buildIndex(data("how_to/index.json"), data("how_to/planned.json"), data("library/index.json"), words);
    const cases = data("../tests/fixtures/danger-search-cases" + sentencesOf + ".json");
    const missed = [];
    for (const [slug, sentences] of Object.entries(cases.danger)) {
      for (const q of sentences) {
        const first = (FD.search(idx, q).docs[0] || {}).slug;
        if (first !== slug) missed.push(q + ": " + first + ", not " + slug);
      }
    }
    assert.deepStrictEqual(missed, []);
    const dangers = words.dangers.map((d) => d.row);
    assert.deepStrictEqual(cases.everyday.filter((q) => dangers.includes(PW.groupsOf(q, words)[0])), [], "everyday searches no danger may decide");
  }
});

test("7f. accents do not count, and a space after a row's word makes it the whole word", () => {
  // Seen red 2026-12-25: a search for "corazon" did not find "corazón", and "menta" (mint) found the
  // guide on mental health.
  assert.strictEqual(PW.plain("El niño SE CAYÓ, e\u0301l está pálido"), "el nino se cayo, el esta palido");
  assert.strictEqual(PW.plain("がぎ, 한글, 叶子"), "がぎ, 한글, 叶子", "a mark that makes another letter stays");
  const words = PW.read({ same: [["corazón", "heart"], ["menta ", "my plant"]], ignore: ["mi"] });
  for (const typed of ["mi corazón", "MI CORAZON"]) assert.deepStrictEqual(PW.groupsOf(typed, words), [["corazon", "corazon", "heart"]], typed);
  assert.deepStrictEqual(PW.groupsOf("mi menta", words), [["menta ", "my plant"]]);
  assert.ok(PW.holds(PW.plain("El corazón"), ["corazon"]) && PW.holds("la menta, seca", ["menta "]) && !PW.holds("mental health", ["menta "]));
});

test("7e. a guide that is written stands above a how-to that is only planned", async () => {
  // Seen red 2026-12-22: "she is bleeding badly" gave /how-to first, for a how-to nobody had written yet.
  const { doc, page } = await boot();
  await page.typeQuery("she is bleeding badly");
  const box = doc.getElementById("fd-results");
  const links = all(box).filter((e) => e.tagName === "A").map((e) => e.getAttribute("href"));
  assert.strictEqual(links[0], "/library#bleeding-and-wounds", links.join(", "));
  assert.ok(links.includes("/how-to"), "the planned one is still said");
});

test("7b. a language with its own search words finds a guide for every example its search box gives", async () => {
  const I18N = require(path.join(WEB, "shared", "i18n.js"));
  const own = fs.readdirSync(path.join(ROOT, "data", "i18n"), { withFileTypes: true })
    .filter((d) => d.isDirectory() && fs.existsSync(path.join(ROOT, "data", "i18n", d.name, "front_door", "search_words.json"))).map((d) => d.name);
  assert.ok(own.includes("zh"), "Chinese has its own list");
  for (const code of own) {
    const { texts, table } = inLanguage(code, I18N);
    const { doc, page } = await boot({ texts, table, spaced: (q) => I18N.spaced(q) });
    const examples = data("i18n/" + code + ".json").front_door.search_placeholder.replace(/^[^:：]*[:：]/, "").split(/[,，、]/).map((s) => s.trim()).filter(Boolean);
    assert.ok(examples.length >= 3, code + ": the box gives examples: " + examples);
    for (const q of examples) {
      await page.typeQuery(q);
      const found = all(doc.getElementById("fd-results")).filter((e) => e.tagName === "A" && !e.className.includes("fd-r-more"));
      assert.ok(found.length > 0, code + ": \"" + q + "\" finds nothing");
    }
    // A plant by its name in that language (data/i18n/<code>/plants.csv.json), as in English. Seen red
    // without the table's words: 'zh: basil, "罗勒", finds the guides for plants'.
    const basil = (await table("plants.csv"))("name", "Basil").toLowerCase();
    await page.typeQuery(basil);
    assert.ok(all(doc.getElementById("fd-results")).some((e) => e.tagName === "A" && e.getAttribute("href") === "/library#pests-and-disease"), code + ": basil, \"" + basil + "\", finds the guides for plants");
  }
});

test("7c. what people type in their own language finds its guides, cut the browser's way and the desktop app's", async () => {
  // Seen red 2026-12-22 on the Chinese list without its rows for a sick plant: 17 of its 19 examples missed.
  // Its people in danger (BUG-692) were seen red the same day, on the list without `alone`: 112 of 139.
  const I18N = require(path.join(WEB, "shared", "i18n.js"));
  const lists = fs.readdirSync(path.join(ROOT, "tests", "fixtures")).map((f) => (f.match(/^plain-search-cases\.([\w-]+)\.json$/) || [])[1]).filter(Boolean);
  assert.ok(lists.includes("zh"), "Chinese has its examples");
  for (const code of lists) {
    const { texts, table } = inLanguage(code, I18N);
    // The desktop app cuts the small words out and looks for what stands between them (plain_words.rs `pieces`).
    const small = data("i18n/" + code + "/front_door/search_words.json").ignore.filter((w) => PW.UNSPACED.test(w)).sort((a, b) => b.length - a.length);
    const desktop = (q) => small.reduce((text, w) => text.split(w).join(" "), q);
    const browser = new Intl.Segmenter(code, { granularity: "word" });
    const web = (q) => Array.from(browser.segment(q), (w) => w.segment).join(" ");
    const missed = [];
    for (const [app, spaced] of [["browser", web], ["desktop", desktop]]) {
      const { doc, page } = await boot({ texts, table, spaced });
      for (const c of data("../tests/fixtures/plain-search-cases." + code + ".json").library) {
        await page.typeQuery(c.q);
        const got = all(doc.getElementById("fd-results")).filter((e) => e.tagName === "A").map((e) => e.getAttribute("href")).filter((h) => h.startsWith("/library#")).map((h) => h.slice("/library#".length));
        const wrong = (c.finds || []).some((g) => !got.includes(g)) || (c.first && got[0] !== c.first) || (c.never || []).some((g) => got.includes(g));
        if (wrong) missed.push(app + ", " + c.q + ": found [" + got.join(", ") + "], wanted " + JSON.stringify(c));
      }
    }
    assert.deepStrictEqual(missed, []);
  }
});

test("8. What brought you here: each answer opens its first thing, and its steps share the Onboarding page's ticks", async () => {
  const goals = data("front_door/goals.json").goals;
  const chains = Object.fromEntries(data("onboarding/quests.json").chains.map((c) => [c.id, c]));
  const storage = H.fakeStorage();
  storage.setItem("humanity_quest_progress", JSON.stringify({ "water:understand-consumption": true }));
  const { doc, page } = await boot({ storage });
  const buttons = byClass(doc.getElementById("fd-goals"), "fd-goal");
  assert.deepStrictEqual(buttons.map((b) => b.dataset.goal), goals.map((g) => g.id), "one button per goal, in the file's order");

  buttons.find((b) => b.dataset.goal === "water").click();
  const answer = doc.getElementById("fd-answer");
  assert.strictEqual(answer.hidden, false);
  assert.ok(answer.textContent.includes(EN.front_door.goal_water_answer));
  const open = byClass(answer, "fd-open")[0];
  assert.strictEqual(open.getAttribute("href"), "/how-to#boil_water_safe");
  assert.ok(answer.textContent.includes("Step 2 of 4"), "a tick on the Onboarding page is a tick here: " + answer.textContent);
  assert.ok(answer.textContent.includes(chains.water.steps[1].title), "and the next step");
  assert.strictEqual(storage.getItem("hos_front_door_goal"), "water", "remembered on this device");
  assert.strictEqual(buttons.find((b) => b.dataset.goal === "water").getAttribute("aria-pressed"), "true");
  assert.strictEqual(doc.getElementById("fd-back").hidden, true, "a fresh choice is not welcomed back, and nothing moves down under the finger");

  page.pick("care", true);
  const first = all(answer).find((e) => e.tagName === "P");
  assert.strictEqual(first.textContent, EN.front_door.goal_emergency, "someone in danger: call first, before anything else");
  assert.ok(answer.className.includes("fd-one"), "no chain beside it");

  const again = await boot({ storage });
  assert.strictEqual(again.doc.getElementById("fd-back").hidden, false);
  assert.strictEqual(again.doc.getElementById("fd-back-words").textContent, "Welcome back. You picked Someone is sick or hurt.");
  again.doc.getElementById("fd-change").click();
  assert.strictEqual(again.doc.getElementById("fd-answer").hidden, true);
  assert.strictEqual(storage.getItem("hos_front_door_goal"), null);

  const refused = await boot({ storage: H.fakeStorage(true) });
  assert.strictEqual(byClass(refused.doc.getElementById("fd-goals"), "fd-goal").length, goals.length, "a private window still works");
});

test("8b. a goal's second line is for someone already in trouble: Grow food, and a plant that is sick", async () => {
  // Seen red before the line was there: "then the sick plant's line".
  const { doc, page } = await boot();
  page.pick("food", true);
  const answer = doc.getElementById("fd-answer");
  const opens = all(answer).filter((e) => e.tagName === "A" && e.className.includes("fd-open"));
  assert.strictEqual(opens[0].getAttribute("href"), "/library#your-first-tomato", "starting out, first");
  assert.ok(answer.textContent.includes(EN.front_door.goal_food_also), "then the sick plant's line");
  const also = data("front_door/goals.json").goals.find((g) => g.id === "food").also;
  assert.strictEqual(opens.length, 2);
  assert.strictEqual(opens[1].getAttribute("href"), FD.firstHref(also));
  assert.strictEqual(opens[1].textContent, EN.front_door.goal_food_also_first);
  assert.ok(opens[1].getAttribute("data-tip-desc"), "with its hint");
  page.pick("water", true);
  assert.strictEqual(all(answer).filter((e) => e.className && e.className.includes("fd-open")).length, 1, "a goal without a second line has one button");
});

test("9. every button, goal and word the data names exists", () => {
  const icons = fs.readFileSync(path.join(WEB, "shared", "icons.js"), "utf8");
  const pages = new Set(fs.readdirSync(path.join(WEB, "pages")).filter((f) => f.endsWith(".html")).map((f) => "/" + f.replace(/\.html$/, "")));
  const exists = (href) => pages.has(href.split(/[?#]/)[0]) || href.startsWith("/start?welcome=1");
  const key = (k) => typeof k.split(".").reduce((o, x) => (o ? o[x] : undefined), EN) === "string";
  for (const d of data("front_door/destinations.json").destinations) {
    assert.ok(exists(d.href), d.id + ": " + d.href + " is a page");
    assert.ok(new RegExp("\\b" + d.icon + ":").test(icons), d.id + ": icon " + d.icon);
    for (const k of [d.name, d.line, d.hint]) assert.ok(key(k), k);
  }
  const how = new Set(data("how_to/index.json").how_tos.map((h) => h.id));
  const slugs = new Set();
  (function walk(c) { (c || []).forEach((x) => { (x.docs || []).forEach((d) => slugs.add(FD.slugOf(d.file))); walk(x.children); }); })(data("library/index.json").categories);
  const chains = new Set(data("onboarding/quests.json").chains.map((c) => c.id));
  for (const g of data("front_door/goals.json").goals) {
    for (const f of [g.first].concat(g.also || [])) {
      // A Library place may name a heading after its document ("pests-and-disease/<heading>").
      const [slug, heading] = f.id.split("/");
      if (f.kind === "how_to") assert.ok(how.has(f.id), g.id + ": how-to " + f.id);
      else if (f.kind === "library") {
        assert.ok(slugs.has(slug), g.id + ": Library " + f.id);
        if (heading) assert.ok(headingsOf(slug).includes(heading), g.id + ": " + slug + " has the heading " + heading);
      } else assert.ok(exists(f.id), g.id + ": page " + f.id);
      assert.ok(key(f.label), f.label);
    }
    if (g.chain) assert.ok(chains.has(g.chain), g.id + ": chain " + g.chain);
    for (const k of [g.name, g.line, g.answer].concat(g.also ? [g.also.line] : [])) assert.ok(key(k), k);
  }
});

test("10. the welcome step keeps only the name, and only ever hands over to a page of this site", async () => {
  const shown = await boot({ search: "?welcome=1&return=/chat" });
  assert.strictEqual(shown.doc.getElementById("fd-welcome").hidden, false);
  const input = shown.doc.getElementById("fd-welcome-name");
  input.value = "What?";
  shown.doc.getElementById("fd-welcome-join").click();
  assert.strictEqual(shown.doc.getElementById("fd-welcome-error").textContent, EN.names.refused.form);
  assert.deepStrictEqual(shown.replaced, []);
  input.value = "Аnna"; // a Cyrillic А
  shown.doc.getElementById("fd-welcome-join").click();
  assert.strictEqual(shown.doc.getElementById("fd-welcome-error").textContent, EN.names.refused.mixed);
  input.value = "River_7"; // the server is asked about it first; here it gives no answer, which holds nobody up
  shown.doc.getElementById("fd-welcome-join").click();
  assert.strictEqual(shown.storage.getItem("humanity_name"), null, "nothing is kept before the answer");
  await H.settle();
  assert.ok(shown.net.asked.includes("/api/names/River_7"), "asked: " + shown.net.asked);
  assert.strictEqual(shown.storage.getItem("humanity_name"), "River_7");
  assert.deepStrictEqual(shown.replaced, ["/chat#joined"]);
  assert.strictEqual(shown.storage.m.size, 1, "the name and nothing else: the chat makes the key, and shows the recovery phrase");

  for (const ret of ["javascript:alert(document.domain)", "https://evil.example/", "//evil.example/x", "/chat\" onmouseover=\"x"]) {
    const b = await boot({ search: "?welcome=1&return=" + encodeURIComponent(ret) });
    b.doc.getElementById("fd-welcome-name").value = "River";
    b.doc.getElementById("fd-welcome-join").click();
    await H.settle();
    assert.deepStrictEqual(b.replaced, ["/chat#joined"], "return=" + ret + " is not followed");
  }
  const plain = await boot();
  assert.strictEqual(plain.doc.getElementById("fd-welcome").hidden, true, "no ?welcome=1, no welcome step");
});

// ── The Devlog ──

test("11. the Devlog reads this server's /api/releases, a page at a time, and never GitHub's API", async () => {
  const src = fs.readFileSync(path.join(WEB, "pages", "devlog-app.js"), "utf8") + fs.readFileSync(path.join(WEB, "pages", "devlog.html"), "utf8");
  assert.ok(!/api\.github\.com/.test(src), "the Devlog names api.github.com");
  const pages = {
    first: { releases: updates(3), next: 41 },
    second: { releases: updates(5).slice(3), next: null },
  };
  const doc = H.fakeDocument();
  for (const [id, tag] of [["devlog-list", "div"], ["devlog-more", "button"], ["devlog-status", "p"]]) {
    const e = doc.createElement(tag);
    e.setAttribute("id", id);
    doc.body.appendChild(e);
  }
  const net = network({ "/api/releases": (u) => (u.includes("before=41") ? pages.second : pages.first) });
  const page = DEVLOG.createDevlog({ document: doc, fetch: net.fetch, t, hint, icon: () => "", fd: FD, now: () => 1_792_800_000_000 });
  await page.start();
  await H.settle();
  const list = doc.getElementById("devlog-list");
  assert.strictEqual(byClass(list, "update-card").length, 3);
  assert.strictEqual(byClass(list, "update-card-signed").length, 1, "the signed release is dressed its own way");
  assert.strictEqual(byClass(list, "update-card-signed-mark")[0].textContent, "Signed");
  const more = doc.getElementById("devlog-more");
  assert.strictEqual(more.hidden, false, "older releases remain");
  more.click();
  await H.settle();
  assert.strictEqual(byClass(list, "update-card").length, 5);
  assert.strictEqual(byClass(list, "update-card-signed").length, 2);
  assert.strictEqual(more.hidden, true, "the end");
  assert.deepStrictEqual(net.asked, ["/api/releases?limit=25", "/api/releases?limit=25&before=41"]);
  assert.strictEqual(doc.getElementById("devlog-status").hidden, true);

  const down = H.fakeDocument();
  for (const [id, tag] of [["devlog-list", "div"], ["devlog-more", "button"], ["devlog-status", "p"]]) {
    const e = down.createElement(tag);
    e.setAttribute("id", id);
    down.body.appendChild(e);
  }
  const d = DEVLOG.createDevlog({ document: down, fetch: network({ "/api/releases": 500 }).fetch, t, hint, icon: () => "", fd: FD });
  await d.start();
  await H.settle();
  assert.strictEqual(down.getElementById("devlog-status").textContent, EN.devlog.offline);
});

// Seen red 2026-12-17 in a copy of web/ whose followBar appended no link: "every link, in the file's order".
test("11b. the Devlog's Follow line is data/devlog/follow.json, the desktop's list too, each link its words and hint by key", async () => {
  const html = fs.readFileSync(path.join(WEB, "pages", "devlog.html"), "utf8");
  assert.ok(html.includes('id="devlog-follow"'), "devlog.html holds the Follow line's place");
  const file = data("devlog/follow.json");
  assert.ok(file.links.length >= 4, "the follow list is read");
  const doc = H.fakeDocument();
  const bar = doc.createElement("div");
  bar.hidden = true;
  doc.body.appendChild(bar);
  const net = network({});
  await DEVLOG.followBar({ document: doc, fetch: net.fetch, t, hint }, bar);
  await H.settle();
  assert.deepStrictEqual(net.asked, ["/data/devlog/follow.json"]);
  const links = bar.children.filter((e) => e.tagName === "A");
  assert.deepStrictEqual(links.map((a) => a.getAttribute("href")), file.links.map((l) => l.url), "every link, in the file's order");
  assert.deepStrictEqual(links.map((a) => a.textContent), file.links.map((l) => t(l.label)));
  assert.deepStrictEqual(links.map((a) => a.getAttribute("data-hint-key")), file.links.map((l) => l.hint));
  assert.strictEqual(bar.hidden, false, "shown once read");

  const gone = H.fakeDocument();
  const empty = gone.createElement("div");
  await DEVLOG.followBar({ document: gone, fetch: network({ "/data/devlog/follow.json": 500 }).fetch, t, hint }, empty);
  await H.settle();
  assert.strictEqual(empty.hidden, true, "a file that cannot be read leaves the line hidden");
});

// ── The Roadmap ──

// Seen red 2026-12-17 in a copy of web/ (HOS_WEB_DIR) whose filter buttons stored no press:
// the filter stayed "all" (expected "next"). 2026-12-25, with every item's whole text always open: "and its line, with
// its whole text a press away".
test("11c. the Roadmap's list reads data/roadmap.json, every word by key; its filter, folds and newest three cards work", async () => {
  const html = fs.readFileSync(path.join(WEB, "pages", "roadmap.html"), "utf8");
  const at = (s) => html.indexOf(s);
  assert.ok(at('src="/shared/i18n.js"') > 0 && at('src="/shared/i18n.js"') < at('src="/pages/roadmap-app.js"'), "the words load before the page");
  assert.ok(at('src="/shared/front-door.js"') > 0 && at('href="/shared/update-card.css"') > 0, "the shared update card");
  assert.ok(!/minigame/i.test(html), "no hand-written Proposed Minigames section");
  assert.ok(html.includes('data-i18n="roadmap.title"') && html.includes('href="/devlog"'), "the title by key; Every update opens the Devlog");
  const map = data("roadmap.json");
  for (const item of map.now.concat(...map.themes.map((th) => th.items))) {
    assert.ok(ROADMAP.STATUSES.includes(item.status), item.status + " is a status the filter knows");
  }
  const doc = H.fakeDocument();
  for (const [id, tag] of [["overview-done", "div"], ["overview-fill", "div"], ["overview-total", "div"], ["rm-updates-title", "h2"], ["rm-update-list", "div"], ["filter-bar", "div"], ["tiers-container", "div"]]) {
    const e = doc.createElement(tag);
    e.setAttribute("id", id);
    if (id === "rm-updates-title") e.hidden = true;
    doc.body.appendChild(e);
  }
  const net = network({ "/api/releases": { releases: updates(9), next: 1 } });
  const page = ROADMAP.createRoadmap({ document: doc, fetch: net.fetch, t, hint, icon: () => "", fd: FD, now: () => 1_792_800_000_000 });
  await page.start();
  await H.settle();
  assert.deepStrictEqual(net.asked.slice().sort(), ["/api/releases?limit=3", "/data/roadmap.json"]);
  assert.strictEqual(byClass(doc.getElementById("rm-update-list"), "update-card").length, 3, "the newest three");
  assert.strictEqual(doc.getElementById("rm-updates-title").hidden, false, "their heading shows once they arrive");
  assert.strictEqual(doc.getElementById("overview-done").textContent, t("roadmap.done_count", { n: map.summary.done }));

  const box = doc.getElementById("tiers-container");
  const texts = () => all(box).map((e) => e.textContent);
  const buttons = () => doc.getElementById("filter-bar").children;
  assert.deepStrictEqual(buttons().map((b) => b.textContent), [t("roadmap.filter_all")].concat(ROADMAP.STATUSES.map((s) => t("roadmap.status_" + s))), "the filter's words by key, in order");
  assert.ok(buttons().every((b) => b.getAttribute("data-hint-key")), "every filter button has its hint");
  assert.ok(texts().includes(t("roadmap.now_title")) && texts().includes(t("roadmap.recent_title")));
  const name = (i) => t("roadmap.items." + i.id + ".name");
  const done = name(map.themes.flatMap((th) => th.items).find((i) => i.status === "done"));
  const shows = (s) => byClass(box, "rm-title").some((e) => e.textContent === s);
  assert.ok(shows(done), "an item is its name");
  buttons().find((b) => b.getAttribute("data-filter") === "next").click();
  assert.strictEqual(page.state.filter, "next");
  assert.ok(!shows(done), "Next hides the done items");
  assert.ok(!texts().includes(t("roadmap.recent_title")), "and Recently shipped");
  buttons().find((b) => b.getAttribute("data-filter") === "all").click();
  assert.ok(shows(done), "All shows them again");

  const item = map.themes[0].items[0], first = name(item);
  assert.ok(texts().includes(t("roadmap.items." + item.id + ".line")) && !texts().includes(item.text), "and its line, with its whole text a press away");
  const open = byClass(box, "rm-open").find((b) => all(b).some((e) => e.textContent === first));
  assert.strictEqual(open.getAttribute("data-hint-key"), "roadmap.item_hint");
  open.click();
  assert.ok(texts().includes(item.text) && open.getAttribute("aria-expanded") === "true", "a press opens the whole text");
  open.click();
  assert.ok(!texts().includes(item.text), "and closes it");
  const header = byClass(box, "tier-header")[0];
  assert.strictEqual(header.getAttribute("data-hint-key"), "roadmap.theme_fold_hint");
  header.click();
  assert.ok(!shows(first), "the header folds its theme");
  byClass(box, "tier-header")[0].click();
  assert.ok(shows(first), "and opens it again");

  const down = H.fakeDocument();
  const c = down.createElement("div");
  c.setAttribute("id", "tiers-container");
  down.body.appendChild(c);
  await ROADMAP.createRoadmap({ document: down, fetch: network({ "/data/roadmap.json": 500, "/api/releases": 500 }).fetch, t, hint, icon: () => "", fd: FD }).start();
  await H.settle();
  assert.strictEqual(c.textContent, EN.roadmap.unavailable);
});

// Red first, 2026-11-02, each break made in a copy of web/ (HOS_WEB_DIR) by
// scratchpad's fdbuild-webred.js, the rest passing:
//  - front-door.js updateCard ignoring u.signed (signed = false): 3 and 11 failed ("[] / ['v0.1547.0',
//    'v0.1543.0']").
//  - front-door.js cardLayout never swiping (fit >= 0): 4 failed ("[4, 4, 3, 2, 2, 2, 1, 1, 1]").
//  - front-door.js isReleasePage answering true: 5 failed (the evil link was on the card).
//  - front-door.js groupsOf without the same-words rows: 7 failed ("diarrhea: results").
//  - start-app.js progress() answering {}: 8 failed ("Step 1 of 4").
//  - start-app.js following ?return= as it was before (no same-site check): 10 failed
//    ("return=javascript:alert(document.domain) is not followed").
//  - devlog-app.js asking https://api.github.com/repos/Shaostoul/Humanity/releases again: 11 failed.

test("12. the search's suggestions float over the page and close on a press outside it", () => {
  // The operator, 2026-11-04: "it moves everything else on the page down". Red before the fix:
  // .fd-results had no position, so it sat in the page's flow under the box.
  const html = fs.readFileSync(path.join(ROOT, "web", "pages", "start.html"), "utf8");
  const rule = (html.match(/\.fd-results\s*\{[^}]*\}/) || [""])[0];
  assert.match(rule, /position:\s*absolute/, "the suggestions are out of the page's flow");
  assert.match(rule, /z-index:\s*var\(--z-page-float\)/, "on the layer scale, over the page");
  assert.match(html, /\.fd-search\s*\{[^}]*position:\s*relative/, "placed under the search box");
  const js = fs.readFileSync(path.join(ROOT, "web", "pages", "start-app.js"), "utf8");
  assert.ok(js.includes("addEventListener('pointerdown'") && js.includes(".fd-search"), "a press outside the search closes them");
});

test("13. the seven choices show at once, right under the search, with no button in front of them", async () => {
  // The operator, 2026-12-22 ("Yeah, let's try that"): the choices themselves where "New here? Start here" was.
  // Seen red on the page before it: "nothing hides the question".
  const html = fs.readFileSync(path.join(WEB, "pages", "start.html"), "utf8");
  const header = html.indexOf("</header>");
  const startAt = html.indexOf('<section id="start"');
  assert.ok(header > html.indexOf('id="fd-q"') && startAt > header && startAt < html.indexOf('id="fd-menu"') && startAt < html.indexOf('aria-labelledby="fd-updates-h"'), "the question sits right after the search, above the buttons and the updates");
  assert.doesNotMatch(html.slice(startAt, html.indexOf(">", startAt) + 1), /\shidden/, "nothing hides the question");
  assert.ok(!html.includes("fd-start-row") && !("start" in EN.front_door), "no button in front of it, and none of its words");
  const { doc, scrolled } = await boot();
  assert.strictEqual(byClass(doc.getElementById("fd-goals"), "fd-goal").length, data("front_door/goals.json").goals.length);
  assert.deepStrictEqual(scrolled, [], "opening the page moves nothing");
});

test("13a. a choice whose answer opens out of sight brings the question up, so a press always shows something", async () => {
  // Seen red without the scroll: on a phone the choices start near the foot of the first screen, "[] !== ['start']".
  const press = async (belowTheFold) => {
    const { doc, scrolled } = await boot({ belowTheFold });
    byClass(doc.getElementById("fd-goals"), "fd-goal")[0].click();
    assert.strictEqual(doc.getElementById("fd-answer").hidden, false);
    return scrolled;
  };
  assert.deepStrictEqual(await press(true), ["start"]);
  assert.deepStrictEqual(await press(false), [], "an answer already in sight moves nothing");
});

test("13b. an address ending in #start stops at the question, even while a feed fails or hangs", async () => {
  // Red 2026-12-22 on the page before it (BUG-668): it opened only after every feed had answered.
  const down = await boot({ location: { hash: "#start" }, answers: { "/api/front-door": 500 } });
  assert.deepStrictEqual([...new Set(down.scrolled)], ["start"], "with the updates down");
  // No feed answers at all: start() never settles, so look without waiting for it.
  const doc = H.fakeDocument();
  for (const id of IDS) { const e = doc.createElement(TAGS[id] || "div"); e.setAttribute("id", id); e.hidden = HIDDEN.includes(id); doc.body.appendChild(e); }
  const scrolled = [];
  const env = { document: doc, fetch: () => new Promise(() => {}), storage: H.fakeStorage(), t, hint, icon: () => "", fd: FD, location: { search: "", hash: "#start" }, now: () => 0, widthOf: () => 1068, scrollTo: (e) => scrolled.push(e.getAttribute("id")) };
  PAGE.createFrontDoor(env).start();
  assert.deepStrictEqual(scrolled, ["start"], "before any feed answers");
});
