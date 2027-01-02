#!/usr/bin/env node
/**
 * THE WEBSITE'S SCRIPTS AND STYLES WITHOUT THEIR COMMENTS, for the servers to send (docs/design/web-shell.md, "What is sent"; 2027-01-02).
 *
 * Our comments are long on purpose, and nearly half of what a phone had to load: the chat's scripts weigh 1,052 KB on the wire with them and
 * 612 without, an average page's 189 and 124. The repository keeps every one of them. This writes copies of web/ without them:
 *
 *   node --expose-internals scripts/bare-web.js --out <folder>   every script and style that gets lighter, in <folder>/<its path in web/>
 *   node --expose-internals scripts/bare-web.js --sizes          what each page's scripts weigh, with and without
 *
 * WHAT STAYS. Every line in its place, so an error somebody reports names the line of our own file. Every notice of a licence (NOTICE below):
 * whoever wrote a piece we use asked for it to go along. web/shared/vendor/, which comes as its makers packed it. Comments in the pages' HTML.
 *
 * HOW A COMMENT IS TOLD FROM A TEXT that only looks like one ('https://…', a pattern with two strokes): by the reader of JavaScript that node
 * carries inside (acorn; `--expose-internals` lets a script ask for it). It gives every word of a script and where it stands; what is between
 * two words is blank or a comment. THE PROOF: each copy is read again and has to give the same words in the same lines. One that does not is
 * left out, and so is a script the reader cannot read: the server then sends ours as it is. scripts/tests/bare-web.test.js lets none be left out.
 *
 * Nothing of this is in the repository. scripts/pack-light-website.sh packs the copies, scripts/sync-web-root.sh lays them out.
 */
'use strict';
const fs = require('node:fs'), path = require('node:path'), zlib = require('node:zlib');
const { spawnSync } = require('node:child_process');

const ROOT = path.resolve(__dirname, '..'), WEB = path.join(ROOT, 'web');
/** A comment that has to go along with what it stands beside: by its words, or by the marks a packer leaves standing. */
const NOTICE = /copyright (\(c\)|©|\d)|licen[cs]ed under|permission is hereby granted|SPDX-License|@(licen[cs]e|copyright|preserve)\b|\/\*!/i;
/** As their makers packed them, and the whole list of words, which has no comments. */
const AS_THEY_ARE = /^shared\/(vendor\/|i18n-en\.js$|words\/)/;

/** Every word of a script with its place, and every comment: { words: [{ start, end, line }], comments: [{ line, start, end }] }. */
function read(text) {
  let acorn;
  try { acorn = require('internal/deps/acorn/acorn/dist/acorn'); } catch { throw new Error('node does not give its reader of JavaScript: start this with node --expose-internals'); }
  const at = (sourceType) => {
    const words = [], comments = [];
    acorn.parse(text, { ecmaVersion: 'latest', sourceType, allowHashBang: true, locations: true,
      onToken: (t) => words.push({ start: t.start, end: t.end, line: t.loc.start.line }),
      onComment: (block, _, start, end) => comments.push({ line: !block, start, end }) });
    return { words, comments };
  };
  // A classic script first: some words (`await`) are names there and not in a module.
  try { return at('script'); } catch { return at('module'); }
}

/** What is left of a stretch between two words: its line breaks, else one blank. */
const breaks = (s) => '\n'.repeat(s.split('\n').length - 1), gap = (s) => breaks(s) || (s ? ' ' : '');

/** Whether two scripts are the same program: the same words, each in the same line. */
function same(a, b) {
  const one = read(a).words, two = read(b).words;
  return one.length === two.length && one.every((w, i) => w.line === two[i].line && a.slice(w.start, w.end) === b.slice(two[i].start, two[i].end));
}

/** A script without its comments; throws where the copy would not be the same program. */
function script(text) {
  const { words, comments } = read(text);
  // Lines of `//` right under each other are one comment: a notice is kept whole.
  const kept = [];
  for (let i = 0; i < comments.length; i++) {
    let j = i;
    while (comments[j].line && comments[j + 1] && comments[j + 1].line && !text.slice(comments[j].end, comments[j + 1].start).trim()) j++;
    if (NOTICE.test(text.slice(comments[i].start, comments[j].end))) kept.push({ start: comments[i].start, end: comments[j].end });
    i = j;
  }
  let out = '', from = 0;
  for (const p of [...words, ...kept].sort((a, b) => a.start - b.start || a.end - b.end)) {
    out += (from && p.start < text.length ? gap : breaks)(text.slice(from, p.start)) + text.slice(p.start, p.end);
    from = p.end;
  }
  out += breaks(text.slice(from));
  if (!same(text, out)) throw new Error('the copy does not read as the same program');
  return out;
}

// A style sheet without its comments. In CSS a comment is no blank: ".a" and ".b" with one between them are one thing, with a blank between them
// two. So where a comment alone stands between two words an empty one stays. A sheet with a notice in it goes as it is.
function style(text) {
  if (NOTICE.test(text)) return text;
  let out = '', blank = false, comment = false, lines = 0;
  const put = (next) => {
    const apart = /[{};,]$|^$/.test(out.slice(-1)) || /^[{};,]|^$/.test(next);
    if (blank || (comment && apart)) out += '\n'.repeat(lines) || (blank ? ' ' : '');
    else if (comment) out += '/**/';
    out += next;
    blank = comment = false;
    lines = 0;
  };
  // A comment, a blank, a text in quotes, an address without quotes, then whatever else there is.
  for (const [p] of text.matchAll(/\/\*[\s\S]*?(?:\*\/|$)|\s+|"(?:[^"\\]|\\[\s\S])*"|'(?:[^'\\]|\\[\s\S])*'|url\([^)"']*\)|[^\s"'/u]+|[\s\S]/gi)) {
    const isComment = p.startsWith('/*');
    if (isComment || !p.trim()) { if (isComment) comment = true; else blank = true; lines += p.split('\n').length - 1; } else put(p);
  }
  put('');
  return out;
}

/** Every script and style of web/ with its path there: [{ rel, file }]. */
function files(web = WEB) {
  return fs.readdirSync(web, { recursive: true }).map((n) => n.split(path.sep).join('/')).filter((rel) => /\.(js|css)$/.test(rel) && !AS_THEY_ARE.test(rel)).sort()
    .map((rel) => ({ rel, file: path.join(web, rel) }));
}

/** One of them without its comments. */
const bare = (rel, text) => (rel.endsWith('.js') ? script(text) : style(text));

/** Writes the copies and gives what was left out and why: [{ rel, why }]. */
function write(out, web = WEB) {
  const left = [];
  for (const { rel, file } of files(web)) {
    const to = path.join(out, rel);
    try {
      const text = bare(rel, fs.readFileSync(file, 'utf8'));
      fs.mkdirSync(path.dirname(to), { recursive: true });
      fs.writeFileSync(to, text);
    } catch (e) {
      if (/--expose-internals/.test(e.message)) throw e;
      left.push({ rel, why: e.message });
    }
  }
  return left;
}

/** The copies for a script that runs without --expose-internals: of the repository at `root`, into `out`. Says whether they are there. */
function make(out, root = ROOT) {
  return spawnSync(process.execPath, ['--expose-internals', path.join(root, 'scripts', 'bare-web.js'), '--out', out], { stdio: ['ignore', 'ignore', 'inherit'], windowsHide: true }).status === 0;
}

function main(argv) {
  const at = argv.indexOf('--out');
  if (at >= 0) {
    const left = write(path.resolve(argv[at + 1]));
    for (const { rel, why } of left) console.log('bare-web: ' + rel + ' goes as it is: ' + why);
    console.log('bare-web: wrote ' + (files().length - left.length) + ' scripts and styles to ' + argv[at + 1]);
    return;
  }
  const kb = (text) => zlib.gzipSync(text, { level: 5 }).length / 1024, weigh = new Map(files().map(({ rel, file }) => { const t = fs.readFileSync(file, 'utf8'); return [rel, [kb(t), kb(bare(rel, t))]]; }));
  for (const [name, file] of Object.entries(require('./page-words.js').pages())) {
    const sum = [0, 0];
    for (const [, url] of fs.readFileSync(file, 'utf8').matchAll(/<(?:script|link)\b[^>]*?(?:src|href)="?\/([^"?\s>]+\.(?:js|css))/g)) (weigh.get(url) || []).forEach((v, i) => { sum[i] += v; });
    console.log(name.padEnd(22) + sum.map((v) => v.toFixed(0).padStart(6)).join(' KB, without comments') + ' KB');
  }
}
if (require.main === module) main(process.argv.slice(2));
module.exports = { script, style, same, files, write, make, read, NOTICE };
