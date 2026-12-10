// ── text-find.js ──────────────────────────────────────────────────────────
// Finding words inside text in every writing system (2026-12-08; gap C12 of
// docs/design/mobile-pilot.md, "Searching inside direct messages and groups").
//
// The website's twin of the desktop and phone app's
// crates/humanity-core/src/text_find.rs, which explains the decision in full:
// a NORMALISED SUBSTRING match aligned to letters, not word segmentation
// (Thai, Chinese and Japanese write no spaces, a segmenter splits a lone query
// differently from the same letters in a sentence, and a single Chinese
// character is a real search). Each letter (a base character with its marks,
// a Korean syllable, an emoji with what is joined to it) is folded on its own:
// NFKD, lower case, "ß" as "ss" and final "ς" as "σ", then, only when accents
// are ignored, the Latin, Greek and Cyrillic accent marks, Hebrew points and
// Arabic vowel marks dropped and the letters with a stroke made plain; then
// NFC. A match begins and ends where letters do. Every word of the query must
// be found. Both are held to tests/fixtures/text-find-cases.json
// (scripts/tests/text-find-web.test.js runs it here).
//
// Pure: plain text in, ranges out (UTF-16 offsets), nothing read or sent.
// A classic script in the browser (HosTextFind on window), a CommonJS module
// under Node.
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  const ZWJ = '\u200D';
  const MAX_MARKS = 16;
  const CUT = '…';
  const MARK = /^\p{M}$/u;
  const ASCII = /^[\x00-\x7F]*$/;

  function isMark(c) { return MARK.test(c); }

  /** The marks dropped when accents are ignored: text_find.rs `is_accent_mark`, the same blocks. */
  function isAccentMark(c) {
    const u = c.codePointAt(0);
    const inBlocks = (u >= 0x0300 && u <= 0x036F) || (u >= 0x1AB0 && u <= 0x1AFF) ||
      (u >= 0x1DC0 && u <= 0x1DFF) || (u >= 0x20D0 && u <= 0x20FF) || (u >= 0xFE20 && u <= 0xFE2F) ||
      (u >= 0x0591 && u <= 0x05C7) || (u >= 0x0610 && u <= 0x061A) || (u >= 0x064B && u <= 0x065F) ||
      u === 0x0670 || (u >= 0x06D6 && u <= 0x06ED) || (u >= 0x08D3 && u <= 0x08FF);
    return inBlocks && isMark(c);
  }

  const UNSTROKED = { 'đ': 'd', 'ł': 'l', 'ø': 'o', 'ħ': 'h', 'ŧ': 't', 'ı': 'i' };

  function pushFolded(l, ignoreAccents, out) {
    if (l === 'ß') return out + 'ss';
    if (l === 'ς') return out + 'σ';
    if (ignoreAccents && isAccentMark(l)) return out;
    if (ignoreAccents) return out + (Object.prototype.hasOwnProperty.call(UNSTROKED, l) ? UNSTROKED[l] : l);
    return out + l;
  }

  /** text_find.rs `simple`: a one-character letter folding leaves alone, or null. */
  function simple(c, ignoreAccents) {
    if (c.length === 1 && c.charCodeAt(0) < 0x80) return c.toLowerCase();
    const u = c.codePointAt(0);
    if (u >= 0xAC00 && u <= 0xD7A3) return c;
    if (c === 'ß' || c === 'ς' || c === 'ẞ' || isMark(c)) return null;
    if (ignoreAccents && Object.prototype.hasOwnProperty.call(UNSTROKED, c)) return null;
    if (c.normalize('NFKD') !== c) return null;
    return c.toLowerCase() === c ? c : null;
  }

  function foldLetter(letter, ignoreAccents) {
    const cps = Array.from(letter);
    if (cps.length === 1) {
      const f = simple(cps[0], ignoreAccents);
      if (f !== null) return f;
    }
    let s = '';
    for (const d of letter.normalize('NFKD')) {
      for (const l of d.toLowerCase()) s = pushFolded(l, ignoreAccents, s);
    }
    return s.normalize('NFC');
  }

  /**
   * Fold `text` for searching. Returns {text, starts, from, len}: the folded
   * text, where each letter's folded form starts in it, where each letter
   * starts in the original (both null when the text is all ASCII: every unit
   * its own letter), and the original's length.
   */
  function fold(text, ignoreAccents) {
    text = String(text == null ? '' : text);
    if (ASCII.test(text)) return { text: text.toLowerCase(), starts: null, from: null, len: text.length };
    let out = '';
    const starts = [];
    const from = [];
    let letterAt = 0;
    let afterJoiner = false;
    let i = 0;
    for (const c of text) {
      const continues = i > 0 && (isMark(c) || c === ZWJ || afterJoiner);
      if (i > 0 && !continues) {
        starts.push(out.length);
        from.push(letterAt);
        out += foldLetter(text.slice(letterAt, i), ignoreAccents);
        letterAt = i;
      }
      afterJoiner = c === ZWJ;
      i += c.length;
    }
    if (text.length > 0) {
      starts.push(out.length);
      from.push(letterAt);
      out += foldLetter(text.slice(letterAt), ignoreAccents);
    }
    return { text: out, starts, from, len: text.length };
  }

  function lowerBound(arr, v) {
    let lo = 0, hi = arr.length;
    while (lo < hi) { const mid = (lo + hi) >> 1; if (arr[mid] < v) lo = mid + 1; else hi = mid; }
    return lo;
  }
  function beginsAt(f, b) {
    if (!f.starts) return true;
    const k = lowerBound(f.starts, b);
    return k < f.starts.length && f.starts[k] === b;
  }
  function endsAt(f, b) { return b === f.text.length || beginsAt(f, b); }
  function original(f, a, b) {
    if (!f.starts) return [a, b];
    const first = lowerBound(f.starts, a);
    const after = lowerBound(f.starts, b);
    const start = first < f.from.length ? f.from[first] : f.len;
    const end = after < f.from.length ? f.from[after] : f.len;
    return [start, end];
  }

  function places(f, term, into) {
    let found = false;
    let from = 0;
    const hay = f.text;
    for (;;) {
      const a = hay.indexOf(term, from);
      if (a < 0) break;
      const b = a + term.length;
      if (beginsAt(f, a) && endsAt(f, b)) {
        found = true;
        if (into.length < MAX_MARKS) into.push(original(f, a, b));
        from = b;
      } else {
        const cp = hay.codePointAt(a);
        from = a + (cp > 0xFFFF ? 2 : 1);
      }
    }
    return found;
  }

  /** A query's words folded once (split on spaces), or null when it has none. */
  function query(words, ignoreAccents) {
    const terms = [];
    for (const w of String(words == null ? '' : words).split(/\s+/u)) {
      if (!w) continue;
      const f = fold(w, ignoreAccents).text;
      if (f && !terms.includes(f)) terms.push(f);
    }
    return terms.length ? { terms, ignoreAccents: !!ignoreAccents } : null;
  }

  /** Where `q` (from `query`) is found in `text`: sorted [start, end] UTF-16 ranges, touching ones
   *  joined, or null unless every word is in it. */
  function find(q, text) {
    if (!q) return null;
    const f = fold(text, q.ignoreAccents);
    const marks = [];
    for (const term of q.terms) {
      if (!places(f, term, marks)) return null;
    }
    marks.sort((x, y) => (x[0] - y[0]) || (x[1] - y[1]));
    const joined = [];
    for (const r of marks) {
      const last = joined[joined.length - 1];
      if (last && r[0] <= last[1]) last[1] = Math.max(last[1], r[1]);
      else joined.push([r[0], r[1]]);
    }
    return joined;
  }

  /** text_find.rs `snippet`: the words around the first mark, `before` characters before it and
   *  `width` in all, on one line, "…" where cut; marks shifted onto it. */
  function snippet(text, marks, before, width) {
    text = String(text == null ? '' : text);
    const first = marks && marks.length ? marks[0][0] : 0;
    const starts = [];
    let i = 0;
    for (const c of text) { starts.push(i); i += c.length; }
    const at = lowerBound(starts, first);
    const beginChar = Math.max(0, at - before);
    const endChar = Math.min(beginChar + width, starts.length);
    const begin = beginChar < starts.length ? starts[beginChar] : text.length;
    const end = endChar < starts.length ? starts[endChar] : text.length;
    const lead = begin > 0 ? CUT : '';
    const body = text.slice(begin, end).replace(/[\n\r\t]/g, ' ');
    const out = lead + body + (end < text.length ? CUT : '');
    const shift = lead.length;
    const kept = (marks || [])
      .filter((r) => r[1] > begin && r[0] < end)
      .map((r) => [Math.max(r[0], begin) - begin + shift, Math.min(r[1], end) - begin + shift]);
    return { text: out, marks: kept };
  }

  const api = { MAX_MARKS, fold, query, find, snippet, isAccentMark };
  if (typeof module === 'object' && module && module.exports) module.exports = api;
  else root.HosTextFind = api;
})(typeof globalThis !== 'undefined' ? globalThis : this);
