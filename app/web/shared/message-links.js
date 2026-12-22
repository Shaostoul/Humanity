/**
 * The links in a chat message's words (2026-12-22, GitHub #94): which part of a message is a web
 * address, and which part is a named link: words in square brackets, then their address in round
 * ones, with or without angle brackets inside them, the way the server's own bot writes a release
 * post. Until then a named link was drawn as typed, and the address in it kept the `>)` after it,
 * so it opened a page that is not there.
 *
 * WORDS CAN HIDE AN ADDRESS, which is how a false link fools people. So a named link always shows
 * the site it opens beside its words ("Release notes (github.com)"), and words that are themselves
 * an address of another site ("[mybank.com](https://other.example)") make no named link: the
 * message stays as typed and every address in it shows as itself. Where a poster's links stay
 * plain words (docs/design/chat-access.md section 5), and in the read view, the whole address
 * stands beside the words instead.
 *
 * The desktop's twin is src/gui/widgets/msg_links.rs. Both are held to the same answers by
 * scripts/tests/fixtures/message-links-v1.json (scripts/tests/message-links-web.test.js and the
 * Rust tests in msg_links.rs).
 *
 * Loaded by /chat (before app.js) and /chat/read. window.HosMessageLinks; module.exports for node.
 */
(function () {
  'use strict';

  /** The start of a web address, then all that can belong to it: up to a space, an angle bracket or
   *  the `](` in the middle of a named link. */
  const ADDRESS = /https?:\/\/(?:(?!\]\()[^\s<>\u0000-\u001f])*/y;
  /** Marks at an address's end that are the sentence's, or the message's bold or strike, not its own. */
  const NOT_ITS_END = '.,!?;:\'"*~';
  /** An inline code span: nothing in it is a link. */
  const CODE = /`[^`\n]+`/y;
  /** What a named link's words end at or may not hold: a square bracket, a control character (a
   *  line break too), or a mark that turns the reading direction round, which could make the site
   *  beside the words read backwards. */
  const NOT_IN_WORDS = /[[\]\u0000-\u001f\u007f\u061c\u200e\u200f\u202a-\u202e\u2066-\u2069]/;

  /** How long the web address starting at `at` in `text` is, or 0 when none starts there. A closing
   *  bracket at its end belongs to it only when it was opened inside it. */
  function addressLength(text, at) {
    ADDRESS.lastIndex = at;
    const m = ADDRESS.exec(text);
    if (!m) return 0;
    const s = m[0];
    const count = { '(': 0, ')': 0, '[': 0, ']': 0 };
    for (const c of s) if (c in count) count[c]++;
    const head = s.indexOf('://') + 3; // something must follow it
    let end = s.length;
    while (end > head) {
      const c = s.charAt(end - 1);
      const opener = c === ')' ? '(' : c === ']' ? '[' : '';
      if (opener) {
        if (count[opener] >= count[c]) break;
        count[c]--;
      } else if (NOT_ITS_END.indexOf(c) === -1) break;
      end--;
    }
    return end > head ? end : 0;
  }

  /** The site a web address opens: its host, and its port when it is not the usual one
   *  ('github.com'); '' for anything that is no http or https address. A name written before the
   *  host ('https://mybank.com@other.example') is not the site. */
  function siteOf(url) {
    if (!/^https?:\/\//.test(url)) return '';
    try { return new URL(url).host; } catch (e) { return ''; }
  }

  /** Whether words may stand for a link to `site`: not when they are an address of another site. */
  function honest(words, site) {
    const whole = words.indexOf('://') !== -1;
    if (!whole && !/^\S+\.[a-z]{2,}(?:[/?#:]|$)/i.test(words)) return true;
    const bare = (host) => host.replace(/^www\./, '');
    try { return bare(new URL(whole ? words : 'https://' + words).host) === bare(site); } catch (e) { return false; }
  }

  /** The named link whose `[` is at `at` in `text`: `{words, url, site, end}`, or null. */
  function namedLinkAt(text, at) {
    if (text.charAt(at) !== '[') return null;
    let i = at + 1;
    while (i < text.length && !NOT_IN_WORDS.test(text.charAt(i))) i++;
    const words = text.slice(at + 1, i).trim();
    if (!words || text.slice(i, i + 2) !== '](') return null;
    i += 2;
    const angled = text.charAt(i) === '<';
    if (angled) i++;
    const from = i;
    let depth = 0; // an address may hold its own (brackets)
    for (; i < text.length; i++) {
      const c = text.charAt(i);
      if (c === '<' || c === '>' || c < ' ' || /\s/.test(c)) break;
      if (angled) continue;
      if (c === '(') depth++;
      else if (c === ')') { if (depth === 0) break; depth--; }
    }
    const url = text.slice(from, i);
    if (angled) { if (text.charAt(i) !== '>') return null; i++; }
    if (text.charAt(i) !== ')') return null;
    const site = siteOf(url);
    if (!site || !honest(words, site)) return null;
    return { words, url, site, end: i + 1 };
  }

  /** A message's words in order: a string for words, `{words, url, site}` for a named link and
   *  `{url}` for an address on its own. An inline code span stays words. */
  function parts(text) {
    const out = [];
    let from = 0;
    const link = (at, end, part) => {
      if (at > from) out.push(text.slice(from, at));
      out.push(part);
      from = end;
    };
    let i = 0;
    while (i < text.length) {
      const c = text.charAt(i);
      if (c === '`') {
        CODE.lastIndex = i;
        const code = CODE.exec(text);
        if (code) { i += code[0].length; continue; }
      } else if (c === '[') {
        const n = namedLinkAt(text, i);
        if (n) { link(i, n.end, { words: n.words, url: n.url, site: n.site }); i = n.end; continue; }
      } else if (c === 'h') {
        const len = addressLength(text, i);
        if (len) { link(i, i + len, { url: text.slice(i, i + len) }); i += len; continue; }
      }
      i++;
    }
    if (from < text.length) out.push(text.slice(from));
    return out;
  }

  /** A message with its named links as plain words, each with its whole address beside it: "Release
   *  notes (https://github.com/...)". For words no link is drawn in. */
  function plainWords(text) {
    return parts(String(text == null ? '' : text))
      .map((p) => (typeof p === 'string' ? p : p.words ? p.words + ' (' + p.url + ')' : p.url)).join('');
  }

  const api = { addressLength, siteOf, namedLinkAt, parts, plainWords };
  if (typeof window !== 'undefined') window.HosMessageLinks = api;
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
})();
