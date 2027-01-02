/* Library page: the web mirror of the native Library (src/gui/pages/library.rs).
   Reads the SAME data/library/index.json manifest and the SAME markdown files
   the native app loads from disk, so the two clients cannot drift. The external
   tools/services that used to share this page moved to the Tools page in v0.1063,
   part of /apps since 2026-10-20: Library is what you READ, Apps is what you GO USE. */
(function() {
  'use strict';

  var MANIFEST_URL = '/data/library/index.json';
  var DOC_BASE = '/data/library/';
  var SEARCH_URL = '/data/library/search-index.json';
  var SYLLABUS_URL = '/data/curriculum/syllabus.json';

  var manifest = null;
  var glossary = null;
  var current = null;       // {ci, di} of the open doc, or 'dictionary'
  var docCache = {};        // file -> markdown text
  var dictQuery = '';
  var dictCat = '';         // the dictionary's subject shown, or '' for all
  var tagFilter = null;     // active tag id, or null for everything
  var searchIndex = null;   // lazy: fetched on the first keystroke, never on load
  var searchLoading = false;
  var searchWords = null;   // the plain words (web/shared/plain-words.js), read with the index
  var searchQuery = '';
  var syllabus = null;      // fetched in the background at load; 10 KB gzipped
  // The Curriculum view's place in the address, /library#what-there-is-to-learn, the words a
  // person sees on it (library.rs CURRICULUM_PLACE). A view's place must never be a document's
  // slug, or the view hides the document: #curriculum hid the Accord's "Curriculum: How Humans
  // Learn" (curriculum.md) until 2026-12-20, and #overview that day hid "HumanityOS on One Page"
  // (OVERVIEW.md). scripts/tests/library-default-web.test.js opens every document by its slug.
  var CURRICULUM = 'what-there-is-to-learn';
  var curFilter = '';       // '' | written | absent | lethal | locale
  // Things (2026-12-08, docs/design/library-catalog.md): every thing the data holds, drawn by
  // web/pages/library-things.js (the twin of src/gui/pages/library/things_view.rs). Made on first use.
  var thingsView = null;
  // Which rail sections (Learn, The Accord, ...) and categories are unfolded.
  // The rail shows the PATH to the open document, plus whatever the reader
  // unfolded or folded by hand, which is remembered here (category by index,
  // section by name) and never overridden by navigation. Everything else is
  // folded, unless a tag filter is on: a filtered tree is short, and folding it
  // would hide the very matches the filter found. Folded down to that path the
  // rail fits a laptop screen, which is what lets it do without a scrollbar of
  // its own (see pinRail).
  var openCats = {};
  var openSecs = {};
  // The rail's order: A to Z (false, the default) or Suggested, the catalog's
  // own reading order (true). The rule lives in library-order.js, the twin of
  // rail_order() in src/gui/pages/library.rs. Remembered in this browser only;
  // storage can be missing or refused (a private window), and then the page
  // simply starts at A to Z.
  var LibOrder = window.hosLibraryOrder;
  var suggestedOrder = false;
  try {
    suggestedOrder = localStorage.getItem(LibOrder.ORDER_STORAGE_KEY) === 'suggested';
  } catch (e) { /* no storage: A to Z */ }
  function setSuggestedOrder(on) {
    suggestedOrder = !!on;
    try {
      localStorage.setItem(LibOrder.ORDER_STORAGE_KEY, suggestedOrder ? 'suggested' : 'az');
    } catch (e) { /* not kept, still applied for this visit */ }
    renderRail();
  }
  function currentCat() {
    return (current && typeof current === 'object' && manifest)
      ? (manifest.categories || [])[current.ci] : null;
  }
  function catIsOpen(ci) {
    if (openCats[ci] !== undefined) return openCats[ci];
    return !!tagFilter || (current && typeof current === 'object' && current.ci === +ci);
  }
  function secIsOpen(name) {
    if (openSecs[name] !== undefined) return openSecs[name];
    var cat = currentCat();
    return !!tagFilter || (!!cat && cat.section === name);
  }

  function esc(s) {
    if (!s) return '';
    return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;')
      .replace(/>/g, '&gt;').replace(/"/g, '&quot;');
  }

  function md(text) {
    if (window.hosMarkdown && window.hosMarkdown.render) return window.hosMarkdown.render(text);
    return '<pre>' + esc(text) + '</pre>';
  }

  function contentEl() { return document.getElementById('lib-content'); }
  /** Words by key from data/i18n/en.json (shell.js loads i18n; until it has, the key). */
  function libWord(key, vars) { return window.i18n && window.i18n.t ? window.i18n.t(key, vars) : key; }
  /** The same, safe inside markup; and a counted one ("3 terms"). */
  function say(key, vars) { return esc(libWord('library.' + key, vars)); }
  function sayCount(key, n) { return esc(window.i18n && window.i18n.tn ? window.i18n.tn('library.' + key, n) : String(n)); }

  /* ── One pane at a time on a phone (widgets/one_pane.rs) ──
     The list of every document, or what you opened from it. A wide screen shows both whatever this says. */
  function showPane(pane) {
    var app = document.getElementById('page-app');
    if (!app) return;
    app.setAttribute('data-pane', pane);
    document.querySelectorAll('[data-lib-pane]').forEach(function(b) {
      b.setAttribute('aria-selected', String(b.getAttribute('data-lib-pane') === pane));
    });
    pinRail();
  }

  /* Deep links: /library#the-five-adversaries opens that doc directly.
     A slug is the filename minus .md, _ -> -. /accord#<slug> is the same address
     to share (accord-app.js opens it here). Native needs no equivalent: it has
     no URLs, and its rail already navigates directly. */
  function slugOf(file) {
    return String(file).replace(/\.md$/i, '').replace(/_/g, '-').toLowerCase();
  }
  function findBySlug(slug) {
    if (!manifest || !slug) return null;
    var cats = manifest.categories || [];
    for (var ci = 0; ci < cats.length; ci++) {
      var docs = cats[ci].docs || [];
      for (var di = 0; di < docs.length; di++) {
        if (slugOf(docs[di].file) === slug) return { ci: ci, di: di };
      }
    }
    return null;
  }
  /* A fragment is either `<doc>` or `<doc>/<heading>`. The second form is what
     lets one document link into the middle of another instead of dropping the
     reader at the top of a long file to hunt. Native parses the same grammar in
     src/gui/pages/library.rs. */
  function splitFragment(frag) {
    var at = String(frag || '').indexOf('/');
    if (at < 0) return { slug: frag, anchor: null };
    return { slug: frag.slice(0, at), anchor: frag.slice(at + 1) };
  }
  /* Put `hash` in the address for a document or a view: a new step when a person
     opened it, so Back returns to what they were reading, and the same step for the first thing a
     visit shows (one Back leaves the Library) and for one a Back or Forward reached (the browser
     has already moved; a push there would cut off the steps ahead). */
  function placeInAddress(hash, wasFirst, fromHistory) {
    if (location.hash === hash) return;
    if (history.pushState && !wasFirst && !fromHistory) history.pushState(null, '', hash);
    else if (history.replaceState) history.replaceState(null, '', hash);
  }
  /* The address changed without a hashchange (pushState and replaceState fire none): say so, so the
     unfinished-software warning (web/shared/shell.js) can show itself on its own page while muted,
     and step aside again on the next document. */
  function announceDoc() {
    try { window.dispatchEvent(new Event('hos-library-doc')); } catch (e) { /* an old browser */ }
  }
  function openHashDoc() {
    // Two reserved fragments that are VIEWS rather than documents, matching
    // the native resolver, so a link can point at the map or at the words
    // without either having to become a fake .md file.
    var frag = location.hash.replace(/^#/, '');
    // Back/Forward: the browser restores the reading position itself (the
    // window is the scroller), so the view must not jump to the top after it.
    var hist = takeHistoryFlag();
    // Nothing named: a plain visit, or Back to an entry with no # (an older visit's first).
    if (!frag) { openDefault(hist); return true; }
    if (frag === CURRICULUM) { openCurriculum(hist); return true; }
    if (frag === 'dictionary') { openDictionary(hist); return true; }
    // The catalog's places, the app's grammar too: things, things/<list>, thing/<list>/<id>.
    if (/^things(\/|$)/.test(frag) || /^thing\//.test(frag)) { openThings(frag, hist); return true; }
    var parts = splitFragment(location.hash.replace(/^#/, ''));
    var hit = findBySlug(parts.slug);
    if (hit) openDoc(hit.ci, hit.di, true, parts.anchor, hist);
    return !!hit;
  }

  /* ── Tags ──
     Tags cross-cut the categories: a document sits in exactly one category but
     carries as many tags as apply, which is the only way to ask for "everything
     safety-critical" across shelves. Vocabulary comes from data/library/tags.json
     via the manifest, so web and native filter on identical ids. */

  function docHasTag(doc, tag) {
    if (!tag) return true;
    var tags = doc.tags || [];
    for (var i = 0; i < tags.length; i++) if (tags[i] === tag) return true;
    return false;
  }

  /** Human label for a tag id, falling back to the id so an unregistered tag is
      visible rather than silently dropped. */
  function tagLabel(id) {
    var groups = (manifest && manifest.tags) || [];
    for (var g = 0; g < groups.length; g++) {
      var ts = groups[g].tags || [];
      for (var i = 0; i < ts.length; i++) if (ts[i].id === id) return ts[i].label || id;
    }
    return id;
  }

  /* The filters wait behind one button (2027-01-01: twenty of them stood between a newcomer and the first
     book). Choosing one closes them again, and the button and the
     list say which is on. The
     app's twin: src/gui/pages/library/front.rs `filters`. */
  var filtersOpen = false;
  function setTagFilter(tag) {
    tagFilter = (tagFilter === tag) ? null : tag;   // clicking the active chip clears it
    filtersOpen = false;
    renderTagBar();
    renderRail();
  }

  function renderTagBar() {
    var bar = document.getElementById('lib-tags'), button = document.getElementById('lib-filter');
    if (!bar || !button) return;
    var groups = (manifest && manifest.tags) || [];
    button.hidden = !groups.length;
    bar.hidden = !groups.length || !filtersOpen;
    button.setAttribute('aria-expanded', String(!bar.hidden));
    button.onclick = function() { filtersOpen = !filtersOpen; renderTagBar(); };
    button.textContent = tagFilter ? libWord('library.filter_on', { tag: tagLabel(tagFilter) }) : libWord('library.filter');
    button.classList.toggle('active', !!tagFilter);
    if (bar.hidden) return;

    var html = groups.map(function(g) {
      var chips = (g.tags || []).map(function(t) {
        var on = tagFilter === t.id;
        return '<button class="lib-tag' + (on ? ' active' : '') + '" data-tag="' +
          esc(t.id) + '" aria-pressed="' + (on ? 'true' : 'false') + '" data-i18n-tip="library.tag_hint" data-tip-desc="' + say('tag_hint') + '">' +
          esc(t.label || t.id) + '</button>';
      }).join('');
      if (!chips) return '';
      return '<div class="lib-tag-group"><span class="lib-tag-label">' +
        esc(g.label || '') + '</span>' + chips + '</div>';
    }).join('');

    bar.innerHTML = html;

    bar.querySelectorAll('[data-tag]').forEach(function(b) {
      b.addEventListener('click', function() { setTagFilter(b.getAttribute('data-tag')); });
    });
  }

  /* ── Document search ──
     The index carries full text so a result can show a real snippet instead of
     just a title, which costs about 800 KB. So it is LAZY: nothing is fetched
     until the first keystroke, and nobody who only browses ever pays for it. */

  function loadSearchIndex(then) {
    if (searchIndex || searchLoading) { if (searchIndex) then(); return; }
    searchLoading = true;
    renderResults();   // show the loading note
    var get = function(url) {
      return fetch(url, { cache: 'no-cache' }).then(function(r) { if (!r.ok) throw new Error('HTTP ' + r.status); return r; });
    };
    var i18 = window.i18n || {};
    Promise.all([
      get(SEARCH_URL).then(function(r) { return r.json(); }).then(function(j) { return inLanguage(j.docs || []); }),
      HosPlainWords.load({
        json: function(url) {
          return get(url).then(function(r) { return r.json(); }).then(function(j) { return i18.texts ? i18.texts(url.replace('/data/', ''), j) : j; });
        },
        text: function(url) { return get(url).then(function(r) { return r.text(); }); },
        table: i18.table ? function(file) { return i18.table(file); } : null,
        spaced: i18.spaced ? function(q) { return i18.spaced(q); } : null
      }).catch(function(err) { console.error('library: the plain words failed to load', err); return null; })
    ])
      .then(function(got) { searchIndex = got[0]; searchWords = got[1] || HosPlainWords.read(null); searchLoading = false; then(); })
      .catch(function(err) {
        console.error('library: search index failed to load', err);
        searchIndex = []; searchWords = HosPlainWords.read(null); searchLoading = false; then();
      });
  }

  /** The index in the reader's language: a document that is translated is searched in its
      translation first, then in its English; every document by its title and its tags' words. */
  function inLanguage(docs) {
    if (!window.i18n || !i18n.texts || i18n.getLanguage() === 'en') return docs;
    var tagWords = {};
    ((manifest && manifest.tags) || []).forEach(function(g) { g.tags.forEach(function(x) { tagWords[x.id] = x.label; }); });
    return Promise.all(docs.map(function(d) {
      var at = findBySlug(d.slug);
      var doc = at && manifest.categories[at.ci].docs[at.di];
      if (doc) d.title = doc.title;
      d.tags = (d.tags || []).concat((d.tags || []).map(function(x) { return tagWords[x] || x; }));
      var file = doc && 'library/' + doc.file;
      if (!file || !i18n.hasText(file)) return d;
      return fetch('/data/' + file, { cache: 'no-cache' })
        .then(function(r) { return r.ok ? r.text() : ''; })
        .then(function(md) { return i18n.texts(file, md); })
        .then(function(md) {
          d.headings = i18n.sections(md).map(function(s) { return s.split('\n')[0]; }).filter(function(h) { return h.indexOf('#') === 0; })
            .map(function(h) { return h.replace(/^#+ /, ''); }).concat(d.headings);
          d.text = md.replace(/\]\([^)]*\)/g, '').replace(/[#*_>`|[\]]+/g, ' ').replace(/\s+/g, ' ') + ' ' + d.text;
          return d;
        })
        .catch(function() { return d; });
    }));
  }

  /** The documents that answer what was typed, in plain words (web/shared/plain-words.js), the best
      first, each with the passage that answers the most of it. */
  function searchDocs(q) {
    var groups = HosPlainWords.groupsOf(q, searchWords);
    return (searchIndex || []).map(function(d) { return { doc: d, score: HosPlainWords.rank(d, groups) }; })
      .filter(function(hit) { return hit.score > 0; })
      .sort(function(a, b) { return b.score - a.score; }).slice(0, 25)
      .map(function(hit) {
        var at = passageOf(hit.doc, groups);
        return { doc: hit.doc, score: hit.score, snippet: snippetFor(at.text, groups), where: at.heading };
      });
  }

  /** The section of `d` that answers the most of `groups`: its heading ('' above the first) and text. */
  function passageOf(d, groups) {
    var low = d.text.toLowerCase();
    var cuts = [{ at: 0, heading: '' }];
    d.headings.forEach(function(h) {
      var from = cuts[cuts.length - 1].at;
      var name = h.toLowerCase();
      // The index keeps each heading's # marks; a translation's text has lost them.
      var at = low.indexOf('# ' + name, from);
      if (at < 0) at = low.indexOf(name, from);
      if (at >= 0) cuts.push({ at: at, heading: h });
    });
    var texts = cuts.map(function(c, i) { return d.text.slice(c.at, i + 1 < cuts.length ? cuts[i + 1].at : undefined); });
    var best = HosPlainWords.bestPassage(texts, groups);
    best = Math.max(best, 0);
    return { heading: cuts[best].heading, text: texts[best].replace(/^#+ /, '') };
  }

  /** A passage as a person reads it: the index keeps the document's markup, which a result would show as
      signs ("**Before you fight one**", BUG-739). A link leaves its words, a table's bars a gap. */
  function plainPassage(text) {
    return text
      .replace(/<!--.*?-->/g, ' ')
      .replace(/!?\[([^\]]*)\]\([^)]*\)/g, '$1')
      .replace(/\|[\s|:-]*/g, ' ')
      .replace(/(^|\s)(#{1,6}|>) /g, '$1')
      .replace(/`|__/g, '')
      .replace(/\*+(\S)/g, '$1').replace(/(\S)\*+/g, '$1')
      .replace(/\s+/g, ' ').trim();
  }

  /** A few words of `text` round the first place that has one of the words looked for, each marked. */
  function snippetFor(text, groups) {
    text = plainPassage(text);
    var low = HosPlainWords.plain(text);
    var at = -1, marked = [];
    groups.forEach(function(g) {
      g.forEach(function(w) {
        var here = HosPlainWords.wordAt(low, w);
        if (here < 0) return;
        marked.push(w.trim());
        if (at < 0 || here < at) at = here;
      });
    });
    if (at < 0) return esc(text.slice(0, 160)) + '...';
    var start = Math.max(0, at - 70);
    var raw = (start > 0 ? '...' : '') + text.slice(start, at + 110) + '...';
    // Escape every non-alphanumeric so a term like "C++" or "3.5" cannot become
    // a regex. Broad on purpose: over-escaping is harmless, under-escaping throws.
    var words = marked.sort(function(a, b) { return b.length - a.length; }).map(function(w) { return w.replace(/[^a-z0-9 ]/gi, function(c) { return '\\' + c; }); });
    // Looked for without accents, shown with them. Every piece is escaped, and the one tag is ours,
    // so a document containing markup cannot inject anything.
    var out = '', from = 0;
    HosPlainWords.plain(raw).replace(new RegExp(words.join('|'), 'g'), function(word, i) {
      out += esc(raw.slice(from, i)) + '<mark>' + esc(raw.slice(i, i + word.length)) + '</mark>';
      from = i + word.length;
    });
    return out + esc(raw.slice(from));
  }

  function renderResults() {
    var box = document.getElementById('lib-results');
    var tree = document.getElementById('lib-rail');
    if (!box) return;
    if (!searchQuery) {
      box.hidden = true; box.innerHTML = '';
      if (tree) tree.hidden = false;
      return;
    }
    box.hidden = false;
    if (tree) tree.hidden = true;   // results replace the tree while searching

    if (searchLoading) {
      box.innerHTML = '<div class="lib-search-note">' + esc(libWord('library.loading_index')) + '</div>';
      return;
    }
    var hits = searchDocs(searchQuery);
    if (!hits.length) {
      box.innerHTML = '<div class="lib-search-note">' + esc(libWord('library.nothing_matches', { words: searchQuery })) + '</div>';
      return;
    }
    box.innerHTML = '<div class="lib-search-note">' + (hits.length === 25 ? esc(libWord('library.results_first', { n: 25 })) : sayCount('results', hits.length)) + '</div>' +
      hits.map(function(h) {
        // The index already knew which section the match was in and could only
        // open the document at the top, which on the Constitution is not an
        // answer. Carry the heading's anchor through the click.
        // A match under the document's own title is a match at the top, so
        // carry no anchor rather than a redundant one that would put
        // #storing-water-safely/storing-water-safely in the address bar.
        var anchor = (h.where && h.where !== h.doc.title
                      && window.hosMarkdown && window.hosMarkdown.headingSlug)
          ? window.hosMarkdown.headingSlug(h.where) : '';
        return '<button class="lib-result" data-slug="' + esc(h.doc.slug) + '"' +
            (anchor ? ' data-anchor="' + esc(anchor) + '"' : '') + ' data-i18n-tip="library.result_hint" data-tip-desc="' + say('result_hint') + '">' +
          '<div class="lib-result-title">' + esc(h.doc.title) +
            (h.where && h.where !== h.doc.title
              ? ' <span class="lib-result-where">&rsaquo; ' + esc(h.where) + '</span>' : '') +
          '</div>' +
          '<div class="lib-result-snip">' + h.snippet + '</div>' +
        '</button>';
      }).join('');

    box.querySelectorAll('[data-slug]').forEach(function(b) {
      b.addEventListener('click', function() {
        var hit = findBySlug(b.getAttribute('data-slug'));
        if (hit) openDoc(hit.ci, hit.di, true, b.getAttribute('data-anchor') || null);
      });
    });
  }

  /* ── Keyboard ──
     A library you can only use with a mouse is a library you use slowly. The
     shortcuts are the ones every search surface has, so nobody has to learn
     them: "/" to search, Escape to get out, arrows through the results, Enter
     to open. Native carries the same two in src/gui/pages/library.rs. */

  var resultCursor = -1;   // which result is highlighted, -1 for none

  function moveResultCursor(delta) {
    var box = document.getElementById('lib-results');
    if (!box || box.hidden) return false;
    var items = box.querySelectorAll('[data-slug]');
    if (!items.length) return false;
    resultCursor += delta;
    if (resultCursor < 0) resultCursor = items.length - 1;
    if (resultCursor >= items.length) resultCursor = 0;
    items.forEach(function(el, i) { el.classList.toggle('lib-result-on', i === resultCursor); });
    items[resultCursor].scrollIntoView({ block: 'nearest' });
    return true;
  }

  function openHighlightedResult() {
    var box = document.getElementById('lib-results');
    if (!box || box.hidden) return false;
    var items = box.querySelectorAll('[data-slug]');
    // Enter with nothing highlighted opens the top hit, which is what a reader
    // who typed a query and hit Enter almost always meant.
    var pick = items[resultCursor >= 0 ? resultCursor : 0];
    if (!pick) return false;
    pick.click();
    return true;
  }

  function wireSearch() {
    var input = document.getElementById('lib-search');
    if (!input) return;
    input.addEventListener('input', function() {
      searchQuery = input.value.trim();
      resultCursor = -1;
      if (!searchQuery) { renderResults(); return; }
      loadSearchIndex(renderResults);
      if (searchIndex) renderResults();
    });
    input.addEventListener('keydown', function(ev) {
      if (ev.key === 'Escape') {
        input.value = ''; searchQuery = ''; resultCursor = -1; renderResults(); input.blur();
      } else if (ev.key === 'ArrowDown') {
        if (moveResultCursor(1)) ev.preventDefault();
      } else if (ev.key === 'ArrowUp') {
        if (moveResultCursor(-1)) ev.preventDefault();
      } else if (ev.key === 'Enter') {
        if (openHighlightedResult()) ev.preventDefault();
      }
    });

    document.addEventListener('keydown', function(ev) {
      // Never steal a key from somebody typing, and never from a shortcut that
      // already means something to the browser.
      var t = ev.target;
      var typing = t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.isContentEditable);
      if (typing || ev.ctrlKey || ev.metaKey || ev.altKey) return;
      if (ev.key === '/') { ev.preventDefault(); input.focus(); input.select(); }
    });

    // ?q= (2026-11-02): the front door's "Search the whole Library for ..." hands its words here
    // (docs/design/front-door.md, section 5), and the search runs as though they had been typed,
    // over the full text the front door never fetches. At most 200 characters are taken.
    var handed = handedQuery(location.search);
    if (handed) {
      input.value = handed;
      searchQuery = handed;
      loadSearchIndex(renderResults);
      if (searchIndex) renderResults();
    }
  }

  /** The words in an address's ?q=, trimmed, or '' when there are none. */
  function handedQuery(search) {
    var m = /[?&]q=([^&#]*)/.exec(String(search || ''));
    if (!m) return '';
    var words = '';
    try { words = decodeURIComponent(m[1].replace(/\+/g, ' ')); } catch (e) { words = ''; }
    return words.trim().slice(0, 200);
  }

  /* ── Left rail: nested category tree, mirroring the native collapsing headers ── */
  function renderRail() {
    var rail = document.getElementById('lib-rail');
    if (!rail) return;

    if (!manifest) {
      rail.innerHTML = '<div class="lib-empty">' + esc(libWord('common.loading')) + '</div>';
      return;
    }
    var cats = manifest.categories || [];
    if (!cats.length) {
      rail.innerHTML = '<div class="lib-empty">' + esc(libWord('library.none_found')) + '</div>';
      return;
    }

    // Three tiers: section > category > document. Group the categories by the
    // section the manifest assigned, in the manifest's declared order, so web
    // and native present the same shape; within each section, shelves and
    // documents come A to Z or in the suggested order (library-order.js).
    var html = '';
    var shown = 0;
    LibOrder.railOrder(manifest, suggestedOrder).forEach(function(group, si) {
      var sectionName = group.section;
      if (!group.cats.length) return;

      // Only draw the section header once we know it has a visible document
      // under it, which an active tag filter can easily make false.
      var sectionHtml = '';
      var sectionShown = 0;
      group.cats.forEach(function(x) {
        var r = renderCategory(cats[x.ci], x.ci, x.dis);
        sectionHtml += r.html;
        sectionShown += r.count;
      });
      if (!sectionShown) return;
      shown += sectionShown;
      if (sectionName) {
        var secOpen = secIsOpen(sectionName);
        html += '<div class="lib-section" role="button" tabindex="0" data-sec="' + si + '"' +
            ' data-sec-name="' + esc(sectionName) + '" aria-expanded="' + secOpen + '"' +
            ' aria-controls="lib-sec-' + si + '" data-i18n-tip="library.shelf_hint" data-tip-desc="' + say('shelf_hint') + '">' +
            '<span class="lib-cat-arrow' + (secOpen ? '' : ' collapsed') + '" id="lib-sec-arrow-' + si + '">&#9660;</span>' +
            '<span>' + esc(sectionName) + '</span>' +
          '</div>' +
          '<div class="lib-sec-body" id="lib-sec-' + si + '"' + (secOpen ? '' : ' style="display:none"') + '>' +
            sectionHtml +
          '</div>';
      } else {
        html += sectionHtml;   // an older manifest with no sections: nothing to fold
      }
    });

    // Returns its own markup and count rather than mutating the outer state,
    // so the section pass above can decide whether a section has anything
    // visible in it BEFORE drawing that section's header.
    function renderCategory(cat, ci, dis) {
      var docs = cat.docs || [];
      // Keep each doc's real index so openDoc(ci, di) still addresses the
      // unfiltered manifest; neither sorting nor filtering renumbers anything.
      var visible = dis.map(function(di) { return { d: docs[di], di: di }; })
                       .filter(function(x) { return docHasTag(x.d, tagFilter); });
      if (!visible.length) return { html: '', count: 0 };
      var open = catIsOpen(ci);
      return {
        count: visible.length,
        html: '<div class="lib-cat">' +
          '<div class="lib-cat-head" role="button" tabindex="0" data-cat="' + ci + '"' +
            ' aria-expanded="' + open + '" aria-controls="lib-docs-' + ci + '" data-i18n-tip="library.shelf_hint" data-tip-desc="' + say('shelf_hint') + '">' +
            '<span class="lib-cat-arrow' + (open ? '' : ' collapsed') + '" id="lib-arrow-' + ci + '">&#9660;</span>' +
            '<span>' + esc(cat.name) + '</span>' +
          '</div>' +
          '<div class="lib-cat-docs" id="lib-docs-' + ci + '"' + (open ? '' : ' style="display:none"') + '>' +
            visible.map(function(x) {
              var active = current && current.ci === ci && current.di === x.di;
              return '<button class="lib-doc' + (active ? ' active" aria-current="page' : '') +
                '" data-ci="' + ci + '" data-di="' + x.di + '" data-i18n-tip="library.doc_hint" data-tip-desc="' + say('doc_hint') + '">' + esc(x.d.title) + '</button>';
            }).join('') +
          '</div>' +
        '</div>',
      };
    }
    if (!shown && tagFilter) {
      html += '<div class="lib-empty">' + say('tag_none') + '</div>';
    }

    html += '<div class="lib-special">' +
      '<button class="lib-doc' + (current === 'dictionary' ? ' active" aria-current="page' : '') +
      '" data-dict="1" data-i18n-tip="library.dictionary_hint" data-tip-desc="' + say('dictionary_hint') + '">' + say('dictionary') + '</button>' +
      '<button class="lib-doc' + (current === 'things' ? ' active" aria-current="page' : '') +
      '" data-things="1" data-i18n-tip="library.things_hint" data-tip-desc="' + say('things_hint') + '">' + say('things') + '</button>' +
      '<button class="lib-doc' + (current === CURRICULUM ? ' active" aria-current="page' : '') +
      '" data-curriculum="1" data-i18n-tip="library.curriculum_hint" data-tip-desc="' + say('curriculum_hint') + '">' + say('curriculum') + '</button>' +
    '</div>';

    // The order choice sits at the top of the tree, so it goes wherever the tree
    // goes: search results replace both and keep their relevance order. Mirrors
    // the two chips at the top of the native rail.
    var orderChip = function(value, label, note) {
      var on = (value === 'suggested') === suggestedOrder;
      return '<button type="button" class="lib-tag' + (on ? ' active' : '') + '" data-order="' + value +
        '" aria-pressed="' + on + '" data-tip-desc="' + esc(note) + '">' + label + '</button>';
    };
    html = '<div class="lib-order" role="group" aria-label="' + say('order') + '">' +
        '<span class="lib-tag-label">' + say('order') + '</span>' +
        orderChip('az', say('order_az'), LibOrder.ORDER_TIP_AZ) +
        orderChip('suggested', say('order_suggested'), LibOrder.ORDER_TIP_SUGGESTED) +
      '</div>' + html;

    // With a tag filter on, say so INSIDE the rail: the rail is sticky, the tag
    // bar scrolls away with the page, and a filtered tree with no sign of the
    // filter reads as missing documents.
    if (tagFilter) {
      var only = say('showing_only', { tag: '\n' }).split('\n');
      html = '<div class="lib-filter-note">' + only[0] + '<b>' + esc(tagLabel(tagFilter)) + '</b>' + (only[1] || '') +
        ' <button type="button" class="lib-filter-clear" data-clear-filter="1" data-i18n-tip="library.clear_filter_hint" data-tip-desc="' + say('clear_filter_hint') + '">' + say('show_all') + '</button></div>' + html;
    }
    // Rebuilding the rail destroys the button that was just pressed, which drops
    // keyboard focus to the page. If focus was in the rail, put it back on the
    // open entry so the next Tab continues from there.
    var railHadFocus = rail.contains(document.activeElement);
    // An order chip keeps the focus itself, so a keyboard reader can flip back.
    var focusOrder = railHadFocus && document.activeElement.getAttribute
      ? document.activeElement.getAttribute('data-order') : null;
    rail.innerHTML = html;
    rail.querySelectorAll('[data-order]').forEach(function(b) {
      b.addEventListener('click', function() {
        var want = b.getAttribute('data-order') === 'suggested';
        if (want !== suggestedOrder) setSuggestedOrder(want);
      });
    });
    var clearBtn = rail.querySelector('[data-clear-filter]');
    if (clearBtn) clearBtn.addEventListener('click', function() { tagFilter = null; renderTagBar(); renderRail(); });

    // One fold/unfold for both levels. The choice is remembered, so the next
    // rail rebuild (every document opened rebuilds it) keeps it.
    function wireFold(h, box, arrow, isOpen, remember) {
      var toggle = function() {
        if (!box) return;
        var open = !isOpen();
        remember(open);
        box.style.display = open ? '' : 'none';
        h.setAttribute('aria-expanded', String(open));
        if (arrow) arrow.classList.toggle('collapsed', !open);
        pinRail();   // the rail changed height; keep its pinned edge in range
      };
      h.addEventListener('click', toggle);
      h.addEventListener('keydown', function(ev) {
        if (ev.key === 'Enter' || ev.key === ' ') { ev.preventDefault(); toggle(); }
      });
    }
    rail.querySelectorAll('[data-cat]').forEach(function(h) {
      var ci = h.getAttribute('data-cat');
      wireFold(h, document.getElementById('lib-docs-' + ci), document.getElementById('lib-arrow-' + ci),
        function() { return catIsOpen(ci); }, function(v) { openCats[ci] = v; });
    });
    rail.querySelectorAll('[data-sec]').forEach(function(h) {
      var si = h.getAttribute('data-sec');
      var name = h.getAttribute('data-sec-name');
      wireFold(h, document.getElementById('lib-sec-' + si), document.getElementById('lib-sec-arrow-' + si),
        function() { return secIsOpen(name); }, function(v) { openSecs[name] = v; });
    });
    rail.querySelectorAll('[data-ci]').forEach(function(b) {
      b.addEventListener('click', function() {
        openDoc(+b.getAttribute('data-ci'), +b.getAttribute('data-di'), true);
      });
    });
    var dictBtn = rail.querySelector('[data-dict]');
    if (dictBtn) dictBtn.addEventListener('click', function() { openDictionary(); });
    var curBtn = rail.querySelector('[data-curriculum]');
    if (curBtn) curBtn.addEventListener('click', function() { openCurriculum(); });
    var thingsBtn = rail.querySelector('[data-things]');
    if (thingsBtn) thingsBtn.addEventListener('click', function() { openThings('things'); });
    if (railHadFocus) {
      var focusTo = focusOrder
        ? rail.querySelector('[data-order="' + focusOrder + '"]')
        : rail.querySelector('.lib-doc.active');
      if (focusTo) focusTo.focus({ preventScroll: true });
    }
    pinRail();
    keepActiveInView();
  }

  /* ── The rail travels with the page ──
     The rail has no scrollbar of its own (see the .lib-rail comment in
     library.html). It is position:sticky, and this moves its `top`:

       - A rail that fits the window pins under the top bar and stays there.
       - A taller rail moves WITH the page as you scroll, until its bottom edge
         reaches the bottom of the window (scrolling down) or its top edge
         reaches the top bar (scrolling up), and pins there. So reading down a
         long document carries the lower half of the tree into view, and a
         little scroll back up brings the upper half, without ever scrolling
         the rail by itself.

     railPin is the `top` the rail is pinned at, between maxTop (the top bar)
     and minTop (negative: the rail's bottom sitting on the window's bottom).
     Sticky positioning never lifts the rail above its place in the page, so at
     the top of the page the rail sits in the flow whatever railPin says. */
  var railPin = null;
  var railLastY = 0;

  function bottomGap() {
    return parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--lib-bottom')) || 16;
  }

  /** The range railPin may take for the rail's current height. */
  function railBounds(wrap) {
    var maxTop = stickyTop();
    var minTop = Math.min(maxTop, window.innerHeight - bottomGap() - wrap.offsetHeight);
    return { min: minTop, max: maxTop };
  }

  function clampPin(v, b) { return Math.max(b.min, Math.min(b.max, v)); }

  /** Called on every page scroll, and with no scroll delta whenever the rail's
      height or the window's size may have changed, to re-clamp the pin. */
  function pinRail() {
    var wrap = document.getElementById('lib-rail-wrap');
    var y = window.scrollY;
    var d = y - railLastY;
    railLastY = y;
    if (!wrap) return;
    // Narrow screens stack the rail above the reader (position:static), where
    // there is nothing to pin.
    if (getComputedStyle(wrap).position !== 'sticky') {
      if (wrap.style.top) wrap.style.top = '';
      railPin = null;
      return;
    }
    var b = railBounds(wrap);
    if (railPin === null) railPin = b.max;
    railPin = clampPin(railPin - d, b);
    wrap.style.top = Math.round(railPin) + 'px';
  }

  /**
   * Bring the open document's rail entry into view, if the pin can do it
   * without moving the page.
   *
   * A deep link such as /library#staff-tubes opened the right document with its
   * entry off screen, so the reader could not see where they were (operator,
   * 2026-09-25). Folding the other categories keeps most entries on screen to
   * begin with. When the rail is still taller than the window, sliding the pin
   * brings the entry into view. That cannot lift the rail above its place in
   * the page, so at the very top of the page a low entry waits for the first
   * scroll. Only moves when the entry is out of view, so a click in the rail
   * never jumps.
   */
  function keepActiveInView() {
    var wrap = document.getElementById('lib-rail-wrap');
    var rail = document.getElementById('lib-rail');
    var active = rail && rail.querySelector('.lib-doc.active');
    if (!wrap || !active || active.offsetParent === null) return;
    if (getComputedStyle(wrap).position !== 'sticky') return;
    var b = railBounds(wrap);
    if (b.min >= b.max) return;   // the whole rail fits: the entry is on screen
    var a = active.getBoundingClientRect();
    var top = b.max;
    var bottom = window.innerHeight - bottomGap();
    if (a.top >= top && a.bottom <= bottom) return;
    // Slide the rail so the entry sits a third of the way down the window.
    var shift = (top + (bottom - top) / 3) - a.top;
    railPin = clampPin(wrap.getBoundingClientRect().top + shift, b);
    wrap.style.top = Math.round(railPin) + 'px';
  }

  /** The fixed top bar's bottom edge, which the sticky rail and jumps stop at. */
  function stickyTop() {
    return parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--lib-top')) || 64;
  }

  /**
   * Keep the sticky rail clear of the fixed top bar and footer. The top bar can
   * wrap to two rows and the footer can be collapsed, so their heights are read
   * live instead of guessed, and written to --lib-top / --lib-bottom.
   */
  function syncOffsets() {
    var root = document.documentElement.style;
    var nav = document.querySelector('.hub-nav');
    var sep = document.querySelector('.nav-separator');
    var top = 16;
    if (nav) top = Math.max(top, nav.getBoundingClientRect().bottom + 12);
    if (sep) top = Math.max(top, sep.getBoundingClientRect().bottom + 12);
    var bottom = 16;
    var footer = document.querySelector('.site-footer');
    if (footer && !footer.classList.contains('collapsed')) {
      var fr = footer.getBoundingClientRect();
      if (fr.top < window.innerHeight) bottom += window.innerHeight - fr.top;
    }
    root.setProperty('--lib-top', Math.round(top) + 'px');
    root.setProperty('--lib-bottom', Math.round(bottom) + 'px');
    pinRail();   // the pin's range depends on both offsets and the window height
  }

  /**
   * Bring the reader's top edge into view when a new document or view opens.
   * The page is the scroller now, so this moves the window, and only if the
   * reader starts above the top bar (the reader had scrolled down the previous
   * document); on first arrival it is already on screen and nothing moves.
   */
  function readerToTop(el) {
    var top = stickyTop();
    var r = el.getBoundingClientRect();
    if (r.top < top) window.scrollTo(0, window.scrollY + r.top - top);
  }

  /* ── Reader ── */
  /** The open document's own tags, after the words that say what they are for (2027-01-02), clickable
      so a reader who likes this doc can find its siblings in one tap. Mirrors the native doc pane. */
  function docTagsHtml(doc) {
    var tags = doc.tags || [];
    if (!tags.length || !((manifest && manifest.tags) || []).length) return '';
    return '<div class="lib-doc-tags"><span class="lib-small">' + say('more_like') + '</span>' + tags.map(function(id) {
      var on = tagFilter === id;
      return '<button class="lib-tag' + (on ? ' active' : '') + '" data-doctag="' +
        esc(id) + '" aria-pressed="' + (on ? 'true' : 'false') + '" data-i18n-tip="library.more_like_hint" data-tip-desc="' + say('more_like_hint') + '">' +
        esc(tagLabel(id)) + '</button>';
    }).join('') + '</div>';
  }

  function bindDocTags(el) {
    el.querySelectorAll('[data-doctag]').forEach(function(b) {
      // On a phone the list they shorten is the other pane: show it, or a press does nothing one can see.
      b.addEventListener('click', function() { setTagFilter(b.getAttribute('data-doctag')); showPane('list'); window.scrollTo(0, 0); });
    });
  }

  /**
   * @param reveal true when the reader ASKED for this document (a deep link, or
   *   a tap in the rail): a phone goes to the Reading pane.
   */
  /* ── Contents ──
     A document the length of the Constitution or SELF-HOSTING had exactly one
     way in: scroll. The outline is a <details> so it costs a reader who does not
     want it one line, and the browser remembers nothing, which is deliberate:
     it reopens closed on each document rather than carrying a decision made
     about a different file. Below three headings there is no outline to draw. */
  function tocHtml(text) {
    var hs = (window.hosMarkdown && window.hosMarkdown.headings)
      ? window.hosMarkdown.headings(text) : [];
    if (hs.length < 3) return '';
    return '<details class="lib-toc"><summary data-i18n-tip="library.contents_hint" data-tip-desc="' + say('contents_hint') + '">' + say('contents', { count: hs.length }) + '</summary>' +
      hs.map(function(h) {
        return '<a class="lib-toc-h' + h.level + '" href="#" data-anchor="' + esc(h.slug) + '" data-i18n-tip="library.section_hint" data-tip-desc="' + say('section_hint') + '">' +
          esc(h.text) + '</a>';
      }).join('') + '</details>';
  }

  /** Put a rendered document on screen, wire its outline, and jump to `anchor`
      if one was asked for. Shared by the cached and the fetched path so the two
      cannot drift. */
  /** What this document is FOR, from the syllabus: which real-life topic it
      teaches. A guide on a shelf does not say which question it answers; the
      curriculum does, and this is where the two meet. Silent until the
      syllabus has been fetched, which happens when the Curriculum view is
      opened, so a reader who never looks at the map pays nothing. */
  function teachesHtml(doc) {
    if (!syllabus || !doc) return '';
    var slug = slugOf(doc.file);
    var hits = (syllabus.topics || []).filter(function(t) {
      return (t.reading || []).indexOf(slug) >= 0;
    });
    if (!hits.length) return '';
    return '<div class="cur-teaches"><span class="cur-teaches-label">' + say('teaches') + '</span>' +
      hits.map(function(t) {
        var subj = (syllabus.subjects || []).filter(function(s) { return s.id === t.subject; })[0];
        return esc(libWord('library.topic_in', { topic: t.title, subject: subj ? subj.title : t.subject })) +
          (t.hazard === 'lethal'
            ? '<span class="cur-lethal">&#9888; ' + say('lethal') + '</span>' : '');
      }).join(esc(libWord('common.list_separator'))) + '</div>';
  }

  /** Where to go next. A document used to end at its last full stop and offer
      nothing. The categories in Learn are ORDERED ladders, so the next rung is a
      real answer and not a guess: finish Your First Tomato and the thing to read
      is Starting Seeds, not whatever happens to share a tag. So this follows the
      SUGGESTED order even when the rail shows A to Z: the next rung of the
      ladder is still the next thing to read. Mirrors the native footer in
      src/gui/pages/library.rs. */
  function nextPrevHtml(ci, di) {
    var cat = (manifest.categories || [])[ci];
    var docs = (cat && cat.docs) || [];
    if (docs.length < 2) return '';
    var html = '<div class="lib-nextprev">';
    if (di > 0) {
      html += '<button class="hos-button secondary" data-step="' + (di - 1) + '" data-i18n-tip="library.step_hint" data-tip-desc="' + say('step_hint') + '">&lsaquo; ' +
        esc(docs[di - 1].title) + '</button>';
    }
    if (di + 1 < docs.length) {
      html += '<button class="hos-button secondary" data-step="' + (di + 1) + '" data-i18n-tip="library.step_hint" data-tip-desc="' + say('step_hint') + '">' +
        say('next', { title: docs[di + 1].title }) + '</button>';
    } else {
      html += '<span class="lib-small">' + say('last_on_shelf') + '</span>';
    }
    return html + '</div>';
  }

  /* ── Define words ──
     The app's switch (library.rs define_mode): the document's words that the dictionary knows are
     underlined, and a press shows what one means (/shared/glossary.js). Off, a document is plain
     text. It stays as set from one document to the next. */
  var defineMode = false;
  function defineBarHtml(doc) {
    return '<div class="lib-reader-bar"><button type="button" class="hos-button secondary" data-define="1" aria-pressed="' + defineMode + '" data-i18n-tip="library.define_hint" data-tip-desc="' +
        say('define_hint') + '">' + say(defineMode ? 'web.define_on' : 'define') + '</button>' +
      (defineMode ? '<span class="lib-small">' + say('define_note') + '</span>' : '') + docTagsHtml(doc) + '</div>';
  }
  /** Mark the dictionary's words in `viewer`: one word at a time, whatever stands round it left
      out, as the app looks one up (gui/glossary.rs lookup_word). Links and code stay as they are. */
  function markWords(viewer) {
    var g = window.glossary;
    if (!viewer || !g || !g.getEntry || !document.createTreeWalker) return;
    var walk = document.createTreeWalker(viewer, 4 /* text */), nodes = [], n;
    while ((n = walk.nextNode())) if (!n.parentElement.closest('a, code, pre, h1, h2, h3, h4, h5, h6, [data-term]')) nodes.push(n);
    nodes.forEach(function(node) {
      var out = null;
      var parts = node.data.split(/([\p{L}\p{N}][^\s]*[\p{L}\p{N}]|[\p{L}\p{N}])/u);
      parts.forEach(function(part, i) {
        var known = i % 2 === 1 && g.getEntry(part);
        if ((known || g.cut(part).some(function(p) { return p.term; })) && !out) { out = document.createDocumentFragment(); out.appendChild(document.createTextNode(parts.slice(0, i).join(''))); }
        if (!out) return;
        // Chinese has no spaces to cut at: the terms' own names are found inside the run.
        (known ? [{ text: part, term: true }] : g.cut(part)).forEach(function(piece) {
          if (!piece.term) { out.appendChild(document.createTextNode(piece.text)); return; }
          var word = document.createElement('span');
          word.setAttribute('data-term', piece.text);
          word.textContent = piece.text;
          out.appendChild(word);
        });
      });
      if (out) node.parentNode.replaceChild(out, node);
    });
    g.rescan();
  }

  /* Set by the browser's Back/Forward (popstate). The window is the scroller
     now, so the browser restores the reading position on its own; the next
     paint must not throw that away by jumping to the top. Consumed once. */
  var fromHistory = false;
  function takeHistoryFlag() { var f = fromHistory; fromHistory = false; return f; }

  /* ── The front: the shelves as pictures, over the document the Library opens on ──
     2027-01-01 (docs/design/page-walk-2027-01.md). A category with a `picture` in the catalog has a card,
     and so have the three other faces. The app's twin: src/gui/pages/library/front.rs. */
  function frontHtml(doc) {
    if (slugOf(doc.file) !== manifest.default) return '';
    function card(what, picture, name, hint) {
      return '<button type="button" class="hos-picture-card" data-front="' + esc(what) + '" data-i18n-tip="' + hint + '" data-tip-desc="' + esc(libWord(hint)) + '">' +
        '<span class="pic"><img src="/data/gui/pictures/' + esc(picture) + '.svg" alt="" loading="lazy"></span><strong>' + esc(name) + '</strong></button>';
    }
    var cards = (manifest.categories || []).map(function(c, ci) {
      return c.picture && (c.docs || []).length ? card(String(ci), c.picture, c.name, 'library.front_shelf_hint') : '';
    }).join('');
    cards += card('dictionary', 'shelf_dictionary', libWord('library.dictionary'), 'library.dictionary_hint') +
      card('things', 'shelf_things', libWord('library.things'), 'library.things_hint') +
      card('curriculum', 'shelf_what_there_is_to_learn', libWord('library.curriculum'), 'library.curriculum_hint');
    return '<div class="lib-front"><h2 class="lib-front-title">' + say('front') + '</h2><div class="hos-picture-cards">' + cards + '</div></div>';
  }

  /** A shelf opens at its first guide, unfolded in the list beside it; a phone shows the list. */
  function openFront(what) {
    if (what === 'dictionary') return openDictionary();
    if (what === 'things') return openThings('');
    if (what === CURRICULUM || what === 'curriculum') return openCurriculum();
    openDoc(parseInt(what, 10), 0, false);
    showPane('shelves');
    var row = document.querySelector('#lib-rail .lib-doc.active');
    if (row && getComputedStyle(contentEl()).display === 'none') row.scrollIntoView({ block: 'center' });
  }

  /** keepPosition: leave the scroll where it is: a repaint in place (late
      syllabus data adds a line to the open document) or a Back/Forward the
      browser already restored. */
  function paintDoc(el, doc, text, anchor, keepPosition) {
    el.innerHTML = frontHtml(doc) + teachesHtml(doc) + defineBarHtml(doc) + tocHtml(text) +
      '<div class="md-viewer">' + md(text) + '</div>' +
      (current && typeof current === 'object' ? nextPrevHtml(current.ci, current.di) : '');
    bindDocTags(el);
    el.querySelectorAll('[data-front]').forEach(function(b) { b.addEventListener('click', function() { openFront(b.getAttribute('data-front')); }); });
    if (defineMode) withGlossary(function() { markWords(el.querySelector('.md-viewer')); });
    var def = el.querySelector('[data-define]');
    if (def) def.addEventListener('click', function() {
      defineMode = !defineMode;
      paintDoc(el, doc, text, null, true);
      var again = el.querySelector('[data-define]');
      if (again) again.focus({ preventScroll: true });
    });
    el.querySelectorAll('[data-step]').forEach(function(b) {
      b.addEventListener('click', function() {
        openDoc(current.ci, parseInt(b.getAttribute('data-step'), 10), true);
      });
    });
    el.querySelectorAll('.lib-toc [data-anchor]').forEach(function(a) {
      a.addEventListener('click', function(ev) {
        ev.preventDefault();
        scrollToAnchor(el, a.getAttribute('data-anchor'));
      });
    });
    if (keepPosition) { /* repaint in place, or Back/Forward restored it */ }
    else if (anchor) scrollToAnchor(el, anchor);
    else readerToTop(el);
    // Once more after the text is in, and after web fonts settle: either can
    // shift the rail's line heights after renderRail() already placed it. It
    // only moves when the entry is out of view, so repeating it is harmless.
    keepActiveInView();
    if (document.fonts && document.fonts.ready) document.fonts.ready.then(keepActiveInView);
  }

  /* Scroll the page to a heading. Since 2026-09-25 the page is the only
     scroller (the reader pane no longer has its own scrollbar), and the
     headings carry scroll-margin-top so they stop below the fixed top bar. */
  function scrollToAnchor(el, anchor) {
    if (!anchor) return;
    var target = el.querySelector('[id="' + String(anchor).replace(/"/g, '') + '"]');
    if (!target) return;
    target.scrollIntoView({ block: 'start' });
    target.classList.add('lib-jumped');
    setTimeout(function() { target.classList.remove('lib-jumped'); }, 1200);
  }

  function openDoc(ci, di, reveal, anchor, keepPosition) {
    var cat = (manifest.categories || [])[ci];
    var doc = cat && (cat.docs || [])[di];
    if (!doc) return;
    var wasFirst = current === null;
    current = { ci: ci, di: di };
    // However it was opened (rail, search, link, Next), show where it lives,
    // even inside a branch the reader had folded by hand.
    if (openCats[ci] === false) delete openCats[ci];
    if (cat.section && openSecs[cat.section] === false) delete openSecs[cat.section];
    // PUSH rather than replace, so the browser Back button steps back through
    // the documents you actually read. replaceState kept the address bar
    // shareable but left one history entry for the whole Library, which meant
    // Back threw you out of it entirely: following a cross-reference was a
    // one-way trip. The very first document is a replace, so arriving at
    // /library does not need two Backs to leave, and so is one a Back or Forward reached (an
    // entry with no #, an older visit's first, shows the default document): a push there would
    // cut off the steps ahead.
    placeInAddress('#' + slugOf(doc.file) + (anchor ? '/' + anchor : ''), wasFirst, keepPosition);
    announceDoc();
    renderRail();
    if (reveal) showPane('reading');

    var el = contentEl();
    if (docCache[doc.file]) {
      paintDoc(el, doc, docCache[doc.file], anchor, keepPosition);
      return;
    }
    el.innerHTML = '<div class="lib-empty">' + esc(libWord('library.loading_doc', { title: doc.title })) + '</div>';
    fetch(DOC_BASE + encodeURIComponent(doc.file), { cache: 'no-cache' })
      .then(function(r) {
        if (!r.ok) throw new Error('HTTP ' + r.status);
        return r.text();
      })
      // Its translated sections, where someone made them (web/shared/i18n.js `texts`).
      .then(function(text) { return window.i18n ? window.i18n.texts('library/' + doc.file, text) : text; })
      .then(function(text) {
        docCache[doc.file] = text;
        // Guard against a slow fetch landing after the reader moved on.
        if (current && current.ci === ci && current.di === di) {
          paintDoc(el, doc, text, anchor, keepPosition);
        }
      })
      .catch(function(err) {
        console.error('library: could not load ' + doc.file, err);
        el.innerHTML = '<div class="lib-empty">' + esc(libWord('library.doc_failed', { title: doc.title })) + '</div>';
      });
  }

  /* ── Curriculum ("What there is to learn"): the Library's map of ITSELF ──
     data/curriculum/syllabus.json names every subject a person needs and how
     far each topic has got, which is what makes "how complete is this"
     answerable. Showing the gaps is the point: a library that only displays
     what it HAS cannot tell you what it is missing. Mirrors the native view in
     src/gui/pages/library.rs. Lazy, like the search index: nobody who only
     reads a document pays for it. */

  /** Fetch the syllabus once, in the background, and repaint whatever is open
      when it lands.

      NOT lazy, unlike the search index. 60 KB raw and 10 KB over the wire, and
      it is what puts the "Teaches" line on every document. Making it lazy would
      mean the connection between a guide and the real-life topic it answers only
      appeared for readers who had already found the Curriculum view, which is
      backwards: the whole point is that a reader who has NOT found it sees why
      the document exists. The search index is a hundred times bigger and stays
      lazy for exactly that difference in cost. */
  function loadSyllabus() {
    if (syllabus || loadSyllabus.started) return;
    loadSyllabus.started = true;
    fetch(SYLLABUS_URL, { cache: 'no-cache' })
      .then(function(r) { if (!r.ok) throw new Error('HTTP ' + r.status); return r.json(); })
      .then(function(j) { return window.i18n ? window.i18n.texts('curriculum/syllabus.json', j) : j; })
      .then(function(j) { syllabus = j; repaintForSyllabus(); })
      .catch(function(err) {
        console.error('library: syllabus failed to load', err);
        syllabus = { subjects: [], topics: [] };
        repaintForSyllabus();
      });
  }
  /* What the Library shows when the address names nothing: the document the catalog names as its
     default (data/library/catalog.json `default`, carried into index.json: "overview", "HumanityOS
     on One Page"). The operator, 2026-12-20: "Can we have the library default to the overview
     instead of https://united-humanity.us/library#silverdale-wa", and "it's the word from this page
     https://united-humanity.us/library#overview". The catalog's first document when the default
     names none (scripts/build-library.js refuses to build that, so only a hand-edited manifest
     gets here). The desktop app's twin: library.rs `default_view`. */
  function openDefault(fromHistory) {
    var hit = findBySlug(manifest.default);
    if (hit) { openDoc(hit.ci, hit.di, false, null, fromHistory); return; }
    var cats = manifest.categories || [];
    for (var ci = 0; ci < cats.length; ci++) {
      if ((cats[ci].docs || []).length) { openDoc(ci, 0, false, null, fromHistory); return; }
    }
  }

  function repaintForSyllabus() {
    if (current === CURRICULUM) { renderCurriculum(true); return; }
    // A document is open and may now have a Teaches line it did not have a
    // moment ago. Repaint it rather than leaving the page half-informed.
    if (current && typeof current === 'object') {
      var cat = (manifest.categories || [])[current.ci];
      var doc = cat && (cat.docs || [])[current.di];
      if (doc && docCache[doc.file]) paintDoc(contentEl(), doc, docCache[doc.file], null, true);
    }
  }

  /** keepPosition: reached by Back or Forward (the browser restored the position and the address). */
  function openCurriculum(keepPosition) {
    var wasFirst = current === null;
    current = CURRICULUM;
    placeInAddress('#' + CURRICULUM, wasFirst, keepPosition);
    announceDoc();
    renderRail();
    showPane('reading');
    renderCurriculum(keepPosition);
    loadSyllabus();
  }

  function topicKept(t) {
    if (curFilter === 'written') return t.status !== 'absent';
    if (curFilter === 'absent') return t.status === 'absent';
    if (curFilter === 'lethal') return t.hazard === 'lethal';
    if (curFilter === 'locale') return !!t.locale_dependent;
    return true;
  }

  function renderCurriculum(keepPosition) {
    var el = contentEl();
    if (!el) return;
    if (!syllabus) {
      el.innerHTML = '<div class="lib-empty">' + esc(libWord('library.curriculum_loading')) + '</div>';
      return;
    }
    var topics = syllabus.topics || [];
    var subjects = (syllabus.subjects || []).slice().sort(function(a, b) {
      return (a.order || 0) - (b.order || 0);
    });
    var written = topics.filter(function(t) { return t.status !== 'absent'; }).length;
    var graded = topics.filter(function(t) { return t.status === 'verified'; }).length;

    var chips = [
      ['cur_all', ''], ['cur_written', 'written'], ['cur_absent', 'absent'], ['cur_lethal', 'lethal'], ['cur_locale', 'locale'],
    ].map(function(c) {
      return '<button class="lib-tag' + (curFilter === c[1] ? ' active' : '') +
        '" data-curfilter="' + esc(c[1]) + '" aria-pressed="' + (curFilter === c[1]) + '" data-i18n-tip="library.cur_filter_hint" data-tip-desc="' + say('cur_filter_hint') + '">' + say(c[0]) + '</button>';
    }).join('');

    var html = '<h2 class="cur-title">' + esc(libWord('library.curriculum')) + '</h2>' +
      '<p class="cur-lede">' + say('curriculum_lead', { total: topics.length, subjects: subjects.length, written: written, checked: graded }) + '</p>' +
      '<div class="lib-tag-group">' + chips + '</div><div class="cur-list">';

    subjects.forEach(function(subj) {
      var ts = topics.filter(function(t) { return t.subject === subj.id && topicKept(t); });
      if (!ts.length) return;
      var done = ts.filter(function(t) { return t.status !== 'absent'; }).length;
      html += '<details class="cur-subject"' + (done > 0 ? ' open' : '') + '>' +
        '<summary data-i18n-tip="library.cur_subject_hint" data-tip-desc="' + say('cur_subject_hint') + '">' + esc(subj.title) + ' &nbsp; ' + done + '/' + ts.length + '</summary>';
      ts.forEach(function(t) {
        var mark = t.status === 'verified' ? '<span class="cur-ok">&#10003;</span>'
          : t.status === 'absent' ? '<span class="cur-gap"></span>'
          : '<span class="cur-part">&middot;</span>';
        var badges = '';
        if (t.hazard === 'lethal') badges += '<span class="cur-lethal">&#9888; ' + say('lethal') + '</span>';
        else if (t.hazard === 'serious') badges += '<span class="cur-serious">&#9888; ' + say('serious') + '</span>';
        if (t.locale_dependent) badges += '<span class="cur-locale">' + say('locale') + '</span>';
        var reading = (t.reading || []).map(function(slug) {
          return '<a class="cur-read" href="#' + esc(slug) + '" data-i18n-tip="library.cur_read_hint" data-tip-desc="' + say('cur_read_hint') + '">' + say('cur_read', { name: slug }) + '</a>';
        }).join('');
        html += '<div class="cur-topic' + (t.status === 'absent' ? ' cur-topic-gap' : '') + '">' +
          mark + '<div><div class="cur-topic-head">' + esc(t.title) + badges + '</div>' +
          '<div class="cur-summary">' + esc(t.summary || '') + '</div>' + reading + '</div></div>';
      });
      html += '</details>';
    });

    el.innerHTML = html + '</div>';
    if (!keepPosition) readerToTop(el);
    el.querySelectorAll('[data-curfilter]').forEach(function(b) {
      b.addEventListener('click', function() {
        var v = b.getAttribute('data-curfilter');
        curFilter = (curFilter === v) ? '' : v;
        renderCurriculum();
      });
    });
    el.querySelectorAll('.cur-read').forEach(function(a) {
      a.addEventListener('click', function(ev) {
        ev.preventDefault();
        var hit = findBySlug(a.getAttribute('href').replace(/^#/, ''));
        if (hit) openDoc(hit.ci, hit.di, true);
      });
    });
  }
  /* ── Things: the catalog of every thing the data holds ──
     web/pages/library-things.js reads data/things/ and draws the list and the entries into the
     reader; this only opens it at a place and keeps the address in step. */
  function openThings(frag, keepPosition) {
    current = 'things';
    showPane('reading');
    renderRail();
    var el = contentEl();
    if (!thingsView) {
      thingsView = new window.HosThings.Catalog(el, {
        onPlace: function(place, push) {
          var h = '#' + place;
          if (location.hash === h) return;
          if (push && history.pushState) history.pushState(null, '', h);
          else if (history.replaceState) history.replaceState(null, '', h);
          announceDoc();
        },
        onWord: function(term) { dictQuery = term; openDictionary(); },
        glossary: function() { return glossary; },
      });
    }
    thingsView.host = el;
    // The dictionary's words for "Words to know": at once when the page's copy is there, else a
    // redraw when it arrives.
    var now = true;
    withGlossary(function() { if (!now && current === 'things') thingsView.draw(); });
    now = false;
    if (thingsView.things) thingsView.go(frag);
    else {
      thingsView.draw();
      thingsView.read(function() { if (current === 'things') thingsView.go(frag); });
    }
    if (!keepPosition) readerToTop(el);
  }

  /* ── Dictionary: every glossary term, searchable ── */
  function openDictionary(keepPosition) {
    // A step of its own, as the app's history makes it (library.rs `shown_place`): Back from the
    // Dictionary returns to what you were reading.
    placeInAddress('#dictionary', current === null, keepPosition);
    current = 'dictionary';
    showPane('reading');
    renderRail();
    renderDictionary();
    // The rail is sticky, so Dictionary can be clicked from deep inside a long
    // document; start the Dictionary at its top (its search box), not at the
    // old scroll depth. Not in renderDictionary(), which runs on every keystroke.
    if (!keepPosition) readerToTop(contentEl());
    if (!glossary) withGlossary(function() { if (current === 'dictionary') renderDictionary(); });
  }

  /** The dictionary: the copy /shared/glossary.js already fetched (library.html loads it before
   *  this script), so the page never asks for glossary.json twice (2026-12-08). `then` runs once
   *  it has loaded or failed; failed, or on a page without glossary.js, the dictionary is empty. */
  function withGlossary(then) {
    if (glossary) { then(); return; }
    var g = window.glossary;
    if (!g || typeof g.whenLoaded !== 'function') { glossary = { terms: {}, categories: {} }; then(); return; }
    g.whenLoaded(function(ok) {
      if (!glossary) glossary = ok ? { terms: g.terms, categories: g.categories } : { terms: {}, categories: {} };
      then();
    });
  }

  function renderDictionary() {
    var el = contentEl();
    if (!glossary) {
      el.innerHTML = '<div class="lib-empty">' + esc(libWord('common.loading')) + '</div>';
      return;
    }
    var terms = glossary.terms || {};
    var cats = glossary.categories || {};
    var q = dictQuery.toLowerCase().trim();
    var keys = Object.keys(terms).filter(function(k) {
      var t = terms[k];
      if (dictCat && t.category !== dictCat) return false;
      if (!q) return true;
      return (t.term || k).toLowerCase().indexOf(q) >= 0
        || (t.definition || '').toLowerCase().indexOf(q) >= 0;
    }).sort(function(a, b) {
      return (terms[a].term || a).localeCompare(terms[b].term || b);
    });

    // The subjects as chips, by name, as the app's.
    var catChip = function(id, name) {
      var on = (dictCat || '') === id;
      return '<button type="button" class="lib-tag' + (on ? ' active' : '') + '" data-dictcat="' + esc(id) + '" aria-pressed="' + on + '" data-i18n-tip="library.dict_cat_hint" data-tip-desc="' +
        say('dict_cat_hint') + '">' + name + '</button>';
    };
    var html = '<div class="dict-bar"><input type="text" id="dict-search" class="hos-text" placeholder="' + say('dict_search') + '" data-i18n-tip="library.dict_search_hint" data-tip-desc="' + say('dict_search_hint') + '" value="' + esc(dictQuery) + '">' +
      (dictQuery ? '<button type="button" class="hos-button secondary sm" data-dictclear="1" data-i18n-tip="library.dict_clear_hint" data-tip-desc="' + say('dict_clear_hint') + '">' + say('dict_clear') + '</button>' : '') +
      '<span class="lib-small">' + sayCount('web.dict_terms', Object.keys(terms).length) + '</span></div>' +
      '<div class="lib-tag-group">' + catChip('', say('dict_all')) +
      Object.keys(cats).sort(function(a, b) { return cats[a].localeCompare(cats[b]); }).map(function(id) { return catChip(id, esc(cats[id])); }).join('') +
      '</div><div class="dict-list">';
    if (!keys.length) {
      html += '<div class="lib-empty">' + say('dict_none') + '</div>';
    } else {
      html += keys.map(function(k) {
        var t = terms[k];
        var catName = cats[t.category] || t.category || '';
        return '<div class="dict-term">' +
          '<div class="dict-word">' + esc(t.term || k) + '</div>' +
          (catName ? '<div class="dict-cat">' + esc(catName) + '</div>' : '') +
          '<div class="dict-def">' + esc(t.definition || '') + '</div>' +
        '</div>';
      }).join('');
    }
    el.innerHTML = html + '</div>';
    el.querySelectorAll('[data-dictcat]').forEach(function(b) {
      b.addEventListener('click', function() {
        var id = b.getAttribute('data-dictcat');
        dictCat = dictCat === id ? '' : id;
        renderDictionary();
      });
    });
    var clear = el.querySelector('[data-dictclear]');
    if (clear) clear.addEventListener('click', function() { dictQuery = ''; renderDictionary(); });

    var search = document.getElementById('dict-search');
    if (search) {
      search.addEventListener('input', function() {
        dictQuery = search.value;
        var pos = search.selectionStart;
        renderDictionary();
        var again = document.getElementById('dict-search');
        if (again) { again.focus(); again.setSelectionRange(pos, pos); }
      });
    }
  }

  document.addEventListener('DOMContentLoaded', function() {
    railLastY = window.scrollY;
    syncOffsets();
    document.querySelectorAll('[data-lib-pane]').forEach(function(b) {
      b.addEventListener('click', function() { showPane(b.getAttribute('data-lib-pane')); window.scrollTo(0, 0); keepActiveInView(); });
    });
    window.addEventListener('scroll', pinRail, { passive: true });
    window.addEventListener('resize', syncOffsets);
    window.addEventListener('popstate', function() { fromHistory = true; });
    if (window.ResizeObserver) {
      var ro = new ResizeObserver(syncOffsets);
      ['.hub-nav', '.site-footer'].forEach(function(sel) {
        var n = document.querySelector(sel);
        if (n) ro.observe(n);
      });
      // The rail changes height when a category folds, search results replace
      // the tree, or web fonts land; each moves the pin's lower limit.
      var wrapEl = document.getElementById('lib-rail-wrap');
      if (wrapEl) new ResizeObserver(function() { pinRail(); }).observe(wrapEl);
    }
    // The footer collapses by changing its class (and then transform), which a
    // ResizeObserver does not see, so watch the class and re-measure after the
    // slide finishes.
    var footerEl = document.querySelector('.site-footer');
    if (footerEl && window.MutationObserver) {
      new MutationObserver(function() { setTimeout(syncOffsets, 300); })
        .observe(footerEl, { attributes: true, attributeFilter: ['class'] });
    }
    fetch(MANIFEST_URL, { cache: 'no-cache' })
      .then(function(r) {
        if (!r.ok) throw new Error('HTTP ' + r.status);
        return r.json();
      })
      .then(function(j) { return window.i18n ? window.i18n.texts('library/index.json', j) : j; })
      .then(function(j) {
        manifest = j;
        renderTagBar();
        loadSyllabus();
        wireSearch();
        renderRail();
        // A #slug in the URL wins; otherwise (nothing named, or a name no longer in the
        // catalog) the catalog's default document, as the native page opens (openDefault).
        if (!openHashDoc()) openDefault(false);
        window.addEventListener('hashchange', openHashDoc);
      })
      .catch(function(err) {
        console.error('library: could not load ' + MANIFEST_URL, err);
        var rail = document.getElementById('lib-rail');
        if (rail) rail.innerHTML = '<div class="lib-empty">' + esc(libWord('library.load_failed')) + '</div>';
      });
  });
})();
