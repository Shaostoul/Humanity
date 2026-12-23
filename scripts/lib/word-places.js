// Where each word a person reads sits in the apps: what it is (a button, a hint, a heading, a notice)
// and which files show it, read off the code and the key, so nobody writes it by hand
// (docs/design/words-i18n.md, section 9; scripts/i18n-translate.js prints it in every batch, 2026-12-22).
//
// Why: "Open" on a button is 打开 and beside a door is 开着, and a translator who is given only the
// English guesses. W3C's advice on messages asks for the same: tell the translator the topic.
//
// How: every place a key is written in src/, crates/ and web/ is looked at once. The key's own ending
// (_hint, _title, _placeholder) says most; then the HTML element or attribute, the call that takes the
// words, or the name they are stored under. A key the code builds from pieces ("ship_gen.kinds." and an
// id) takes what the code says of its beginning. What nothing says is left out, never guessed.
'use strict';

const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');

/** What a key's last part says by itself. The repository's naming habit, so it is asked first. */
const ENDINGS = [
  [/(^|_)(hint|tip|tooltip)$/, 'hint'],
  [/(^|_)placeholder(_web)?$/, 'example in an empty box'],
  [/(^|_)(title|heading|h1|h2)$/, 'heading'],
  [/(^|_)(button|btn)$/, 'button'],
  [/(^|_)aria(_label)?$/, 'read aloud by a screen reader'],
];
/** The same, asked only when the code says nothing. */
const LAST_ENDINGS = [
  [/(^|_)(desc|about|intro|lead|body|note|purpose)$/, 'text'],
  [/(^|_)(label|name)$/, 'label'],
];

/** The call that takes the words, the variable or field they are kept under, or a CSS class. */
const NAMES = [
  [/hint_text|placeholder/i, 'example in an empty box'],
  [/aria/i, 'read aloud by a screen reader'],
  [/hint|tooltip|hover|\btip\b|dataset\.tip/i, 'hint'],
  [/button|btn/i, 'button'],
  [/radio|select|combo|option|choice/i, 'choice in a list'],
  [/toggle|checkbox|switch/i, 'switch'],
  [/heading|header|title|disclosure|\bh[1-4]\b|\bhdr\b/i, 'heading'],
  [/^(prompt|confirm|ask)$|dialog/i, 'question in a box'],
  [/toast|alert|notice|notify|status|^say$|addSystemMessage|^note$|warn|unreadable|log_line/i, 'notice'],
  [/^(Err|map_err|ok_or|ok_or_else|fail|refuse|refused)$|error|reject/i, 'notice of a failure'],
  [/slider|label|field|form_row|detail_row|settings_row|^row$|^stat$|column|^fact$|^figure$/i, 'label'],
];
/** An HTML element (or its attribute) that holds the words. Others say nothing: a span can be anything. */
const TAGS = { button: 'button', summary: 'heading', h1: 'heading', h2: 'heading', h3: 'heading', h4: 'heading', legend: 'heading', label: 'label', th: 'label', dt: 'label', option: 'choice in a list', a: 'link', p: 'text', li: 'text', title: 'name of the browser tab' };
const ATTRIBUTES = [
  [/placeholder/, 'example in an empty box'],
  [/tip|title/, 'hint'],
  [/aria|alt/, 'read aloud by a screen reader'],
  [/content/, 'line a search engine or a shared link shows'],
];

const first = (table, name) => { const hit = table.find(([re]) => re.test(name)); return hit ? hit[1] : null; };

/** Calls that only fetch or carry words: what is outside them says more. */
const CARRIES = /^(?:.*(?:::|\.))?(?:t|tf|tn|T|TN|html|t_dyn|keepT|keepWord|mapT|t_marked|words?|wordsOf|navWord|format!?|to_string|to_owned|into|Some|Ok|String|new|clone|as_str|esc|escapeHtml|esc_html|safe|RichText|small|strong|push|push_str|join|unwrap_or|unwrap_or_else|map|and_then|filter|vec!?|return|if|for|while|match|function|require|console\.log|concat)$/;

/** What the code around position `at` of `s` does with the words there, or null. */
function readAround(s, at) {
  let depth = 0;
  const from = Math.max(0, at - 700);
  const stored = (end) => {
    const m = /(?:\blet\s+(?:mut\s+)?|\bconst\s+|\bvar\s+|[.\w]*?)([A-Za-z_][\w.]*)\s*(?::(?!:)|=)\s*&?$/.exec(s.slice(Math.max(0, end - 80), end));
    return m ? first(NAMES, m[1].split('.').slice(-2).join('.')) : null;
  };
  for (let i = at - 1; i > from; i--) {
    const c = s[i];
    if (c === ')' || c === ']' || c === '}') depth++;
    else if (c === '(' || c === '[' || c === '{') {
      if (depth) { depth--; continue; }
      if (c === '{') {
        if (s[i - 1] !== '$') return null;
        // Inside `${...}` of a page's HTML: the element it stands in, or the attribute.
        const html = s.slice(Math.max(0, i - 500), i - 1);
        const attribute = /\s([a-zA-Z-]+)=\\?["'][^"'<>]*$/.exec(html);
        if (attribute) return first(ATTRIBUTES, attribute[1]);
        const open = html.lastIndexOf('<');
        const tag = open >= 0 && /^<([a-z0-9]+)\b[^<]*>[^<]*$/.exec(html.slice(open));
        return tag ? TAGS[tag[1]] || first(NAMES, (/class=\\?["']([^"']*)/.exec(html.slice(open)) || [])[1] || '') : null;
      }
      if (c !== '(') continue;
      const before = s.slice(Math.max(0, i - 80), i);
      const call = /([A-Za-z_][\w.:]*!?)$/.exec(before);
      if (!call) continue;
      if (/setAttribute$/.test(call[1])) return first(ATTRIBUTES, s.slice(i + 1, at));
      const last = call[1].split('::').slice(-2).join('::');
      if (!CARRIES.test(call[1])) {
        const kind = first(NAMES, last.split('.').pop());
        return kind || null;
      }
      const kept = stored(i - call[1].length);
      if (kept) return kept;
    } else if (c === ':' && !depth && /\s/.test(s[i + 1]) && /[A-Za-z_]\w*$/.test(s.slice(Math.max(0, i - 40), i))) {
      const kept = stored(i + 1);
      if (kept) return kept;
    } else if (c === ';' && !depth) return null;
    else if (c === '=' && !depth && s[i + 1] !== '>' && !/[=!<>]/.test(s[i - 1])) return stored(i + 1);
  }
  return null;
}

function walk(dir, re, out = []) {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) { if (!/^(node_modules|target|vendor|tests)$/.test(e.name)) walk(p, re, out); } else if (re.test(e.name)) out.push(p);
  }
  return out;
}

const relative = (file) => path.relative(ROOT, file).replace(/\\/g, '/');
/** The files that show words. Tests and the lists of words themselves say nothing about a place. */
const sources = () => [
  ...['src', 'crates'].flatMap((d) => walk(path.join(ROOT, d), /\.rs$/)),
  ...walk(path.join(ROOT, 'web'), /\.(js|html)$/),
].filter((f) => !/(_tests?|^tests?|i18n-en)\.(rs|js)$/.test(path.basename(f)));

/** Every place in `s` that names a key, or the beginning of one: calls `found(key, open, kind)`. */
function readFile(s, isHtml, found) {
  if (isHtml) {
    for (const m of s.matchAll(/<([a-z0-9]+)\b[^>]*>/g)) {
      for (const a of m[0].matchAll(/\sdata-i18n(-[a-z-]+)?="([^"]+)"/g)) found(a[2], false, a[1] ? first(ATTRIBUTES, a[1]) : TAGS[m[1]] || null);
    }
  }
  for (const m of s.matchAll(/["'`]([a-z][a-z0-9_]*(?:\.[A-Za-z0-9_]*)+)(["'`]|\$?\{)/g)) {
    const open = /[._]$/.test(m[1]);
    if (open || /["'`]/.test(m[2])) found(m[1], open, () => readAround(s, m.index));
  }
}

const most = (list) => {
  const n = new Map();
  for (const x of list) n.set(x, (n.get(x) || 0) + 1);
  return [...n].sort((a, b) => b[1] - a[1]).map((e) => e[0])[0] || null;
};

/** What a line is when only its English can tell: a piece the code joins to others. */
const isPiece = (english) => /^[,;:.)]|^\s|\s$/.test(english);

/**
 * Map(key -> { kind, files }) for the keys of `en`: `kind` in plain words or null, `files` the ones
 * that show it. `texts` stands in for the repository's files in a test: [{ file, text }].
 */
function wordPlaces(en, texts) {
  const at = new Map();
  const beginnings = new Map();
  const note = (map, key, file, kind) => {
    if (!map.has(key)) map.set(key, { kinds: [], files: new Set() });
    const row = map.get(key);
    row.files.add(file);
    if (kind) row.kinds.push(kind);
  };
  const plurals = new Set([...en.keys()].filter((k) => /\.(one|other)$/.test(k)).map((k) => k.replace(/\.\w+$/, '')));
  const list = texts || sources().map((f) => ({ file: relative(f), text: fs.readFileSync(f, 'utf8').replace(/#\[cfg\(test\)\]\r?\nmod \w+ \{[\s\S]*?\n\}/g, '') }));
  for (const { file, text } of list) {
    readFile(text, file.endsWith('.html'), (key, open, kind) => {
      const say = () => (typeof kind === 'function' ? kind() : kind);
      if (open) note(beginnings, key, file, say());
      else if (en.has(key)) note(at, key, file, say());
      else if (plurals.has(key)) for (const n of ['.one', '.other']) note(at, key + n, file, say());
    });
  }
  const out = new Map();
  for (const [key, english] of en) {
    const parts = key.split('.');
    let row = at.get(key);
    // The longest beginning the code builds this key from: "ship_gen.kinds." or "tasks.status_".
    let from = '';
    for (let n = key.length - 1; !row && n > 0; n--) if (/[._]/.test(key[n - 1]) && beginnings.has(key.slice(0, n))) row = beginnings.get(from = key.slice(0, n));
    // A bare group ("wallet.") holds every kind of line, so it says where one is and not what, unless
    // the line is a mere name ("kinds." and Gravel).
    const built = from.indexOf('.') !== from.length - 1 || from.endsWith('_');
    const end = parts[/^(one|other)$/.test(parts[parts.length - 1]) ? parts.length - 2 : parts.length - 1];
    // Words the code picks one of by an id: a material, a planet, a kind of file.
    const listed = from && !/[.!?…{]/.test(english) && english.split(' ').length <= (built ? 5 : 3) ? 'one of a list' : null;
    const kind = first(ENDINGS, end) || (isPiece(english) ? 'piece of a longer line' : null) || (row && (!from || built) && most(row.kinds)) || first(LAST_ENDINGS, end) || listed;
    // A whole sentence under a call that takes labels is a text; a confirmation that asks is a question.
    const sentence = /[.!]$/.test(english) && english.split(' ').length >= 4;
    const said = /(^|_)confirm(_web)?$/.test(end) && english.includes('?') ? 'question in a box' : sentence && /^(label|heading|button)$/.test(kind || '') ? 'text' : kind;
    out.set(key, { kind: said, files: row ? [...row.files] : [] });
  }
  return out;
}

module.exports = { wordPlaces, readAround };
