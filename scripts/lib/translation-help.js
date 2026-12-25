/**
 * What makes a translation cost less without making it worse (docs/design/words-i18n.md, section 11;
 * operator, 2026-12-25: "Is there any way we can condense the translation process reliably?"):
 *
 *   starterOf    which part of the starter set (data/i18n/translating/starter.json) a line belongs to
 *   repeatsOf    the translation a line's English, or one of its sentences, already has elsewhere
 *   doubtsOf     what a script can see is odd about an answer, so that a reader spends no time on it
 *   sheet        the one page a translator reads: the rules, the words of THIS batch, ten examples
 *
 * Nothing here decides anything: a repeat is offered and a person or agent takes it; a doubt is
 * shown and never refuses a line (what is refused is `problems` in scripts/i18n-translate.js).
 */
'use strict';

const words = (s) => s.split(/\s+/).filter(Boolean).length;
const within = (key, picks) => picks.some((p) => key === p || (key.startsWith(p) && '.#/'.includes(key[p.length])));

/** Map(key -> the name of its part) for the keys in the starter set; the first part that names a key has it. */
function starterOf(keys, starter) {
  const out = new Map();
  for (const key of keys) {
    const long = key.includes('#');
    const part = starter.parts.find((p) => within(key, long ? p.texts : p.keys) && !within(key, p.not || []));
    if (part) out.set(key, part.name);
  }
  return out;
}

/** The sentences of a text, each with its own mark: ["One.", "Two?"]. */
const sentences = (s) => s.split(/(?<=[.!?。！？])\s+|\n+/).map((x) => x.trim()).filter(Boolean);

/**
 * What is already translated: { line(english) -> [{ key, text }], sentence(english) -> text }.
 * `pairs` is [key, English, translation] for the lines whose translation is current. A sentence is
 * known only from lines that have as many sentences in both languages, in the same order.
 */
function repeatsOf(pairs) {
  const lines = new Map();
  const said = new Map();
  for (const [key, english, text] of pairs) {
    if (!lines.has(english)) lines.set(english, []);
    if (!lines.get(english).some((t) => t.text === text)) lines.get(english).push({ key, text });
    const a = sentences(english);
    const b = sentences(text);
    if (a.length === b.length && a.length > 1) a.forEach((s, i) => { if (words(s) >= 6 && !said.has(s)) said.set(s, b[i]); });
    else if (a.length === 1 && b.length === 1 && words(english) >= 6 && !said.has(english)) said.set(english, text);
  }
  return {
    line: (english) => lines.get(english) || [],
    // Only for a text of several sentences: a whole line is offered as a line.
    sentencesIn: (english) => {
      const s = sentences(english);
      return s.length < 2 ? [] : s.filter((x) => said.has(x)).map((x) => [x, said.get(x)]);
    },
  };
}

/** The numbers of a text, however they are grouped: 1,500 and 1 500 and 1500 are one number. */
function numbers(s) {
  const bare = s.replace(/\{\{[^{}]*\}\}/g, ' ').replace(/(\d)[,\u00a0\u202f ](?=\d{3}(?!\d))/g, '$1');
  return (bare.match(/\d+(?:[.:]\d+)*/g) || []).sort();
}

/**
 * What looks odd about one translated line: ["numbers: the English has 15, this has 50", ...] (only those that differ).
 * `checks` is the language's own list in its terms file: `avoid` [{ find, why }] and `expect`
 * [{ english, find, why }] (a line whose English matches the one should match the other).
 * `kind` is what the line is (a button, a tab), from scripts/lib/word-places.js.
 */
function doubtsOf(english, text, checks = {}, kind = '') {
  const out = [];
  const a = numbers(english);
  const b = numbers(text);
  const missing = a.filter((n) => !b.includes(n));
  const extra = b.filter((n) => !a.includes(n));
  if (missing.length || extra.length) out.push('numbers: the English has ' + ([...new Set(missing)].join(', ') || 'no more') + ', this has ' + ([...new Set(extra)].join(', ') || 'none for it'));
  if (text === english && words(english) >= 4 && /[a-z]{3}/.test(english) && !/^(\/|https?:|<|`)/.test(english)) out.push('it is still the English');
  if (/^(button|tab|menu)/.test(kind) && text.length > english.length * (checks.longer || 1.6) + 6) out.push('long for a ' + kind.split(',')[0] + ': ' + text.length + ' letters for ' + english.length);
  for (const c of checks.avoid || []) if (new RegExp(c.find, 'iu').test(text)) out.push(c.why);
  for (const c of checks.expect || []) if (new RegExp(c.english, 'iu').test(english) && !new RegExp(c.find, 'iu').test(text)) out.push(c.why);
  return out;
}

/** The terms of the list whose English stands in one of these lines: [[English, words, note]]. */
function termsIn(lines, terms) {
  const all = lines.join('\n').toLowerCase();
  const out = [];
  for (const [name, t] of Object.entries(terms || {})) {
    // "key (cryptographic)" and "encrypt, encrypted" are looked for as key, encrypt, encrypted.
    const names = name.replace(/\([^)]*\)/g, '').split(',').map((s) => s.trim().toLowerCase()).filter(Boolean);
    const hit = names.some((n) => new RegExp('(^|[^a-z])' + n.replace(/[.*+?^${}()|[\]\\]/g, '\\$&') + '(s|es|ed|ing)?($|[^a-z])').test(all));
    if (hit) out.push([name, Object.entries(t).filter(([k]) => k !== 'note').map(([, v]) => [].concat(v).join(' / ')).join(' / '), t.note || '']);
  }
  return out;
}

/**
 * Ten lines already translated that show how it is done: from the same groups first, each of
 * another shape (a mark, a placeholder, several sentences, a button), none longer than 30 words.
 */
function examplesFor(groups, pairs, n = 10) {
  const shape = ([, en]) => [/\[\[/.test(en), /\{\{/.test(en), sentences(en).length > 1, words(en) <= 3, /\?/.test(en)].map(Number).join('');
  const near = pairs.filter(([key]) => groups.includes(key.split(/[.#]/)[0]));
  const out = [];
  const seen = new Map();
  for (const row of [...near, ...pairs]) {
    if (out.length >= n) break;
    if (words(row[1]) > 30 || row[1] === row[2] || out.some((r) => r[1] === row[1])) continue;
    const s = shape(row);
    if ((seen.get(s) || 0) >= 2) continue;
    seen.set(s, (seen.get(s) || 0) + 1);
    out.push(row);
  }
  return out;
}

/** The one page a translator reads beside a batch. */
function sheet({ language, notes, lines, groups, pairs, careful }) {
  const out = ['# ' + language + ': all there is to read for this batch', ''];
  out.push('Answer in `<name>.<code>.txt`, one line each: `number|translation`. Where a line offers `= ...`, answer `number|=` to take it as it is, but only when it says the same thing here.');
  out.push('A script checks placeholders, marks, tags, line breaks, numbers and words to avoid. Spend your care on the meaning.');
  if (careful) out.push('', 'These lines are about danger, medicine, money, consent or keys: say exactly what the English says, and leave a line unanswered rather than guess.');
  out.push('', '## Rules', '', ...(notes.rules || []).map((r) => '- ' + r));
  const terms = termsIn(lines, notes.terms);
  if (terms.length) out.push('', '## Words in this batch', '', ...terms.map(([a, b, c]) => '- ' + a + ' = ' + b + (c ? ' (' + c + ')' : '')));
  const ex = examplesFor(groups, pairs);
  if (ex.length) out.push('', '## Ten lines as they should sound', '', ...ex.map(([, a, b]) => '- ' + a.replace(/\n/g, '\\n') + '\n  ' + b.replace(/\n/g, '\\n')));
  return out.join('\n') + '\n';
}

module.exports = { starterOf, sentences, repeatsOf, numbers, doubtsOf, termsIn, examplesFor, sheet, within };
