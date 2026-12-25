// Who runs this server, on the website's privacy page and rules page (2026-11-30). The relay half
// is src/relay/server_operator.rs (GET /api/server-operator) and src/relay/storage/server_operator.rs;
// the desktop app's twin is src/gui/pages/server_settings/operator.rs.
//
// Run: node --test scripts/tests/server-operator-web.test.js   (in `just rig-tests`)
// HOS_WEB_DIR points it at another copy of web/ (how each test was seen red).
//
// What it proves, with the real /shared/server-operator.js run in node:vm over a stand-in document
// and fetch, in the real data/i18n/en.json words:
//  1. A server whose owner said nothing shows "This server's operator has not said who they are
//     yet." at the top of the privacy page, never a blank, and still the notice in this server's own
//     numbers; the rules page says the same where legal notices go.
//  2. A filled server shows the owner's words as text (never markup), the regulators by name with a
//     link to each one's https:// home page, its numbers, its notes (the Philippine ones for the
//     National Privacy Commission), and the rules page names who receives legal notices.
//  3. A server that does not answer, or is older than the route, says so in words.
//  4. The notice's items are the desktop app's, in the same order (operator.rs `ITEMS`).
//  5. The privacy page has the section's place and loads the script after the words; the rules page
//     has rule 8 (the RA 11930 terms line), the legal-notices place and the script.
//
// Red first, 2026-11-30, each against a copy of web/ under HOS_WEB_DIR with one thing broken:
//  1: whoNode without its not_said line: "the unfilled privacy page says so".
//  2: field() writing the value with innerHTML: "the page set innerHTML" (the stand-in throws).
//  3: load() without its 404 branch: "an older server says so" (it said no_answer).
//  4: ITEMS with "how" before "why": "the same items as the desktop app, in its order".
//  5: rules.html without rule 8: "the rules page carries the RA 11930 terms line".

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const H = require("./files-web-harness.js");
const { ROOT, WEB, fakeDocument, everyElement, settle } = H;

const read = (rel) => fs.readFileSync(path.join(WEB, rel), "utf8");
const EN = JSON.parse(fs.readFileSync(path.join(ROOT, "data", "i18n", "en.json"), "utf8"));
/** English for `key`, its glossary marks taken out and its {{vars}} filled, as i18n.t does. */
function en(key, vars) {
  let s = key.split(".").reduce((o, k) => (o ? o[k] : undefined), EN);
  assert.strictEqual(typeof s, "string", "en.json has " + key);
  s = s.replace(/\[\[([^\]|]+)(\|[^\]]+)?\]\]/g, "$1");
  return s.replace(/\{\{(\w+)\}\}/g, (_, n) => (vars && n in vars ? String(vars[n]) : "{{" + n + "}}"));
}

const KEEPS = { private_message_days: 30, room_message_minutes: 0, erased_account_days: 30, report_days_after_decision: 90 };
const NPC = { id: "ph-npc", country: "Philippines", name: "National Privacy Commission", web: "https://privacy.gov.ph", notes: ["server_operator.note_ph_sim", "server_operator.note_ph_logs"] };
const EMPTY = { operator: { responsible: "", contact: "", country: "", regulators: [], updated: "" }, regulators: [], keeps: KEEPS };
const FILLED = {
  operator: { responsible: "Barangay <b>Tech</b> Volunteers", contact: "privacy@example.org", country: "Philippines", regulators: ["ph-npc"], updated: "2026-11-30" },
  regulators: [NPC],
  keeps: Object.assign({}, KEEPS, { private_message_days: 14, room_message_minutes: 30 }),
};

/** Run the script on a page holding `ids`, the route answering `answer` (a status and a body). */
async function page(ids, answer) {
  const doc = fakeDocument();
  for (const id of ids) {
    const box = doc.createElement(id === "server-operator" ? "section" : "p");
    box.id = id;
    doc.body.appendChild(box);
  }
  const calls = [];
  const ctx = {
    console: { log() {}, info() {}, warn() {}, error() {} },
    document: doc,
    fetch: async (url) => {
      calls.push(String(url));
      if (String(url) !== "/api/server-operator") throw new Error("no such route in this test: " + url);
      if (answer === "down") throw new Error("connection refused");
      return { ok: answer.status >= 200 && answer.status < 300, status: answer.status, json: async () => JSON.parse(JSON.stringify(answer.body)) };
    },
    setTimeout: () => 0,
    clearTimeout: () => {},
  };
  ctx.window = ctx;
  vm.createContext(ctx);
  for (const rel of ["shared/i18n-en.js", "shared/i18n.js", "shared/keep-time.js", "shared/server-operator.js"]) vm.runInContext(read(rel), ctx, { filename: rel });
  await settle();
  return { doc, calls, ctx, text: (id) => doc.getElementById(id).textContent };
}

// 1. Seen red with whoNode's not_said line taken out: "the unfilled privacy page says so".
test("a server whose owner said nothing says so in words, and still says what it keeps", async () => {
  const p = await page(["server-operator", "server-operator-notices"], { status: 200, body: EMPTY });
  assert.deepStrictEqual(p.calls, ["/api/server-operator"], "one question, to this server");
  const words = p.text("server-operator");
  assert.ok(words.includes(en("server_operator.not_said")), "the unfilled privacy page says so");
  assert.ok(words.includes(en("server_operator.long_private", { days: 30 })), "this server's mailbox days");
  assert.ok(words.includes(en("server_operator.long_rooms_kept")), "rooms kept until deleted");
  assert.ok(words.includes(en("server_operator.rights_no_contact")), "with no address, where to ask instead");
  assert.ok(words.includes(en("server_operator.complain_none")), "with no regulator, the authority where you live");
  assert.ok(words.includes(en("server_operator.item_court")), "what a court order can and cannot reach");
  assert.ok(!words.includes(en("server_operator.note_ph_logs")), "no Philippine note without the Philippine regulator");
  assert.strictEqual(p.text("server-operator-notices"), en("server_operator.not_said"), "the rules page says the same");
});

// 2. Seen red with field() writing its value through innerHTML: "the page set innerHTML".
test("a filled server shows what its owner said, as text, with its regulators and notes", async () => {
  const p = await page(["server-operator", "server-operator-notices"], { status: 200, body: FILLED });
  const words = p.text("server-operator");
  assert.ok(!words.includes(en("server_operator.not_said")), "a filled server does not say it is unfilled");
  assert.ok(words.includes("Barangay <b>Tech</b> Volunteers"), "the owner's words, as text");
  assert.ok(words.includes(en("server_operator.updated_line", { date: "2026-11-30" })), "the day it was said");
  assert.ok(words.includes(en("server_operator.long_private", { days: 14 })), "this server's own number");
  assert.ok(words.includes(en("server_operator.long_rooms_for", { time: "30 minutes" })), "and its rooms' time, in words");
  assert.ok(words.includes(en("server_operator.rights_contact", { contact: "privacy@example.org" })), "where to write");
  assert.ok(words.includes(en("server_operator.note_ph_sim")) && words.includes(en("server_operator.note_ph_logs")), "the Philippine notes, the unsettled six-month question among them");
  const links = everyElement(p.doc).filter((e) => e.tagName === "A");
  const reg = links.filter((a) => a.href === "https://privacy.gov.ph");
  assert.ok(reg.length >= 1, "the regulator links to its own home page");
  assert.strictEqual(reg[0].textContent, en("server_operator.regulator_line", { name: NPC.name, country: NPC.country }));
  assert.ok(reg.every((a) => a.rel === "noopener" && a.getAttribute("data-tip-desc")), "opened safely, with its hint");
  assert.ok(links.some((a) => a.href === "mailto:privacy@example.org" && a.getAttribute("data-tip-desc")), "an email address is a mail link with its hint");
  assert.strictEqual(p.text("server-operator-notices"), en("server_operator.notices_to", { responsible: FILLED.operator.responsible, contact: "privacy@example.org" }), "the rules page names who receives notices");

  // A regulator web address that is not https:// is never a link.
  const odd = JSON.parse(JSON.stringify(FILLED));
  odd.regulators[0].web = "javascript:alert(1)";
  const q = await page(["server-operator"], { status: 200, body: odd });
  assert.ok(!everyElement(q.doc).some((e) => e.tagName === "A" && String(e.href).startsWith("javascript:")), "no script link");
});

// 3. Seen red with load() lacking its 404 branch: "an older server says so".
test("a server that does not answer, or is older than the question, says so", async () => {
  const old = await page(["server-operator", "server-operator-notices"], { status: 404, body: {} });
  assert.ok(old.text("server-operator").includes(en("server_operator.old_server")), "an older server says so");
  assert.ok(old.text("server-operator").includes(en("server_operator.not_said")), "and that nobody has said who runs it");
  assert.strictEqual(old.text("server-operator-notices"), en("server_operator.not_said"));
  const down = await page(["server-operator"], "down");
  assert.ok(down.text("server-operator").includes(en("server_operator.no_answer")), "a server that did not answer says so");
});

// 4. Seen red with ITEMS putting "how" before "why": "the same items as the desktop app, in its order".
test("the notice's items are the desktop app's, in its order", async () => {
  const p = await page([], { status: 200, body: EMPTY });
  const web = JSON.parse(JSON.stringify(p.ctx.window.hosServerOperator.ITEMS));
  const rs = fs.readFileSync(path.join(ROOT, "src", "gui", "pages", "server_settings", "operator.rs"), "utf8");
  const block = rs.slice(rs.indexOf("pub const ITEMS"), rs.indexOf("];", rs.indexOf("pub const ITEMS")));
  const native = [...block.matchAll(/\("([\w.]+)", "([\w.]+)"\)/g)].map((m) => [m[1], m[2]]);
  assert.ok(native.length >= 5, "read the desktop app's items");
  assert.deepStrictEqual(web, native, "the same items as the desktop app, in its order");
  for (const [title, words] of web) { en(title); en(words); }
});

// 5. Seen red with rule 8 taken out of rules.html: "the rules page carries the RA 11930 terms line".
test("the privacy page and the rules page have the section's places and load the script after the words", () => {
  const privacy = read("pages/privacy.html");
  assert.ok(privacy.includes('id="server-operator"'), "the privacy page has the section's place");
  assert.ok(privacy.indexOf('id="server-operator"') < privacy.indexOf('id="privacy-text"'), "at the top, above the full page");
  const pi = (s) => privacy.indexOf(s);
  assert.ok(pi("src=\"/shared/i18n.js") > 0 && pi("src=\"/shared/i18n.js") < pi("src=\"/shared/server-operator.js"), "the privacy page loads the words first");
  const rules = read("pages/rules.html");
  const ri = (s) => rules.indexOf(s);
  assert.ok(rules.includes('data-i18n="rules.rule_csam"'), "the rules page carries the RA 11930 terms line");
  assert.ok(/streaming or live-streaming/.test(en("rules.rule_csam")), "streaming and live-streaming, as the Act says");
  assert.ok(rules.includes('id="server-operator-notices"') && rules.includes('data-i18n="rules.notices_removal"'), "where legal notices go, and the 24-hour line");
  assert.ok(ri("src=\"/shared/i18n.js") > 0 && ri("src=\"/shared/i18n.js") < ri("src=\"/shared/server-operator.js"), "the rules page loads the words first");
});
