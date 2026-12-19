/* The Roadmap page (web/pages/roadmap.html). Renders data/roadmap.json, which
   scripts/roadmap-to-json.js writes from docs/ROADMAP.md (the single source of truth, also the
   maintainers' build to-do list): what changed lately (the newest three update cards, the same
   card the Devlog shows), how much is done, the status filter, the "Right now" queue, the themes
   with their progress, and the recently shipped list. Statuses: building, next, planned, future,
   done.

   The desktop's twin is its Roadmap page (src/gui/pages/roadmap.rs, 2026-12-17): the same file
   (tests/page_parity_lint.rs holds both to it), the same words by key (roadmap.* in
   data/i18n/en.json), the same order. Until that day every word here was written in English in
   this file and the page carried a hand-written "Proposed Minigames" section from March 2026 that
   nothing else listed (its three ideas are kept in docs/design/web-native-parity.md).

   Built with textContent, so nothing in the file can become markup. Works in the browser (it
   starts itself) and under Node for scripts/tests/front-door-web.test.js, which tests the update
   card's other pages too (module.exports). */
(function (root) {
  'use strict';

  var NODE = typeof module === 'object' && module && module.exports;
  /** The filter's order, and every status the file uses (roadmap.rs STATUSES is the same list). */
  var STATUSES = ['building', 'next', 'planned', 'future', 'done'];
  /** How many update cards the top of the page shows (the desktop shows the same three). */
  var UPDATES = 3;

  /** env = { document, fetch, t(key, vars), hint(el, key), icon, fd, now() }. */
  function createRoadmap(env) {
    var doc = env.document;
    var T = env.t;
    var state = { data: null, filter: 'all', folded: {} };

    function el(tag, cls, words) {
      var e = doc.createElement(tag);
      if (cls) e.className = cls;
      if (words != null) e.textContent = words;
      return e;
    }

    function passes(item) {
      return state.filter === 'all' || item.status === state.filter;
    }

    function badge(status) {
      var s = STATUSES.indexOf(status) >= 0 ? status : 'planned';
      return el('span', 'status-badge ' + s, T('roadmap.status_' + s));
    }

    /** The filter's buttons, each with its hint; the pressed one marked. */
    function filterBar() {
      var bar = doc.getElementById('filter-bar');
      if (!bar) return;
      bar.replaceChildren();
      ['all'].concat(STATUSES).forEach(function (key) {
        var b = el('button', 'filter-btn' + (state.filter === key ? ' active' : ''),
          key === 'all' ? T('roadmap.filter_all') : T('roadmap.status_' + key));
        b.setAttribute('type', 'button');
        b.setAttribute('data-filter', key);
        b.setAttribute('aria-pressed', state.filter === key ? 'true' : 'false');
        env.hint(b, 'roadmap.filter_' + key + '_hint');
        b.addEventListener('click', function () { state.filter = key; render(); });
        bar.appendChild(b);
      });
    }

    function itemList(items, lead) {
      var ul = el('ul', 'rm-items');
      items.forEach(function (item) {
        var li = el('li', 'rm-item');
        if (lead && item.version) li.appendChild(el('span', 'rm-ver lead', item.version));
        if (!lead) li.appendChild(badge(item.status));
        var text = el('span', 'rm-text', item.text);
        if (!lead && item.version) {
          text.appendChild(doc.createTextNode(' '));
          text.appendChild(el('span', 'rm-ver', item.version));
        }
        li.appendChild(text);
        ul.appendChild(li);
      });
      return ul;
    }

    function render() {
      var data = state.data;
      var box = doc.getElementById('tiers-container');
      if (!box || !data) return;
      filterBar();

      var done = (data.summary && data.summary.done) || 0;
      var total = (data.summary && data.summary.total) || 0;
      var d = doc.getElementById('overview-done');
      if (d) d.textContent = T('roadmap.done_count', { n: done });
      var tot = doc.getElementById('overview-total');
      if (tot) tot.textContent = T('roadmap.total_count', { n: total });
      var fill = doc.getElementById('overview-fill');
      if (fill) fill.style.width = (total ? (done / total) * 100 : 0) + '%';

      box.replaceChildren();

      // Right now: the queue, shown whatever the filter (the desktop does the same).
      var now = data.now || [];
      if (now.length) {
        var ns = el('section', 'now-section');
        var nh = el('div', 'now-header');
        nh.appendChild(el('h2', '', T('roadmap.now_title')));
        nh.appendChild(el('span', 'now-sub', T('roadmap.now_sub')));
        ns.appendChild(nh);
        var ol = el('ol', 'now-list');
        now.forEach(function (item) {
          var li = el('li', 'now-item');
          li.appendChild(badge(item.status));
          li.appendChild(el('span', 'now-text', item.text));
          ol.appendChild(li);
        });
        ns.appendChild(ol);
        box.appendChild(ns);
      }

      // The themes: a header that folds the theme, its progress, then its items.
      (data.themes || []).forEach(function (theme, i) {
        var pct = theme.total ? Math.round((theme.done / theme.total) * 100) : 0;
        var folded = !!state.folded[i];
        var sec = el('section', 'tier-section');
        var head = el('button', 'tier-header');
        head.setAttribute('type', 'button');
        head.setAttribute('aria-expanded', folded ? 'false' : 'true');
        env.hint(head, 'roadmap.theme_fold_hint');
        var chev = el('span', 'tier-chevron' + (folded ? ' collapsed' : ''));
        chev.setAttribute('aria-hidden', 'true');
        if (chev.insertAdjacentHTML) chev.insertAdjacentHTML('beforeend', '<svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2"><polyline points="4,2 12,8 4,14"/></svg>');
        head.appendChild(chev);
        head.appendChild(el('h2', '', theme.title));
        head.appendChild(el('span', 'tier-badge', pct + '%'));
        head.addEventListener('click', function () { state.folded[i] = !state.folded[i]; render(); });
        sec.appendChild(head);
        if (theme.description) sec.appendChild(el('p', 'tier-desc', theme.description));
        var prog = el('div', 'tier-progress');
        var wrap = el('div', 'progress-wrap');
        var bar = el('div', 'progress-fill');
        bar.style.width = pct + '%';
        bar.style.background = 'var(--success)';
        wrap.appendChild(bar);
        prog.appendChild(wrap);
        prog.appendChild(el('span', 'tier-count', T('roadmap.theme_count', { done: theme.done, total: theme.total })));
        sec.appendChild(prog);
        if (!folded) {
          var items = (theme.items || []).filter(passes);
          sec.appendChild(items.length ? itemList(items, false) : el('div', 'tier-empty', T('roadmap.filter_empty')));
        }
        box.appendChild(sec);
      });

      // Recently shipped: under All and Done only (each is shipped, so no badge).
      if ((data.recent || []).length && (state.filter === 'all' || state.filter === 'done')) {
        var rs = el('section', 'tier-section recent-section');
        var rh = el('div', 'tier-header');
        rh.appendChild(el('h2', '', T('roadmap.recent_title')));
        rs.appendChild(rh);
        rs.appendChild(itemList(data.recent, true));
        box.appendChild(rs);
      }
    }

    /** The newest three update cards from this server's GET /api/releases; the heading shows once
        a card has arrived. Every update (the Devlog) is always there. */
    function updates() {
      var list = doc.getElementById('rm-update-list');
      var title = doc.getElementById('rm-updates-title');
      if (!list) return Promise.resolve();
      return env.fetch('/api/releases?limit=' + UPDATES, { cache: 'no-cache' })
        .then(function (r) { if (!r.ok) throw new Error('HTTP ' + r.status); return r.json(); })
        .then(function (j) {
          var deps = { document: doc, t: T, hint: env.hint, icon: env.icon, now: env.now ? env.now() : Date.now() };
          (j.releases || []).slice(0, UPDATES).forEach(function (u) {
            if (!u || typeof u.title !== 'string') return;
            list.appendChild(env.fd.updateCard(u, deps));
          });
          if (title) title.hidden = !list.childNodes.length;
        })
        .catch(function () { if (title) title.hidden = true; });
    }

    function load() {
      return env.fetch('/data/roadmap.json', { cache: 'no-store' })
        .then(function (r) { if (!r.ok) throw new Error('HTTP ' + r.status); return r.json(); })
        .then(function (j) { state.data = j; render(); })
        .catch(function () {
          var box = doc.getElementById('tiers-container');
          if (!box) return;
          box.replaceChildren();
          box.appendChild(el('div', 'tier-empty', T('roadmap.unavailable')));
        });
    }

    function start() {
      return Promise.all([load(), updates()]);
    }

    return { start: start, render: render, state: state };
  }

  function bootInBrowser(win) {
    var doc = win.document;
    var i18n = win.i18n;
    var go = function () {
      createRoadmap({
        document: doc, fetch: function (u, i) { return win.fetch(u, i); },
        t: function (k, v) { return i18n ? i18n.t(k, v) : k; },
        hint: function (e, k) { if (i18n) i18n.hint(e, k); },
        icon: win.hosIcon ? function (n, s) { return win.hosIcon(n, s); } : null,
        fd: win.HosFrontDoor, now: function () { return Date.now(); }
      }).start();
    };
    if (doc.readyState === 'loading') doc.addEventListener('DOMContentLoaded', go);
    else go();
  }

  if (NODE) module.exports = { createRoadmap: createRoadmap, STATUSES: STATUSES };
  else bootInBrowser(root);
})(typeof window !== 'undefined' ? window : globalThis);
