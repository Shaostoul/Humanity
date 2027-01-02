/**
 * HumanityOS words, by key, from /data/i18n/{lang}.json (the ELI5 mandate,
 * docs/PRIORITIES.md TIER 3; operator 2026-10-22: English now, every other
 * language ready). The web twin of crates/humanity-core/src/i18n.rs: the same files, the same
 * keys, the same {{name}} placeholders and the same [[term]] glossary marks.
 *
 * A PAGE'S OWN WORDS ARE HERE AT ONCE (2027-01-02, docs/design/words-i18n.md section
 * 13). /shared/words/en/<page>.js, made from the page's own scripts by
 * scripts/page-words.js, sets window.HOS_I18N_EN to the few hundred words the page
 * uses; a page that loads it and this file before its own script can call i18n.t()
 * while it builds. A person who chose another language has its words here at once
 * too (2026-12-21): this file, loaded by a page's own <script>, reads the same words
 * of that language before the page's scripts run (`preload`), so a page that builds
 * with i18n.t() builds in their language. Someone reading English fetches none of
 * it. A word the list turns out to lack is never shown as a key: the whole list
 * (web/shared/i18n-en.js, every word of both apps) is read then, once (`whole`). Choosing a language later fetches it, and `languagechange` fires when it
 * arrives so a page can redraw. Any key a language lacks shows the English words; a
 * key English lacks shows the key (scripts/tests/i18n-web.test.js fails the build on
 * any key written in a page that en.json does not have).
 *
 * A TRANSLATION KNOWS ITS ENGLISH (2026-12-21, docs/design/words-i18n.md section 9).
 * A language file may hold `made_from`: for each key, the fingerprint of the English
 * its words were made from. When the English has changed since, the old translation
 * may say something no longer true, so that key shows the English until it is
 * translated again (`current`; `node scripts/i18n-translate.js status` counts them).
 *
 * THE LONGER TEXTS (the dictionary, the help, the how-tos, a Library document) live in
 * data files of their own; data/<file> in Chinese is /data/i18n/zh/<file>. A page that
 * fetched one passes it through `i18n.texts(file, english)` before drawing it: a promise
 * of the same thing in the reader's language, each line whose English has changed left in
 * English (section 10; the desktop app's twin is humanity_core::i18n_texts).
 *
 * IN HTML (a static page keeps its English in the markup, so it reads with or
 * without script; scripts/i18n-web.js --html-write keeps it equal to en.json
 * and the test fails when the two differ):
 *   <h1 data-i18n="calculator.title">Calculator</h1>
 *   <button data-i18n="calculator.clear" data-i18n-tip="calculator.clear_hint"
 *           data-tip-desc="Empties the display so you can start again.">C</button>
 *   <input data-i18n-placeholder="notes.search" placeholder="Search notes...">
 * Attributes: data-i18n (the text, glossary marks become [data-term] spans),
 * data-i18n-title, data-i18n-placeholder, data-i18n-aria-label, data-i18n-alt,
 * data-i18n-tip (the plain-language hint: data-tip-desc), data-i18n-tip-title.
 * data-i18n-vars="age=18" fills the {{age}} of the element's own words.
 *
 * IN SCRIPT:
 *   i18n.t('calculator.title')                     // "Calculator"
 *   i18n.t('market.listing_by', { name: seller })  // "Listed by {{name}}"
 *   i18n.tn('inventory.items', 3)                  // key.one / key.other, {{n}} = 3
 *   i18n.hint(button, 'calculator.clear_hint')     // the hover hint, by key
 *   i18n.fill(el, 'notes.eli5_simple')             // words with [[term]] marks as [data-term] spans
 *   i18n.html('market.contact_note')               // the same as escaped HTML, for string-built markup
 *   i18n.apply(container)                          // translate [data-i18n*] inside
 *   i18n.languages()                               // [{code, name, short}], each by its own name, "EN" for short
 *   i18n.deviceChoice()                            // the file that fits the browser's language, or null
 */
(function () {
  'use strict';

  // The shell adds this file to every page, and a page that builds with words loads it
  // itself first (web-shell.md 2.1): the second copy keeps the first, whose words are in use.
  if (typeof window !== 'undefined' && window.i18n && window.i18n.fingerprint) return;

  var STORAGE_KEY = 'humanity_language';
  var DEFAULT_LANG = 'en';

  var fallback = {};
  var strings = {};
  var currentLang = DEFAULT_LANG;
  var loaded = null; // the code of the language `strings` holds, once one is read
  var page = null; // { name, all }: this page has its own list, with every key that begins with one of `all`

  function resolve(obj, key) {
    var parts = String(key).split('.');
    var cur = obj;
    for (var i = 0; i < parts.length; i++) {
      if (cur == null || typeof cur !== 'object') return undefined;
      cur = cur[parts[i]];
    }
    return cur;
  }

  /** The fingerprint of an English string: FNV-1a (32 bits) over its UTF-8 bytes, folded
   *  to 24 bits, as six hex digits. A translation records the one of the English it was made
   *  from. Not for security: it only answers "is this still the same sentence?". The desktop
   *  app's twin is humanity_core::i18n::fingerprint; both tests read the cases in
   *  scripts/tests/fixtures/i18n-fingerprint.json. */
  function fingerprint(s) {
    var bytes = unescape(encodeURIComponent(String(s)));
    var h = 0x811c9dc5;
    for (var i = 0; i < bytes.length; i++) h = Math.imul(h ^ bytes.charCodeAt(i), 0x01000193);
    h = ((h >>> 24) ^ (h & 0xffffff)) >>> 0;
    return ('00000' + h.toString(16)).slice(-6);
  }

  /** A language file's words that still say what the English `en` says: a key whose English
   *  has changed since (its `made_from` fingerprint differs), or is gone, is left out, so the
   *  English shows. A key with no fingerprint (a person's own edit, a file that keeps none) stays. */
  function current(data, en) {
    function walk(words, english, made) {
      var out = {};
      Object.keys(words).forEach(function (k) {
        var v = words[k];
        var e = english && typeof english === 'object' ? english[k] : undefined;
        var m = made && typeof made === 'object' ? made[k] : undefined;
        if (typeof v === 'string') {
          if (typeof m !== 'string' || (typeof e === 'string' && fingerprint(e) === m)) out[k] = v;
        } else if (v && typeof v === 'object') out[k] = walk(v, e, m);
      });
      return out;
    }
    var words = {};
    Object.keys(data || {}).forEach(function (k) { if (k !== 'made_from') words[k] = data[k]; });
    return walk(words, en, data && data.made_from);
  }

  /** Every string of a data file with its place: the names on the way to it joined by `/`, and for a
   *  thing in a list its own `id` (or `file`) where it has one, its number otherwise. `each(place,
   *  text)` may return other words, which take the string's place. */
  function places(value, each, at) {
    if (!value || typeof value !== 'object') return;
    Object.keys(value).forEach(function (k) {
      var child = value[k];
      var own = Array.isArray(value) && child && typeof child === 'object' ? child.id : null;
      if (Array.isArray(value) && child && typeof child === 'object' && typeof own !== 'string') own = child.file;
      var here = (at ? at + '/' : '') + (typeof own === 'string' ? own : k);
      if (typeof child === 'string') {
        var words = each(here, child);
        if (typeof words === 'string') value[k] = words;
      } else places(child, each, here);
    });
  }

  /** A translated data file laid over the English one, in place. */
  function layJson(over, english) {
    var words = (over && over.words) || {};
    var made = (over && over.made_from) || {};
    places(english, function (at, text) {
      if (typeof words[at] !== 'string') return undefined;
      // No fingerprint: words someone wrote themselves, which always show.
      return typeof made[at] !== 'string' || made[at] === fingerprint(text) ? words[at] : undefined;
    });
    return english;
  }

  /** A document cut at its `## ` headings, never inside a code fence. */
  function sections(text) {
    var out = [''];
    var fenced = false;
    String(text).split(/\r?\n/).forEach(function (line) {
      if (/^\s*```/.test(line)) fenced = !fenced;
      if (!fenced && line.indexOf('## ') === 0) out.push('');
      out[out.length - 1] += line + '\n';
    });
    return out.map(function (s) { return s.trim(); }).filter(Boolean);
  }

  /** A translated document over the English one: the English order, each section in the translation
   *  where one was made from exactly these words (`<!-- made_from a1b2c3 Its heading -->` above it). */
  function layMarkdown(translated, english) {
    var made = {};
    String(translated).split('<!-- made_from ').slice(1).forEach(function (part) {
      var end = part.indexOf('-->');
      if (end >= 0) made[part.slice(0, end).trim().split(/\s/)[0]] = part.slice(end + 3).trim().replace(/\r\n/g, '\n');
    });
    return sections(english).map(function (s) { return made[fingerprint(s)] || s; }).join('\n\n') + '\n';
  }

  /** `laid` with `note` as a quote under its title, unless every section still shows in English.
   *  The desktop app's twin is humanity_core::i18n_texts with_note. */
  function withNote(laid, english, note) {
    return laid.trim() === sections(english).join('\n\n') ? laid : underTitle(laid, note);
  }

  /** A document with `note` as a quote under its title. */
  function underTitle(text, note) {
    var end = text.indexOf('\n');
    if (end > 0 && text.slice(0, 2) === '# ') return text.slice(0, end) + '\n\n> ' + note + '\n' + text.slice(end + 1);
    return '> ' + note + '\n\n' + text;
  }

  /** Split a marked string into text and glossary terms:
   *  "a [[relays|relay]] b" -> [{text:'a '}, {shown:'relays', term:'relay'}, {text:' b'}]. */
  function segments(marked) {
    var out = [];
    var rest = String(marked);
    for (;;) {
      var open = rest.indexOf('[[');
      if (open < 0) break;
      var close = rest.indexOf(']]', open + 2);
      if (close < 0) break;
      var inner = rest.slice(open + 2, close);
      if (open > 0) out.push({ text: rest.slice(0, open) });
      var bar = inner.indexOf('|');
      if (bar >= 0) out.push({ shown: inner.slice(0, bar), term: inner.slice(bar + 1) });
      else out.push({ shown: inner, term: inner });
      rest = rest.slice(close + 2);
    }
    if (rest) out.push({ text: rest });
    return out;
  }

  /** The words alone, glossary marks taken out. */
  function plain(marked) {
    return segments(marked).map(function (s) { return s.text !== undefined ? s.text : s.shown; }).join('');
  }

  function fillVars(str, vars) {
    if (!vars || typeof vars !== 'object') return str;
    var parts = str.split(/\{\{(\w+)\}\}/), said = '', after = '';
    // Words and names by turns: words, name, words, name, words.
    for (var i = 0; i < parts.length; i++) {
      var piece = parts[i];
      if (i % 2) {
        if (vars[piece] === undefined) { said += '{{' + piece + '}}'; after = ''; continue; }
        piece = String(vars[piece]);
        if (WIDE_FIRST.test(piece) && UNSPACED_THEN_SPACE.test(parts[i - 1])) said = said.slice(0, -1);
        else if (chinese() && SPACED_FIRST.test(piece) && UNSPACED_LAST.test(parts[i - 1])) said += ' ';
        after = piece;
      } else if (after) {
        if (WIDE_LAST.test(after) && SPACE_THEN_UNSPACED.test(piece)) piece = piece.slice(1);
        else if (chinese() && SPACED_LAST.test(after) && UNSPACED_FIRST.test(piece)) piece = ' ' + piece;
      }
      said += piece;
    }
    return said;
  }

  // WHERE A VALUE MEETS CHINESE (2026-12-22): Chinese stands without a space beside Chinese and with
  // one beside a Latin letter or a number, and a translator cannot know which the value will be. So
  // the space follows what the value turned out to be, as the desktop app's does (`fill`,
  // crates/humanity-core/src/i18n.rs, which says more; both pass fixtures/i18n-seams.json).
  // U: characters written without spaces. W: those and their full width marks. L: Latin and the like.
  var U = '\\u3040-\\u30ff\\u3400-\\u9fff\\uf900-\\ufaff\\u{20000}-\\u{3ffff}';
  var W = '[' + U + '\\u3000-\\u303f\\uff00-\\uff60]', L = '(?![' + U + '])[\\p{L}\\p{N}%]';
  var WIDE_FIRST = new RegExp('^' + W, 'u'), WIDE_LAST = new RegExp(W + '$', 'u');
  var SPACED_FIRST = new RegExp('^' + L, 'u'), SPACED_LAST = new RegExp(L + '$', 'u');
  var UNSPACED_FIRST = new RegExp('^[' + U + ']', 'u'), UNSPACED_LAST = new RegExp('[' + U + ']$', 'u');
  var SPACE_THEN_UNSPACED = new RegExp('^ [' + U + ']', 'u'), UNSPACED_THEN_SPACE = new RegExp('[' + U + '] $', 'u');
  function chinese() { return /^zh/.test(currentLang); }

  /** The marked string for a key: the language, then English, then undefined. */
  function lookup(key) {
    var val = resolve(strings, key);
    if (typeof val !== 'string') val = resolve(fallback, key);
    if (typeof val !== 'string' && whole(key)) return lookup(key);
    return typeof val === 'string' ? val : undefined;
  }

  /** What `text` says, or null: a server may answer a page where it has no such file. */
  function parsed(text) {
    try { return text ? JSON.parse(text) : null; } catch (_) { return null; }
  }

  /** A file of this site, read in step with the page: its text, or null. */
  function readNow(address) {
    try {
      var req = new XMLHttpRequest();
      req.open('GET', address, false);
      req.send();
      return req.status === 200 ? req.responseText : null;
    } catch (_) { return null; }
  }

  /** The page's list lacks `key` (or the page has none): every word of both apps takes its place, read in step
   *  with the page, once. True when it did. `?for=` names the word, for whoever looks why it was read. A key under
   *  a beginning the list has whole does not exist, and nothing is read for it. */
  function whole(key) {
    if (!page || page.all.some(function (b) { return String(key).indexOf(b) === 0; })) return false;
    page = null;
    var text = readNow('/shared/i18n-en.js' + (key ? '?for=' + encodeURIComponent(key) : ''));
    if (!text) return false;
    // The file is a script, and a page may not run text as one: its two lists are read out of it.
    text.replace(/\r/g, '').replace(/^window\.(HOS_I18N_EN|HOS_I18N_LANGUAGES) = ([\s\S]*?);$/gm, function (_all, name, json) {
      window[name] = parsed(json) || window[name];
      return '';
    });
    var english = currentLang === DEFAULT_LANG;
    fallback = window.HOS_I18N_EN || fallback;
    var own = english ? null : parsed(readNow('/data/i18n/' + currentLang + '.json'));
    strings = own ? current(own, fallback) : english ? fallback : strings;
    return true;
  }

  async function fetchJson(address) {
    try {
      var resp = await fetch(address);
      if (!resp.ok) return null;
      return await resp.json();
    } catch (_) {
      return null;
    }
  }

  /** A language's words that still say what the English says: this page's list of them, else all there are. */
  async function wordsOf(code) {
    var own = page && await fetchJson('/shared/words/' + code + '/' + page.name + '.json');
    if (own) return own;
    var all = await fetchJson('/data/i18n/' + code + '.json');
    return all && current(all, fallback);
  }

  /** Which of `codes` (the language files' codes: 'en', 'es', a future 'pt-BR')
   *  best fits `wanted` (the languages a browser or a device names, most wanted
   *  first: 'es-MX', 'zh-Hant-TW', or a Linux locale name 'es_MX.UTF-8'), as that
   *  code, or null when none fits. For each wanted language in turn: the file of
   *  exactly that tag, then of the tag with its last part taken off, and so on
   *  ('zh-hant-tw', 'zh-hant', 'zh': the Lookup of RFC 4647, section 3.4), then
   *  any file of the same language ('pt-BR' for 'pt-PT'). The desktop app's twin
   *  is humanity_core::i18n::match_language; both tests read the cases in
   *  scripts/tests/fixtures/language-match.json, so the two apps cannot disagree. */
  function matchLanguage(wanted, codes) {
    // 'es_MX.UTF-8@euro' -> 'es-mx': the encoding and the modifier say nothing about the language.
    function norm(s) { return String(s == null ? '' : s).split(/[.@]/)[0].trim().replace(/_/g, '-').toLowerCase(); }
    function primary(tag) { return tag.split('-')[0]; }
    var have = (codes || []).map(norm);
    var list = wanted || [];
    for (var i = 0; i < list.length; i++) {
      var w = norm(list[i]);
      // 'C' and 'POSIX' are a Linux machine with no language set, not a language.
      if (!w || w === 'c' || w === 'posix') continue;
      for (var tag = w; ; ) {
        var at = have.indexOf(tag);
        if (at >= 0) return codes[at];
        var cut = tag.lastIndexOf('-');
        if (cut < 0) break;
        tag = tag.slice(0, cut);
      }
      var lang = primary(w);
      for (var j = 0; j < have.length; j++) {
        if (primary(have[j]) === lang) return codes[j];
      }
    }
    return null;
  }

  function storedLanguage() {
    try { return localStorage.getItem(STORAGE_KEY) || DEFAULT_LANG; } catch (_) { return DEFAULT_LANG; }
  }

  /** Say on the page which language it is in and which way it reads. */
  function markPage() {
    var dir = (strings.meta && strings.meta.direction) || 'ltr';
    document.documentElement.setAttribute('dir', dir);
    // The file's own tag where its code is not enough: `zh-Hans` has the device draw Chinese in its
    // simplified forms, where a bare `zh` leaves it to guess (W3C, Requirements for Chinese Text Layout, 1.2).
    document.documentElement.setAttribute('lang', (strings.meta && strings.meta.tag) || currentLang);
  }

  /** The chosen language's words before the page's own scripts run: read in step with the page
   *  (a synchronous request), because the 70-odd pages that build with i18n.t() ask for their
   *  words as they load. Only for a person who chose another language, and only from the page's own
   *  <script> tag; one the shell adds loads through `load`. English stays when it cannot be read. */
  function preload(lang) {
    var own = page && parsed(readNow('/shared/words/' + lang + '/' + page.name + '.json'));
    var all = own ? null : parsed(readNow('/data/i18n/' + lang + '.json'));
    if (!own && !all) return;
    strings = own || current(all, fallback);
    currentLang = loaded = lang;
    markPage();
    // The markup holds English: translate it once it is all there.
    if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', function () { apply(document); });
    else apply(document);
  }

  // ── Translating the page ────────────────────────────────────────────

  var ATTRS = [
    ['data-i18n-title', 'title'],
    ['data-i18n-placeholder', 'placeholder'],
    ['data-i18n-aria-label', 'aria-label'],
    ['data-i18n-alt', 'alt'],
    ['data-i18n-tip', 'data-tip-desc'],
    ['data-i18n-tip-title', 'data-tip-title'],
    ['data-i18n-content', 'content']
  ];

  /** The segments of a marked string with {{name}} values put into its plain
   *  text only, so a value (a listing title, a person's name) can never be read
   *  as a glossary mark. */
  function segmentsWith(marked, vars) {
    return segments(marked).map(function (s) {
      return s.text !== undefined ? { text: fillVars(s.text, vars) } : s;
    });
  }

  function escHtml(s) {
    return String(s).replace(/[&<>"']/g, function (c) {
      return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c];
    });
  }

  /** Marked words as HTML for a page that builds with strings: every word
   *  escaped, each glossary mark a [data-term] span. */
  function markedHtml(marked, vars) {
    return segmentsWith(marked, vars).map(function (s) {
      return s.text !== undefined
        ? escHtml(s.text)
        : '<span data-term="' + escHtml(s.term) + '">' + escHtml(s.shown) + '</span>';
    }).join('');
  }

  /** Fill an element with marked words: text nodes, and a [data-term] span for
   *  each glossary mark (glossary.js turns those into the definition card).
   *  Built with text nodes only, never innerHTML, so a translation can never
   *  carry markup into the page. */
  function fillMarked(el, marked, vars) {
    var doc = el.ownerDocument || document;
    while (el.firstChild) el.removeChild(el.firstChild);
    segmentsWith(marked, vars).forEach(function (s) {
      if (s.text !== undefined) {
        el.appendChild(doc.createTextNode(s.text));
      } else {
        var span = doc.createElement('span');
        span.setAttribute('data-term', s.term);
        span.textContent = s.shown;
        el.appendChild(span);
      }
    });
  }

  function each(root, sel, fn) {
    if (!root || !root.querySelectorAll) return;
    if (root.matches && root.matches(sel)) fn(root);
    var list = root.querySelectorAll(sel);
    for (var i = 0; i < list.length; i++) fn(list[i]);
  }

  /** "age=18, of=3" as values for fillVars. */
  function varsOf(said) {
    var out = {};
    (said || '').split(',').forEach(function (one) {
      var at = one.indexOf('=');
      if (at > 0) out[one.slice(0, at).trim()] = one.slice(at + 1).trim();
    });
    return out;
  }

  /** Translate every [data-i18n*] element in `root` (the whole document when
   *  omitted). Safe to call again: it only sets what the key says. */
  function apply(root) {
    root = root || (typeof document !== 'undefined' ? document : null);
    if (!root) return;
    each(root, '[data-i18n]', function (el) {
      var m = lookup(el.getAttribute('data-i18n'));
      if (m !== undefined) fillMarked(el, m, varsOf(el.getAttribute('data-i18n-vars')));
    });
    ATTRS.forEach(function (pair) {
      each(root, '[' + pair[0] + ']', function (el) {
        var m = lookup(el.getAttribute(pair[0]));
        if (m === undefined) return;
        var target = pair[1];
        // shell.js moves a title into data-native-title so the browser shows one
        // hint, not two; follow it there.
        if (target === 'title' && el.hasAttribute('data-native-title') && !el.hasAttribute('title')) {
          target = 'data-native-title';
        }
        el.setAttribute(target, plain(m));
      });
    });
  }

  var i18n = {
    /**
     * Load a language (the page's English is already here).
     * @param {string} [lang] - Language code (e.g. 'es'), kept in this browser for every page. Without
     *   one: the language kept, and nothing is kept anew, so 'humanity_language' says that somebody chose.
     */
    async load(lang) {
      var chosen = !!lang;
      lang = lang || storedLanguage();

      if (Object.keys(fallback).length === 0) {
        var en = (typeof window !== 'undefined' && window.HOS_I18N_EN) || await fetchJson('/data/i18n/' + DEFAULT_LANG + '.json');
        if (en) fallback = en;
      }

      if (lang === DEFAULT_LANG) {
        strings = fallback;
        loaded = lang;
      } else if (lang !== loaded) {
        var data = await wordsOf(lang);
        strings = data || fallback;
        if (!data) lang = DEFAULT_LANG;
        loaded = lang;
      }

      currentLang = lang;
      if (chosen) try { localStorage.setItem(STORAGE_KEY, lang); } catch (_) { /* private window */ }

      if (typeof document !== 'undefined') {
        markPage();
        // English is already in the markup, its glossary marks as [data-term]
        // spans (scripts/i18n-web.js --html-write); another language replaces it.
        if (lang !== DEFAULT_LANG) apply(document);
        window.dispatchEvent(new CustomEvent('languagechange', { detail: { lang: lang } }));
      }
    },

    /**
     * The words for a key, glossary marks taken out. The language, then
     * English, then the key itself (never blank).
     * @param {string} key - e.g. 'nav.home'
     * @param {Object} [vars] - values for {{name}} placeholders
     */
    t(key, vars) {
      var m = lookup(key);
      if (m === undefined) return key;
      return fillVars(plain(m), vars);
    },

    /** The words for a key with their [[term]] marks kept (for fillMarked). */
    tMarked(key) {
      var m = lookup(key);
      return m === undefined ? key : m;
    },

    /** A count: key.one when n is 1, key.other otherwise, {{n}} set to n. */
    tn(key, n, vars) {
      var all = { n: n };
      if (vars) for (var k in vars) all[k] = vars[k];
      return this.t(key + (n === 1 ? '.one' : '.other'), all);
    },

    /** True when English (and so every language) has the key. */
    has(key) {
      return typeof resolve(fallback, key) === 'string' || (whole(key) && this.has(key));
    },

    /** Give an element its plain-language hover hint by key (shell.js shows
     *  data-tip-desc; the hint modes in Settings decide how). */
    hint(el, key) {
      if (!el || !el.setAttribute) return el;
      el.setAttribute('data-i18n-tip', key);
      el.setAttribute('data-tip-desc', this.t(key));
      return el;
    },

    /** Fill an element with a key's words, glossary marks as [data-term] spans. */
    fill(el, key, vars) {
      if (!el) return el;
      var m = lookup(key);
      fillMarked(el, m === undefined ? key : m, vars);
      return el;
    },

    /** A key's words as HTML, for a page that builds its markup as a string:
     *  every word escaped, each glossary mark a [data-term] span.
     *    el.innerHTML = '<div class="note">' + i18n.html('market.contact_note') + '</div>'; */
    html(key, vars) {
      var m = lookup(key);
      return markedHtml(m === undefined ? key : m, vars);
    },

    apply: apply,
    plain: plain,
    segments: segments,

    async setLanguage(lang) {
      await this.load(lang);
    },

    getLanguage() {
      return currentLang;
    },

    getStoredLanguage() {
      return storedLanguage();
    },

    /** The languages there are, each by its own name, English first:
     *  [{ code: 'en', name: 'English' }, { code: 'es', name: 'Español' }, ...].
     *  From the language files themselves (window.HOS_I18N_LANGUAGES, written by
     *  scripts/gen-i18n.js from data/i18n/*.json), never a list in code; English
     *  alone when the table did not load. The desktop app's twin is
     *  humanity_core::i18n::languages. */
    languages() {
      var list = typeof window !== 'undefined' && window.HOS_I18N_LANGUAGES;
      if (Array.isArray(list) && list.length) return list.map(function (l) { return { code: l.code, name: l.name, short: l.short || l.code.toUpperCase() }; });
      return [{ code: DEFAULT_LANG, name: (fallback.meta && fallback.meta.language) || 'English', short: (fallback.meta && fallback.meta.short) || 'EN' }];
    },

    matchLanguage: matchLanguage,
    fingerprint: fingerprint,
    current: current,
    places: places,
    layJson: layJson,
    layMarkdown: layMarkdown,
    withNote: withNote,
    sections: sections,

    /** Is there a translation of this data file in the reader's language? */
    hasText(file) {
      var list = (typeof window !== 'undefined' && window.HOS_I18N_LANGUAGES) || [];
      var row = list.filter(function (l) { return l.code === currentLang; })[0];
      return currentLang !== DEFAULT_LANG && !!(row && row.texts && row.texts.indexOf(file) >= 0);
    },

    /** A data file this page has fetched (`file` is its path under data/: its JSON, or a
     *  document's text) in the reader's language, as a promise. Asks the site for a
     *  translation only when gen-i18n.js listed one (`texts` in window.HOS_I18N_LANGUAGES),
     *  so English costs nothing and no page asks for a file that is not there. A document AI
     *  translated says so under its title, and that the English original is the one that counts;
     *  one shown in English to a reader of another language says why there (2026-12-22: the server
     *  had none of the translated documents, and the page showed the English without a word).
     *  A language's file with no `words` in it is that language's own list, not a translation of the
     *  English one (front_door/search_words.json), and stands in its place whole. */
    texts(file, english) {
      if (!english || currentLang === DEFAULT_LANG) return Promise.resolve(english);
      var doc = typeof english === 'string';
      var inEnglish = function (why) { return doc ? underTitle(english, i18n.t(why)) : english; };
      if (!this.hasText(file)) return Promise.resolve(inEnglish('library.not_translated'));
      return fetch('/data/i18n/' + currentLang + '/' + file, { cache: 'no-cache' })
        .then(function (r) { if (!r.ok) throw new Error(String(r.status)); return doc ? r.text() : r.json(); })
        .then(function (over) {
          if (!doc) return over.words ? layJson(over, english) : over;
          var laid = layMarkdown(over, english);
          return i18n.madeBy() === 'ai' ? withNote(laid, english, i18n.t('library.translated_by_ai')) : laid;
        })
        .catch(function () { return inEnglish('library.translation_not_loaded'); });
    },

    /** One of the game's tables ('items.csv') in the reader's language, as a promise of
     *  (field, English) -> words. A page whose own file repeats the table's names (data/recipes.json)
     *  asks here, so a name is translated once. The English comes back where there is no translation. */
    table(file) {
      var same = function (_field, english) { return english; };
      if (!this.hasText(file + '.json')) return Promise.resolve(same);
      return fetch('/data/i18n/' + currentLang + '/' + file + '.json', { cache: 'no-cache' })
        .then(function (r) { if (!r.ok) throw new Error(String(r.status)); return r.json(); })
        .then(function (t) { return function (field, english) { return t.words[field + '/' + english] || english; }; })
        .catch(function () { return same; });
    },

    /** What someone typed into a search, with a space between its words. Chinese and Japanese are
     *  written without any, so a search that cuts at spaces would look for the whole sentence as one
     *  word. The browser knows their words (Intl.Segmenter); where it does not, the text stays as typed. */
    spaced(text) {
      if (typeof Intl === 'undefined' || !Intl.Segmenter) return text;
      var words = new Intl.Segmenter(currentLang, { granularity: 'word' });
      return String(text).replace(/[\u3040-\u30ff\u3400-\u9fff]+/g, function (run) {
        return ' ' + Array.from(words.segment(run), function (w) { return w.segment; }).join(' ') + ' ';
      });
    },

    /** How many words a text has: the runs between spaces, and in Chinese and Japanese each
     *  character, as the app counts them (crates/humanity-core/src/text.rs word_count). */
    wordCount(text) {
      var own = /[\u3040-\u30ff\u3400-\u9fff\uf900-\ufaff]/gu;
      return String(text).split(/\s+/).filter(Boolean).reduce(function (n, word) {
        var single = word.match(own);
        if (!single) return n + 1;
        return n + single.length + (word.replace(own, ' ').match(/[\p{L}\p{N}]+/gu) || []).length;
      }, 0);
    },

    /** Who made the words now showing: the language file's `meta.made_by` ('ai'), or null. */
    madeBy() {
      return (currentLang !== DEFAULT_LANG && strings.meta && strings.meta.made_by) || null;
    },

    /** The language file that best fits the browser's languages (navigator.languages,
     *  most wanted first), as its code, or null when none fits. The first run's
     *  language step preselects it (web/chat/chat-onboarding.js). */
    deviceChoice() {
      var nav = typeof navigator !== 'undefined' ? navigator : null;
      if (!nav) return null;
      var wanted = nav.languages && nav.languages.length ? nav.languages : (nav.language ? [nav.language] : []);
      return matchLanguage(wanted, this.languages().map(function (l) { return l.code; }));
    }
  };

  // English at once: the page's own list, else every word there is (a test that loaded them, or a server without
  // the pages' lists).
  if (typeof document !== 'undefined' && document.currentScript) {
    page = window.HOS_I18N_PAGE || { name: '', all: [] };
    if (!window.HOS_I18N_EN) whole('');
    else if (!window.HOS_I18N_PAGE) page = null;
  }
  if (typeof window !== 'undefined' && window.HOS_I18N_EN) {
    fallback = window.HOS_I18N_EN;
    strings = fallback;
    var self = typeof document !== 'undefined' ? document.currentScript : null;
    if (self && !self.async && storedLanguage() !== DEFAULT_LANG) preload(storedLanguage());
  }

  if (typeof window !== 'undefined') window.i18n = i18n;
  if (typeof module !== 'undefined' && module.exports) module.exports = i18n;
})();
