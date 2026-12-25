/* The Roadmap page (web/pages/roadmap.html). It reads data/roadmap.json, which
   scripts/roadmap-to-json.js writes from docs/ROADMAP.md (the single source of truth, also the
   maintainers' build to-do list), and shows it as a path to fly along (roadmap-path.js, since
   2026-12-25) or as the plain list here, for whoever chooses it and where the path has no room.
   Each item is its name and one plain line by key (roadmap.items.<id>), with its whole text a press
   away. The list: what changed lately (the newest three update cards, the same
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

  /** env = { document, fetch, t(key, vars), hint(el, key), icon, putIcon(el, name, size), fd, now(), onMap(map) }. */
  function createRoadmap(env) {
    var doc = env.document;
    var T = env.t;
    var state = { data: null, filter: 'all', folded: {}, read: {} };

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
      return el('span', 'rm-pill ' + s, T('roadmap.status_' + s));
    }

    /** The filter's buttons, each with its hint, the chosen one marked. Made once, so the keyboard
        stays on the one just pressed. */
    function filterBar() {
      var bar = doc.getElementById('filter-bar');
      if (!bar) return;
      if (!bar.children.length) {
        ['all'].concat(STATUSES).forEach(function (key) {
          var b = el('button', 'hos-button ghost', key === 'all' ? T('roadmap.filter_all') : T('roadmap.status_' + key));
          b.setAttribute('type', 'button');
          b.setAttribute('role', 'tab');
          b.setAttribute('data-filter', key);
          env.hint(b, 'roadmap.filter_' + key + '_hint');
          b.addEventListener('click', function () { state.filter = key; render(); });
          bar.appendChild(b);
        });
      }
      for (var i = 0; i < bar.children.length; i++) {
        var tab = bar.children[i];
        tab.setAttribute('aria-selected', tab.getAttribute('data-filter') === state.filter ? 'true' : 'false');
      }
    }

    /** The app's progress bar (theme.css .hos-progress), `part` in percent; its words name it. */
    function progress(part, name) {
      var bar = el('div', 'hos-progress');
      bar.setAttribute('role', 'progressbar');
      bar.setAttribute('aria-valuemin', '0');
      bar.setAttribute('aria-valuemax', '100');
      bar.setAttribute('aria-valuenow', String(part));
      bar.setAttribute('aria-label', name);
      var fill = el('div');
      fill.style.width = part + '%';
      bar.appendChild(fill);
      return bar;
    }

    /** One line of Recently shipped: its version, then what it brought. */
    function shipped(item) {
      var li = el('li', 'rm-item');
      if (item.version) li.appendChild(el('span', 'rm-ver lead', item.version));
      li.appendChild(el('span', 'rm-words rm-text', item.text));
      return li;
    }

    /** One item: its icon, its name and its status, its plain line under them, and its whole text once it
        is pressed. `place` is its number in the Right now queue. */
    function row(item, place) {
      var li = el('li', 'rm-item folds');
      var head = el('button', 'rm-open');
      head.setAttribute('type', 'button');
      env.hint(head, 'roadmap.item_hint');
      var ico = el('span', 'rm-ico ' + item.status);
      ico.setAttribute('aria-hidden', 'true');
      if (env.putIcon) env.putIcon(ico, item.icon, 20);
      head.appendChild(ico);
      if (place) head.appendChild(el('span', 'rm-place', String(place)));
      head.appendChild(el('span', 'rm-title', T('roadmap.items.' + item.id + '.name')));
      head.appendChild(badge(item.status));
      li.appendChild(head);
      li.appendChild(el('p', 'rm-line', T('roadmap.items.' + item.id + '.line')));
      var whole = el('div', 'rm-whole');
      li.appendChild(whole);
      function fold() {
        head.setAttribute('aria-expanded', state.read[item.id] ? 'true' : 'false');
        whole.replaceChildren();
        if (!state.read[item.id]) return;
        whole.appendChild(el('p', 'rm-text', item.text));
        if (item.version) whole.appendChild(el('span', 'rm-ver', item.version));
      }
      head.addEventListener('click', function () { state.read[item.id] = !state.read[item.id]; fold(); });
      fold();
      return li;
    }

    function itemList(items, lead) {
      var ul = el('ul', 'rm-items');
      items.forEach(function (item) { ul.appendChild(lead ? shipped(item) : row(item)); });
      return ul;
    }

    /** A theme: its title folds it (only its own items are drawn again, so the keyboard stays on
        the title), then what it is about, how much is done, and its items under the filter. */
    function themeCard(theme, i) {
      var pct = theme.total ? Math.round((theme.done / theme.total) * 100) : 0;
      var sec = el('section', 'hos-card rm-card');
      var h2 = el('h2');
      var head = el('button', 'tier-header');
      head.setAttribute('type', 'button');
      env.hint(head, 'roadmap.theme_fold_hint');
      head.appendChild(el('span', '', theme.title));
      head.appendChild(el('span', 'rm-pill part', pct + '%'));
      h2.appendChild(head);
      sec.appendChild(h2);
      if (theme.description) sec.appendChild(el('p', 'tier-desc', theme.description));
      var count = T('roadmap.theme_count', { done: theme.done, total: theme.total });
      var prog = el('div', 'tier-progress');
      prog.appendChild(progress(pct, theme.title));
      prog.appendChild(el('span', 'tier-count', count));
      sec.appendChild(prog);
      var holder = el('div');
      sec.appendChild(holder);
      function fold() {
        head.setAttribute('aria-expanded', state.folded[i] ? 'false' : 'true');
        holder.replaceChildren();
        if (state.folded[i]) return;
        var items = (theme.items || []).filter(passes);
        holder.appendChild(items.length ? itemList(items, false) : el('div', 'tier-empty', T('roadmap.filter_empty')));
      }
      head.addEventListener('click', function () { state.folded[i] = !state.folded[i]; fold(); });
      fold();
      return sec;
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
      var bar = doc.getElementById('overview-progress');
      if (bar) bar.setAttribute('aria-valuenow', String(total ? Math.round((done / total) * 100) : 0));

      box.replaceChildren();

      // Right now: the queue, shown whatever the filter (the desktop does the same).
      var now = data.now || [];
      if (now.length) {
        var ns = el('section', 'hos-card rm-card rm-now');
        var nh = el('div', 'now-header');
        nh.appendChild(el('h2', '', T('roadmap.now_title')));
        nh.appendChild(el('span', 'now-sub', T('roadmap.now_sub')));
        ns.appendChild(nh);
        var ol = el('ol', 'rm-items');
        now.forEach(function (item, i) { ol.appendChild(row(item, i + 1)); });
        ns.appendChild(ol);
        box.appendChild(ns);
      }

      (data.themes || []).forEach(function (theme, i) { box.appendChild(themeCard(theme, i)); });

      // Recently shipped: under All and Done only (each is shipped, so no badge).
      if ((data.recent || []).length && (state.filter === 'all' || state.filter === 'done')) {
        var rs = el('section', 'hos-card rm-card rm-recent');
        rs.appendChild(el('h2', '', T('roadmap.recent_title')));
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
        .then(function (j) { state.data = j; render(); if (env.onMap) env.onMap(j); })
        .catch(function () {
          var box = doc.getElementById('tiers-container');
          if (!box) return;
          box.replaceChildren();
          box.appendChild(el('div', 'tier-empty', T('roadmap.unavailable')));
          var list = doc.getElementById('page-app');
          if (list) list.hidden = false;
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
    var T = function (k, v) { return i18n ? i18n.t(k, v) : k; };
    var hint = function (e, k) { if (i18n) i18n.hint(e, k); };
    var hosIcon = win.hosIcon;
    var putIcon = function (el, name, size) { if (hosIcon) el.insertAdjacentHTML('beforeend', hosIcon(name, size)); };
    var LIST = 'hos_roadmap_list'; // "1": this browser shows the list
    var chosen = function () { try { return win.localStorage.getItem(LIST) === '1'; } catch (e) { return false; } };
    var keep = function (on) { try { if (on) win.localStorage.setItem(LIST, '1'); else win.localStorage.removeItem(LIST); } catch (e) { /* not kept */ } };

    /** The path, once both files are here. Without them, or without room, the page is the list. */
    function path(map) {
      var box = doc.getElementById('rm-path'), list = doc.getElementById('page-app'), back = doc.getElementById('rm-as-path');
      worlds.then(function (file) {
        var fly = null, small = null;
        /** Show the one or the other; the button that leads to the path is there only where it has room. */
        function show(asList) {
          box.hidden = asList;
          list.hidden = !asList;
          if (asList) return;
          if (!fly) fly = win.HosRoadmapPath.createPath({ document: doc, window: win, t: T, hint: hint, putIcon: putIcon, flight: win.HosRoadmapFlight, space: win.HosSpace, file: file, map: map, toList: function () { keep(true); show(true); back.focus(); }, noRoom: noRoom });
          if (!fly.layout()) noRoom();
        }
        function noRoom() {
          small = [win.innerWidth, win.innerHeight];
          back.hidden = true;
          show(true);
        }
        win.addEventListener('resize', function () {
          if (!small || (win.innerWidth <= small[0] && win.innerHeight <= small[1])) return;
          small = null;
          back.hidden = false;
          if (!chosen()) show(false);
        });
        back.addEventListener('click', function () { keep(false); show(false); });
        doc.fonts.ready.then(function () { show(chosen()); });
      }).catch(function () { list.hidden = false; back.hidden = true; });
    }

    var worlds = win.fetch('/data/gui/worlds.json').then(function (r) { if (!r.ok) throw new Error('HTTP ' + r.status); return r.json(); });
    worlds.catch(function () { /* path() says it */ });
    var go = function () {
      doc.getElementById('page-app').hidden = !chosen(); // the list never flashes by before the path
      createRoadmap({
        document: doc, fetch: function (u, i) { return win.fetch(u, i); },
        t: T, hint: hint, icon: hosIcon, putIcon: putIcon, fd: win.HosFrontDoor, now: function () { return Date.now(); }, onMap: path
      }).start();
    };
    if (doc.readyState === 'loading') doc.addEventListener('DOMContentLoaded', go);
    else go();
  }

  if (NODE) module.exports = { createRoadmap: createRoadmap, STATUSES: STATUSES };
  else bootInBrowser(root);
})(typeof window !== 'undefined' ? window : globalThis);
