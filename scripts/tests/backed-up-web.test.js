// "IDENTITY BACKED UP" ONLY WHEN IT IS (BUG-618, 2026-12-22).
//
// Settings turned green, and Chat stopped warning, for a password vault kept in the same browser and
// for a reminder waved away. Clearing the browser would then have lost the account for good. Now
// web/shared/key-store.js notes what outlives the browser (a backup file, the 24 words said to be
// saved) for the account it holds, and Settings, Chat, the words themselves and the tour go by it.
//
// The real scripts, with a small page around them. What each test said without its part is at it.
"use strict";

const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const path = require("path");
const vm = require("vm");

const WEB = process.env.HOS_WEB_DIR || path.join(__dirname, "..", "..", "web");
const read = (rel) => fs.readFileSync(path.join(WEB, rel), "utf8").replace(/\r\n/g, "\n");
/** The part of a script from `from` up to and with `to`. */
function part(src, from, to) {
  const a = src.indexOf(from);
  const b = src.indexOf(to, a);
  assert.ok(a >= 0 && b > a, "the script has " + from);
  return src.slice(a, b + to.length);
}
const SEED = new Uint8Array(32).map((_, i) => i + 1);

/** A page with the key store and Chat's key code, over `kept` (localStorage). */
function page(kept = new Map()) {
  const els = {};
  const heard = {};
  const element = (tag) => {
    const e = {
      tag, kids: [], on: {}, attrs: {}, style: {}, className: "", own: "",
      get textContent() { return e.own + e.kids.map((k) => k.textContent).join(" "); },
      set textContent(t) { e.own = String(t); e.kids = []; },
      setAttribute(k, v) { e.attrs[k] = v; }, append(...k) { e.kids.push(...k); }, appendChild(k) { e.kids.push(k); return k; },
      replaceChildren() { e.kids = []; }, removeChild(k) { e.kids = e.kids.filter((x) => x !== k); }, remove() {},
      addEventListener(kind, fn) { e.on[kind] = fn; }, click() { if (e.on.click) e.on.click(); },
      get firstChild() { return e.kids[0] || null; }, get childNodes() { return e.kids; }, get isConnected() { return true; },
      all() { return e.kids.flatMap((k) => [k, ...(k.all ? k.all() : [])]); },
    };
    e.ownerDocument = document;
    return e;
  };
  const document = {
    getElementById: (id) => (els[id] = els[id] || element("div")),
    createElement: element, addEventListener() {}, removeEventListener() {},
  };
  document.body = element("body");
  document.head = element("head");
  const ctx = {
    console, document, localStorage: { getItem: (k) => (kept.has(k) ? kept.get(k) : null), setItem: (k, v) => { kept.set(k, String(v)); }, removeItem: (k) => { kept.delete(k); } },
    sessionStorage: { getItem: () => null, setItem() {}, removeItem() {} },
    addEventListener: (kind, fn) => { (heard[kind] = heard[kind] || []).push(fn); }, removeEventListener() {},
    dispatchEvent: (e) => { for (const fn of heard[e.type] || []) fn(e); },
    Event: class { constructor(type) { this.type = type; } },
    setTimeout: (fn) => fn(), location: { pathname: "/x" },
    i18n: { t: (k) => k, html: (k) => k, hint() {} }, holdToConfirm: (el, o) => { el.hold = o.onConfirm; },
    Blob: class {}, URL: { createObjectURL: () => "blob:x", revokeObjectURL() {} },
    crypto: globalThis.crypto, btoa, atob, TextEncoder, TextDecoder, navigator: {},
  };
  ctx.window = ctx;
  document.defaultView = ctx;
  vm.createContext(ctx);
  for (const f of ["shared/key-store.js", "chat/crypto.js", "shared/phrase-cover.js"]) vm.runInContext(read(f), ctx, { filename: f });
  const run = (code) => vm.runInContext(code, ctx);
  run("var myIdentity = null, myName = 'ann';"); // app.js's
  return { kept, els, document, run, key: ctx.HosKey, ways: () => Array.from(ctx.HosKey.backups()) };
}

/** Settings' card: which halves of it show. */
function settingsCard(p) {
  p.run(part(read("pages/settings-app.js"), "function checkBackupStatus()", "window.addEventListener('hos-backed-up', checkBackupStatus);"));
  p.run("checkBackupStatus()");
  return () => ["backup-warning", "backup-ok", "backup-ok-file", "backup-ok-phrase"].filter((id) => p.els[id].style.display === "block");
}

/** Seen red (2026-12-22) with the vault counted again in Settings ("Settings warns"), the reminder in Chat
 *  ("and so does Chat") and with the card not told of a new backup ("the card turns green at once ..."). */
test("BUG-618: a vault in this browser, or a reminder waved away, is no backup", () => {
  const p = page(new Map([["hos_vault_v1", "{}"], ["hos_vault_seed_nudge_dismissed", "1"], ["humanity_onboarding_done", "1"]]));
  p.key.store(SEED);
  const shows = settingsCard(p);
  assert.deepStrictEqual(shows(), ["backup-warning"], "Settings warns");
  p.run("var noticed = [], addNotice = (text) => noticed.push(text);");
  p.run(part(read("chat/app.js"), "if (!sessionStorage.getItem('backup_nudge_shown')", "}, 5000);\n  }"));
  assert.deepStrictEqual(Array.from(p.run("noticed")), ["identity.backup.missing_notice"], "and so does Chat");
  // Seen by both the moment there is one.
  p.key.backedUp("file");
  assert.deepStrictEqual(shows(), ["backup-ok", "backup-ok-file"], "the card turns green at once and says which kind");
  p.key.backedUp("phrase");
  assert.deepStrictEqual(shows(), ["backup-ok", "backup-ok-file", "backup-ok-phrase"], "both kinds, each said");
  p.run("noticed.length = 0;");
  p.run(part(read("chat/app.js"), "if (!sessionStorage.getItem('backup_nudge_shown')", "}, 5000);\n  }"));
  assert.strictEqual(p.run("noticed.length"), 0, "Chat no longer warns");
});

/** Seen red (2026-12-22) with the note taken out of each download in turn (the test names it) and of the
 *  words typed in, with another account keeping the last one's note ("... not backed up by the old one's
 *  file"), with a passphrase wiping it ("a passphrase changes nothing") and with a device's code counted. */
test("each way to save the key counts, and a backup is of the account it was made of", async () => {
  for (const [name, code] of [
    ["the encrypted file", "exportEncryptedIdentityBackup('long enough')"],
    ["the plain file", "downloadIdentityBackup('ann')"],
    ["the encrypted words", "downloadEncryptedMnemonic('one two', 'long enough')"],
  ]) {
    const p = page();
    p.key.store(SEED);
    assert.deepStrictEqual(p.ways(), [], "nothing is noted before " + name);
    await p.run(code);
    assert.deepStrictEqual(p.ways(), ["file"], name);
    // The same key kept again (a passphrase set, or taken off) is still backed up.
    await p.key.protect("long enough");
    await p.key.unprotect();
    assert.deepStrictEqual(p.ways(), ["file"], "a passphrase changes nothing");
    p.key.make();
    assert.deepStrictEqual(p.ways(), [], "a new account in this browser is not backed up by the old one's file");
  }
  // Coming in with another device's code: nothing here has seen a backup.
  const linked = page();
  await linked.run("importIdentityBackup")({ name: "ann", privateKey: Buffer.from(SEED).toString("hex") });
  assert.deepStrictEqual(linked.ways(), []);
  // A file restored from is in hand; so are words typed in.
  for (const [f, from] of [["chat/chat-profile.js", "importIdentityBackup(parsed, passphrase"], ["chat/chat-ui.js", "importIdentityBackup(stagedBackup"], ["pages/settings-app.js", "importIdentityBackup(data, pass"]]) {
    assert.match(part(read(f), from, "HosKey.backedUp('file');"), /^[^\n]*\n\s*HosKey\.backedUp\('file'\);$/, f + " notes the file it restored from");
  }
  const typed = page();
  typed.run("seedFromMnemonic = async () => new Uint8Array(32).fill(3);");
  await typed.run("restoreIdentityFromMnemonic('the words')");
  assert.deepStrictEqual(typed.ways(), ["phrase"], "the words typed in");
});

/** Seen red (2026-12-22) with the button there while the words are covered ("not while they are covered"),
 *  with it asked again ("and is not asked for again") and with the tour not reading ("the tour's step is
 *  done") or not writing the note ("said in the tour, it counts everywhere"). */
test("'I have saved these words' stands under the words only while they can be read, and the tour follows it", () => {
  const p = page();
  p.key.store(SEED);
  const host = p.document.createElement("div");
  p.run("HosPhraseCover").words(host, "alpha beta");
  const button = (cls) => host.all().find((e) => e.className === cls);
  assert.ok(!button("phrase-cover-save"), "not while they are covered");
  button("phrase-cover-show").hold();
  const save = button("phrase-cover-save");
  assert.strictEqual(save.textContent, "phrase_cover.saved");
  assert.deepStrictEqual(p.ways(), [], "showing them is not saving them");
  save.click();
  assert.deepStrictEqual(p.ways(), ["phrase"]);
  assert.strictEqual(button("phrase-cover-saved").textContent, "phrase_cover.saved_noted", "it says so, in the button's place");
  button("phrase-cover-hide").click();
  button("phrase-cover-show").hold();
  assert.ok(!button("phrase-cover-save"), "and is not asked for again");
  // The tour's step reads and writes the same note.
  const tour = read("shared/onboarding-tour.js");
  p.run("var SAVED = 'hos_backup_saved';" + part(tour, "function phraseSaved()", "\n  }"));
  assert.strictEqual(p.run("phraseSaved()"), true, "the tour's step is done");
  p.key.make();
  assert.strictEqual(p.run("phraseSaved()"), false, "and not for another account");
  p.key.backedUp("file");
  p.run(part(tour, "try { localStorage.setItem(SAVED", "/* private window */ }"));
  assert.deepStrictEqual(p.ways(), ["file", "phrase"], "said in the tour, it counts everywhere");
});
