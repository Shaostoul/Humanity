// What the servers send of our scripts and styles has no comments, and is the same program all the same (scripts/bare-web.js).
//
// Run: node --test scripts/tests/bare-web.test.js   (the styles are read by a browser; without one that part says so and is skipped)
//
//  1. Texts that look like comments stay, comments between two words leave a blank, every line stays where it was.
//  2. Every script and style of the website has a copy: none is left out, each is as long as ours in lines and has no comment but a notice.
//  3. The notice of a licence goes along with the piece it stands in.
//  4. A browser makes the same rules of each style sheet as of ours.
//
// The reader of JavaScript is node's own and answers only with --expose-internals, so this asks a second node for it.

'use strict';
const test = require('node:test'), assert = require('node:assert'), fs = require('node:fs'), path = require('node:path'), vm = require('node:vm');
const { spawnSync } = require('node:child_process');

const ROOT = path.join(__dirname, '..', '..'), WEB = path.join(ROOT, 'web'), TOOL = path.join(ROOT, 'scripts', 'bare-web.js');
const { files, NOTICE } = require(TOOL);

/** What `code` gives in a node that has the reader: `tool` is bare-web.js, `input` what was handed over. */
function ask(code, input) {
  const r = spawnSync(process.execPath, ['--expose-internals', '-e', `const tool = require(${JSON.stringify(TOOL)}), input = JSON.parse(require('node:fs').readFileSync(0, 'utf8'));
    process.stdout.write(JSON.stringify((() => { ${code} })()));`], { input: JSON.stringify(input), encoding: 'utf8', maxBuffer: 1 << 28 });
  assert.strictEqual(r.status, 0, r.stderr);
  return JSON.parse(r.stdout);
}

const SCRIPTS = [
  ['a = 1; // one\nb = 2;', 'a = 1;\nb = 2;'],
  ['/* above\n   it */\nf();', '\n\nf();'],
  ['const u = \'https://a.b/c\'; // where', 'const u = \'https://a.b/c\';'],
  ['const s = "/* no */ // no";', 'const s = "/* no */ // no";'],
  ['x = `a // ${b /* out */ + `/* in */`} // c`;', 'x = `a // ${b + `/* in */`} // c`;'],
  ['r = /[/*]\\/\\/"/g; // pattern', 'r = /[/*]\\/\\/"/g;'],
  ['if (x) /\\/\\*/.test(y); // pattern after a bracket', 'if (x) /\\/\\*/.test(y);'],
  ['n = (a + b) / 2 /* half */ / c;', 'n = (a + b) / 2 / c;'],
  ['i++ / 2; // not a pattern', 'i++ / 2;'],
  ['return_ = typeof/**/x;', 'return_ = typeof x;'],
  ['a = b // ends here\n+c', 'a = b\n+c'],
  ['a = b /* over\n two */ + c', 'a = b\n+ c'],
  ['  t = `\n    kept  \n  `;  ', 't = `\n    kept  \n  `;'],
  ['// Copyright (c) 2009 Somebody\n// who asks for this line too\nq();', '// Copyright (c) 2009 Somebody\n// who asks for this line too\nq();'],
  ['/*! theirs */ q(); // ours', '/*! theirs */ q();'],
  ['/** @license theirs */\nq(); /* ours */', '/** @license theirs */\nq();'],
  ['// ours\n\n/* Licensed under the MIT license */ q(); // ours', '\n\n/* Licensed under the MIT license */ q();'],
];
const STYLES = [
  ['a { color: red; /* why */ }', 'a { color: red; }'],
  ['/* above */\n.a/* x */.b { }', '\n.a/**/.b { }'],
  ['.a /* x */ .b { }', '.a .b { }'],
  ['a::after { content: "/* no */"; }', 'a::after { content: "/* no */"; }'],
  ['a { background: url(data:image/svg+xml,/*no*/); }', 'a { background: url(data:image/svg+xml,/*no*/); }'],
  ['a {\n  /* one\n  two */\n  color: red;\n}', 'a {\n\n\ncolor: red;\n}'],
  ['/*! theirs */ a { } /* ours */', '/*! theirs */ a { } /* ours */'],
  ['/* Copyright (c) 2020 Somebody */ a { }', '/* Copyright (c) 2020 Somebody */ a { }'],
];

test('texts that look like comments stay, and every line stays where it was', () => {
  const made = ask('return { scripts: input.scripts.map(tool.script), styles: input.styles.map(tool.style) };', { scripts: SCRIPTS.map((c) => c[0]), styles: STYLES.map((c) => c[0]) });
  assert.deepStrictEqual(made.scripts, SCRIPTS.map((c) => c[1].trimEnd()));
  assert.deepStrictEqual(made.styles, STYLES.map((c) => c[1]));
});

test('a copy that is another program is told: a word glued, a text changed, a line moved', () => {
  const pairs = [['a = b', 'a  =  b'], ['typeof x', 'typeofx'], ['a = "x"', 'a = "y"'], ['a\nb', 'a;b'], ['a = 1\nb = 2', '\na = 1\nb = 2']];
  assert.deepStrictEqual(ask('return input.map(([a, b]) => tool.same(a, b));', pairs), [true, false, false, false, false]);
});

let copies = null;
/** The whole website's copies, made once. */
function made() {
  if (copies) return copies;
  const dir = fs.mkdtempSync(path.join(require('../lib/scratch.js').dir(), 'hum-bare-web-'));
  copies = { dir, left: ask('return tool.write(input);', dir) };
  return copies;
}
test.after(() => { if (copies) fs.rmSync(copies.dir, { recursive: true, force: true }); });

test('every script and style of the website has its copy, with every line and without a comment', () => {
  const { dir, left } = made(), wrong = left.map((l) => `${l.rel} is left out: ${l.why}`);
  assert.ok(files().length > 300, 'the website has more than 300');
  const scripts = {};
  for (const { rel, file } of files()) {
    if (!fs.existsSync(path.join(dir, rel))) continue;
    const ours = fs.readFileSync(file, 'utf8').replace(/\r\n/g, '\n'), copy = fs.readFileSync(path.join(dir, rel), 'utf8');
    if (ours.split('\n').length !== copy.split('\n').length) wrong.push(`${rel}: ${ours.split('\n').length} lines are ${copy.split('\n').length}`);
    if (rel.endsWith('.js')) scripts[rel] = copy;
    // The browser's own engine, which is not the reader that made the copy. A module is none of its classic scripts.
    if (rel.endsWith('.js')) { try { new vm.Script(ours); } catch { continue; } try { new vm.Script(copy); } catch (e) { wrong.push(`${rel}: ${e.message}`); } }
  }
  const comments = ask('return Object.entries(input).flatMap(([rel, text]) => tool.read(text).comments.length && !tool.NOTICE.test(text) ? [rel] : []);', scripts);
  assert.deepStrictEqual(wrong.concat(comments.map((rel) => `${rel}: a comment is left`)), []);
});

test('the notice of a licence goes along', () => {
  const { dir } = made(), lost = [], with_ = [];
  for (const { rel, file } of files()) {
    for (const line of fs.readFileSync(file, 'utf8').split(/\r?\n/).filter((l) => NOTICE.test(l))) {
      with_.push(rel);
      if (!fs.readFileSync(path.join(dir, rel), 'utf8').includes(line.trim())) lost.push(rel + ': ' + line.trim());
    }
  }
  assert.ok(with_.includes('shared/qrcode.js') && with_.includes('shared/names.js'), 'the two that have one');
  assert.deepStrictEqual(lost, []);
});

const canBrowse = !!require('../browser-webrtc.js').findBrowser();
test('a browser makes the same rules of each style sheet', { skip: canBrowse ? false : 'no browser on this computer' }, async () => {
  const PW = require('../phone-web.js'), { dir } = made(), browser = await PW.openBrowser(), other = [];
  try {
    const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
    const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
    for (const { rel, file } of files().filter((f) => f.rel.endsWith('.css'))) {
      const rules = (text) => PW.run(browser.cdp, sessionId, (css) => { const s = new CSSStyleSheet(); s.replaceSync(css); return [...s.cssRules].map((r) => r.cssText.replace(/\/\*[\s\S]*?\*\//g, ' ').replace(/\s+/g, ' ')); }, text);
      const ours = await rules(fs.readFileSync(file, 'utf8')), copy = await rules(fs.readFileSync(path.join(dir, rel), 'utf8'));
      if (!ours.length) other.push(rel + ': no rule read');
      const at = ours.findIndex((r, i) => r !== copy[i]);
      if (at >= 0 || ours.length !== copy.length) other.push(`${rel}: ${(ours[at] || '').slice(0, 120)} is ${(copy[at] || '').slice(0, 120)}`);
    }
  } finally { await browser.close(); }
  assert.deepStrictEqual(other, []);
});
