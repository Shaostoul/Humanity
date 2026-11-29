// The website's app voice is built only from i18n keys WRITTEN IN THE CODE (the owner branch's ninth
// review, 2026-11-22, fixed in round 10; tightened after the round-10 critic, 2026-11-28).
// web/chat/app.js `appLine(key, args)` is the one way to a line with the app's mark, and
// `appArg.words(key)` puts more of the app's words into one. Both look the key up with i18n.t, which
// shows a key no language has AS ITSELF, so `appLine(msg.text)` would draw a relay's words under the
// app's mark. This lint reads every script in web/ as JavaScript TOKENS (strings, template literals
// with their ${...} code, regular expressions and comments told apart) and holds:
//
// - appLine is a top-level const (since the round-10 critic's second look), shared by the page's
//   scripts but no property of window, so window['appLine'], self['app' + 'Line'] and globalThis.appLine
//   find nothing (scripts/tests/app-voice-sweep-web.test.js checks that at run time); appArg too;
// - every bare `appLine` and every `appArg.words` is CALLED with EXACTLY ONE string literal key,
//   followed only by `,` or `)`, that is in data/i18n/en.json; appLine's other key is
//   APP_PINNED_REFUSAL (the sentences both apps pin for why nothing was sent);
// - neither is reached another way: no `appLine` but its definition, a call, or a `typeof appLine`
//   check (no member access, no `const f = appLine`, no `{ appLine }`, no assignment), no bracket
//   access naming either (`x['appLine']`), `appArg` only as `appArg.name(`, `.quote(`, `.words(` or
//   `._is(`, outside its own definition; appLine defined once. A / after the ) of an if, while, for
//   or with header starts a regular expression, so a quote inside one cannot hide a call.
//
// The desktop app's twin is tests/app_voice_key_lint.rs.
//
// Run: node --test scripts/tests/app-line-key-web.test.js
//
// Seen red 2026-11-27: with `appLine(msg.text)` written into a copy of web/chat/app.js
// (HOS_WEB_DIR, scratchpad ownfix12-red-web.log), "every appLine and appArg.words key is a literal
// in English" failed naming that line ("app.js:2041: appLine's key is not a string literal"). Seen
// red 2026-11-28: round 10's line scanner passed the critic's bypasses (`window.appLine(msg.text)`,
// an apostrophe earlier on the line, `appLine('owner.claim_help' + msg.text)`, `&& msg.text`), each
// now a case of the scanner's own test, which failed on them against it (ownfix12-red-web2.log). Seen
// red 2026-11-28 again (the critic's second look, ownfix12-red-web3.log): the bracket accesses and a
// regular expression right after an if header passed that scanner. Seen red 2026-11-28 a third time
// (the critic's last look, ownfix13-red-web.log): `arr.with(1, 2) / 3` and `obj.for(1) / 3` were read
// as headers, and the / as a regular expression that swallowed the bad call after it.
'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.resolve(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');

/** en.json's dotted keys (strings only, as i18n.js reads them). */
function englishKeys() {
  const out = new Set();
  const walk = (o, prefix) => {
    for (const [k, v] of Object.entries(o)) {
      const key = prefix ? prefix + '.' + k : k;
      if (typeof v === 'string') out.add(key);
      else if (v && typeof v === 'object' && !Array.isArray(v)) walk(v, key);
    }
  };
  walk(JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8')), '');
  return out;
}

// After these, a `/` starts a regular expression; after anything else it divides.
const BEFORE_REGEX = new Set(['return', 'typeof', 'case', 'do', 'else', 'in', 'of', 'new', 'delete', 'void', 'throw', 'instanceof', 'yield', 'await']);

/**
 * JavaScript as tokens: { t: 'id' | 'str' | 'num' | 'punct' | 're' | 'tpl', v, line }. A template
 * literal's text is one 'tpl' token per piece, and the code inside its ${...} is tokenized as code.
 */
function tokenize(src) {
  const out = [];
  let i = 0;
  let line = 1;
  const stack = []; // for each open ${: the brace depth inside it
  const parens = []; // for each open (: whether it opens an if/while/for/with header
  const last = () => out[out.length - 1];
  const regexAllowed = () => {
    const p = last();
    if (!p) return true;
    if (p.t === 'id') return BEFORE_REGEX.has(p.v);
    if (p.t === 'num' || p.t === 'str' || p.t === 're' || p.t === 'tpl') return false;
    // After the ) of an if/while/for/with header a / starts a regular expression (the classic
    // rule; the round-10 critic: `if (ok) /'/.test(s)` read as division let the ' swallow the line).
    if (p.v === ')') return p.header === true;
    return p.v !== ']';
  };
  const template = () => {
    // At the character after ` or after the } that closes a ${: read text to ` or ${.
    let v = '';
    while (i < src.length) {
      const ch = src[i];
      if (ch === '\\') { v += src.slice(i, i + 2); i += 2; continue; }
      if (ch === '`') { i++; out.push({ t: 'tpl', v, line }); return; }
      if (ch === '$' && src[i + 1] === '{') { i += 2; out.push({ t: 'tpl', v, line }); stack.push(0); return; }
      if (ch === '\n') line++;
      v += ch;
      i++;
    }
  };
  while (i < src.length) {
    const ch = src[i];
    if (ch === '\n') { line++; i++; continue; }
    if (/\s/.test(ch)) { i++; continue; }
    if (ch === '/' && src[i + 1] === '/') { while (i < src.length && src[i] !== '\n') i++; continue; }
    if (ch === '/' && src[i + 1] === '*') {
      const end = src.indexOf('*/', i + 2);
      const stop = end < 0 ? src.length : end + 2;
      line += (src.slice(i, stop).match(/\n/g) || []).length;
      i = stop;
      continue;
    }
    if (ch === '"' || ch === "'") {
      let j = i + 1;
      let v = '';
      while (j < src.length && src[j] !== ch && src[j] !== '\n') {
        if (src[j] === '\\') { v += src.slice(j, j + 2); j += 2; continue; }
        v += src[j];
        j++;
      }
      out.push({ t: 'str', v, line });
      i = j + 1;
      continue;
    }
    if (ch === '`') { i++; template(); continue; }
    if (ch === '}' && stack.length && stack[stack.length - 1] === 0) { stack.pop(); i++; template(); continue; }
    if (ch === '{' && stack.length) stack[stack.length - 1]++;
    if (ch === '}' && stack.length) stack[stack.length - 1]--;
    if (ch === '/' && regexAllowed()) {
      let j = i + 1;
      let inClass = false;
      while (j < src.length && src[j] !== '\n') {
        if (src[j] === '\\') { j += 2; continue; }
        if (src[j] === '[') inClass = true;
        else if (src[j] === ']') inClass = false;
        else if (src[j] === '/' && !inClass) break;
        j++;
      }
      j++;
      while (j < src.length && /[a-z]/i.test(src[j])) j++;
      out.push({ t: 're', v: src.slice(i, j), line });
      i = j;
      continue;
    }
    if (/[A-Za-z_$]/.test(ch)) {
      let j = i + 1;
      while (j < src.length && /[\w$]/.test(src[j])) j++;
      out.push({ t: 'id', v: src.slice(i, j), line });
      i = j;
      continue;
    }
    if (/[0-9]/.test(ch)) {
      let j = i + 1;
      while (j < src.length && /[\w.]/.test(src[j])) j++;
      out.push({ t: 'num', v: src.slice(i, j), line });
      i = j;
      continue;
    }
    const tok = { t: 'punct', v: ch, line };
    // A keyword after a `.` is a method name (`arr.with(1, 2) / 3`), never a header (the round-10
    // critic's last look: such a / was read as a regular expression that swallowed the line).
    if (ch === '(') parens.push(is(last(), 'id') && ['if', 'while', 'for', 'with'].includes(last().v) && !is(out[out.length - 2], 'punct', '.'));
    if (ch === ')') tok.header = parens.pop() === true;
    out.push(tok);
    i++;
  }
  return out;
}

const is = (tok, t, v) => !!tok && tok.t === t && (v === undefined || tok.v === v);

/** Every problem in `src`: [line, what is wrong]. */
function problems(src, english) {
  const toks = tokenize(src);
  const out = [];
  // A key call at toks[at] (the name): `(`, exactly one string literal in English (or, for
  // appLine, APP_PINNED_REFUSAL), then `,` or `)`.
  const keyCall = (at, call, pinnedOk) => {
    const line = toks[at].line;
    if (!is(toks[at + 1], 'punct', '(')) { out.push([line, call + ' used as a value, not called with a literal key']); return; }
    const key = toks[at + 2];
    const next = toks[at + 3];
    const ends = is(next, 'punct', ',') || is(next, 'punct', ')');
    if (pinnedOk && is(key, 'id', 'APP_PINNED_REFUSAL') && ends) return;
    if (!is(key, 'str') || !ends) { out.push([line, call + "'s key is not exactly one string literal"]); return; }
    if (!english.has(key.v)) out.push([line, call + '("' + key.v + '"): no such key in data/i18n/en.json']);
  };
  for (let i = 0; i < toks.length; i++) {
    const tok = toks[i];
    // A bracket access naming appLine or appArg (`window['appLine']`): never how either is reached.
    if (is(tok, 'punct', '[') && is(toks[i + 1], 'str') && ['appLine', 'appArg'].includes(toks[i + 1].v)) {
      out.push([tok.line, toks[i + 1].v + ' reached by a bracket access']);
      continue;
    }
    if (tok.t !== 'id') continue;
    const prev = toks[i - 1];
    if (tok.v === 'appLine') {
      if (is(prev, 'id', 'const') && is(toks[i + 1], 'punct', '=')) continue; // its definition
      if (is(prev, 'id', 'typeof')) continue;
      // Not on window since the round-10 critic (a const), so a member access is always a mistake.
      if (is(prev, 'punct', '.')) { out.push([tok.line, 'appLine is no property of anything: call it by its bare name']); continue; }
      keyCall(i, 'appLine', true);
    } else if (tok.v === 'appArg') {
      if (is(prev, 'id', 'const') || is(prev, 'id', 'let') || is(prev, 'id', 'var')) continue; // its definition
      const member = toks[i + 2];
      if (!is(toks[i + 1], 'punct', '.') || !member || !['name', 'quote', 'words', '_is'].includes(member.v)) {
        out.push([tok.line, 'appArg used other than as appArg.name(, .quote(, .words( or ._is(']);
        continue;
      }
      if (member.v === 'words') keyCall(i + 2, 'appArg.words', false);
      else if (!is(toks[i + 3], 'punct', '(')) out.push([tok.line, 'appArg.' + member.v + ' used as a value']);
    }
  }
  return out;
}

function jsFiles(dir, out = []) {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) jsFiles(p, out);
    else if (e.name.endsWith('.js')) out.push(p);
  }
  return out;
}

test('every appLine and appArg.words key is a literal in English', () => {
  const english = englishKeys();
  assert.ok(english.has('owner.claim_help'), 'en.json was read');
  const bad = [];
  let calls = 0;
  let defined = 0;
  for (const f of jsFiles(WEB)) {
    const src = fs.readFileSync(f, 'utf8');
    const toks = tokenize(src);
    toks.forEach((t, i) => {
      if (!is(t, 'id', 'appLine')) return;
      if (is(toks[i - 1], 'id', 'const') && is(toks[i + 1], 'punct', '=')) defined++;
      else if (is(toks[i + 1], 'punct', '(')) calls++;
    });
    for (const [line, why] of problems(src, english)) bad.push(path.relative(ROOT, f) + ':' + line + ': ' + why);
  }
  assert.ok(calls >= 5, 'the scan found the app lines (' + calls + ')');
  assert.strictEqual(defined, 1, 'appLine is defined once (web/chat/app.js)');
  assert.deepStrictEqual(bad, [], 'appLine takes only i18n keys written in the code (i18n.t shows a missing key as itself, so a key is never text from the network)');
});

test('the scanner refuses a key that is not a literal in English', () => {
  const english = new Set(['owner.claim_help']);
  const good = [
    "const appLine = function (key, args) {};",
    "if (ok) /'/.test(s) && appLine('owner.claim_help');",
    "const q = arr.with(1, 2) / 3; appLine('owner.claim_help'); const r = 'it\\'s';",
    "appLine('owner.claim_help');",
    "appLine(\n  \"owner.claim_help\", { n: 1, w: appArg.words('owner.claim_help') });",
    "appLine(APP_PINNED_REFUSAL, { why, name: appArg.name(n) });",
    "if (typeof appLine === 'function') {}",
    "// appLine(msg.text) in a comment",
    "const s = \"it's\"; appLine('owner.claim_help');",
    "const re = /[\"'`]+/g; appLine('owner.claim_help');",
    "const t = `a ${x} it's`; appLine('owner.claim_help');",
    "appLine('owner.claim_help', { q: appArg.quote(x) });",
    "const appArg = (() => { const words = (key) => key; return { words }; })();",
    "throw new TypeError('appLine takes numbers and appArg values only');",
    "const n = a / b; appLine('owner.claim_help');",
  ].join('\n');
  assert.deepStrictEqual(problems(good, english), [], 'literal keys in English');
  for (const hostile of [
    'appLine(msg.text);',
    "appLine('no.such.key');",
    'appLine(`owner.${x}`);',
    'items.forEach(appLine);',
    'appLine(k, { w: appArg.words(msg.key) });',
    // The round-10 critic's bypasses of the line scanner:
    'window.appLine(msg.text);',
    'globalThis.appLine(msg.text);',
    "const s = \"it's\"; appLine(msg.text);",
    "appLine('owner.claim_help' + msg.text);",
    "appLine('owner.claim_help' && msg.text);",
    // And more of the kind:
    'const f = appLine;',
    'const o = { appLine };',
    'window.appLine = (k) => k;',
    "const w = appArg['words'];",
    'const { words } = appArg;',
    "const re = /'/; appLine(msg.text);",
    'const t = `${appLine(msg.text)}`;',
    // The round-10 critic's second look:
    "window['appLine'](msg.text);",
    "window[\"appLine\"]('owner.claim_help');",
    "const w = x['appArg'];",
    "window.appLine('owner.claim_help');",
    "if (ok) /'/.test(s) && appLine(msg.text);",
    "while (x) /\"/.test(s) && appLine(msg.text);",
    // The critic's last look: a keyword after a `.` is a method, so its ( ) is no header.
    "const x = arr.with(1, 2) / 3; appLine(msg.text); const y = a / b;",
    "const z = obj.for(1) / 3; appLine(msg.text); const w = c / d;",
  ]) {
    assert.ok(problems(hostile, english).length > 0, 'passed: ' + hostile);
  }
});
