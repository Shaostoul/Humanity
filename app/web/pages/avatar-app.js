// THE WEBSITE'S AVATAR PAGE: an example of the desktop app's Avatar page (2026-12-19 as the website's
// Play page; Avatar since 2026-12-20, when Play came to name the realm, section 10).
//
// The operator, looking at this page on his TV that day: "The play page on the web looks, weird. I
// see the four columns but, we don't really have any gear or inventory for the home. Let's fill
// things out. Furniture, cutlery, machines, etc. We can do an example version on the web since
// people can't really play through the web."
//
// No game runs in a browser, so this page shows what the desktop's Avatar page (src/gui/pages/avatar.rs)
// shows a new character: the banner (its Enter the world button is the download here), then the
// columns of data/gui/avatar.ron with their sections, filled from data/game_example.json, which
// scripts/gen-game-example.js writes from the game's own data (the default start, its kit, the
// opening quest, the fleet's ledger). Each section is drawn by /shared/game-example.js, which the
// website's Your home shares (since 2026-12-20); this file lays them out. It saves
// nothing: the editable lists this page kept in the browser until that day (an inventory and a
// loadout) were retired, since a person's real things are the Stuff page's (two realities,
// docs/design/two-realities.md).
//
// THE COLUMNS stand as the desktop's do (avatar.rs `across`): as many side by side as fit at the
// layout's least width, each scrolling on its own, a column that has no place of its own under the
// first ones; under two, one at a time with a button for each (widgets/one_pane.rs). /avatar#<section>
// opens at that section, as the desktop's go_avatar_at does.
//
// docs/design/top-menu-and-game-pages.md sections 9 and 10.
(function () {
  'use strict';

  var G = GameExample;
  var el = G.el;
  var colsEl = document.getElementById('game-columns');
  var panesEl = document.getElementById('game-panes');
  var PANE_KEY = 'hos_avatar_pane';
  var data = null;
  var sections = {}; // section id -> its <details>, built once and moved between columns
  var lastAcross = -1;

  function t(key, vars) { return i18n.t(key, vars); }

  /** How many columns stand side by side (avatar.rs `across`): as many as fit, at most `count`. */
  function across(room, least, n) {
    if (least <= 0) return n;
    return Math.min(Math.max(Math.floor(room / least), 0), n);
  }

  function storedPane(n) {
    var v = parseInt(localStorage.getItem(PANE_KEY) || '0', 10);
    return v >= 0 && v < n ? v : 0;
  }

  /** Put the sections in their columns for the page's width now. */
  function arrange(force) {
    var cols = data.avatar_layout.columns;
    // The window's width, as the desktop measures its own (avatar.rs takes the panel's whole room):
    // a 1280 window holds three columns there, so it holds three here, each a little under 420.
    var room = document.documentElement.clientWidth || colsEl.clientWidth;
    var n = across(room, data.avatar_layout.column_width, cols.length);
    if (!force && n === lastAcross) return;
    lastAcross = n;
    // Take the sections out first so emptying the columns never drops them.
    Object.keys(sections).forEach(function (id) { if (sections[id].parentNode) sections[id].parentNode.removeChild(sections[id]); });
    colsEl.textContent = '';
    panesEl.textContent = '';
    var side = n >= 2;
    var slots = side ? n : 1;
    colsEl.style.setProperty('--across', String(slots));
    colsEl.classList.toggle('side', side);
    panesEl.hidden = side;
    var shown = side ? cols.map(function (_, i) { return i; }) : [storedPane(cols.length)];
    if (!side) {
      cols.forEach(function (c, i) {
        var btn = el('button', 'game-btn', t(c.title));
        btn.type = 'button';
        btn.setAttribute('aria-pressed', String(i === shown[0]));
        i18n.hint(btn, c.hint);
        btn.addEventListener('click', function () { localStorage.setItem(PANE_KEY, String(i)); arrange(true); });
        panesEl.appendChild(btn);
      });
    }
    for (var s = 0; s < slots; s++) {
      var col = el('div', 'game-col');
      // Column s holds layout columns s, s + n, s + 2n ... (avatar.rs: skip(slot).step_by(across)).
      shown.filter(function (_, k) { return k % slots === s; }).forEach(function (ci) {
        var c = cols[ci];
        if (side) {
          var h = el('h2', 'game-col-title', t(c.title));
          i18n.hint(h, c.hint);
          col.appendChild(h);
        }
        c.sections.forEach(function (id) { if (sections[id]) col.appendChild(sections[id]); });
      });
      colsEl.appendChild(col);
    }
    var top = colsEl.getBoundingClientRect().top + window.scrollY;
    colsEl.style.setProperty('--game-cols-top', Math.round(top) + 'px');
  }

  /** /avatar#<section>: show its column and bring it into view. */
  function goToHash() {
    var id = (location.hash || '').slice(1);
    if (!id || !sections[id]) return;
    var cols = data.avatar_layout.columns;
    var ci = cols.findIndex(function (c) { return c.sections.indexOf(id) >= 0; });
    if (ci >= 0 && lastAcross < 2) {
      localStorage.setItem(PANE_KEY, String(ci));
      arrange(true);
    }
    sections[id].open = true;
    sections[id].scrollIntoView({ block: 'start' });
  }

  function lead() {
    document.getElementById('game-lead').textContent = t('avatar.example_lead', { start: data.start.name });
  }

  document.getElementById('game-collapse').addEventListener('click', function () { G.setAll(colsEl, false); });
  document.getElementById('game-expand').addEventListener('click', function () { G.setAll(colsEl, true); });

  window.HosWorldLine.start(document.getElementById('world-line'));

  G.load()
    .then(function (d) {
      data = d;
      lead();
      data.avatar_layout.columns.forEach(function (c) {
        c.sections.forEach(function (id) {
          var s = G.build(id, data);
          if (s) sections[id] = s;
        });
      });
      arrange(true);
      goToHash();
      var queued = false;
      window.addEventListener('resize', function () {
        if (queued) return;
        queued = true;
        requestAnimationFrame(function () { queued = false; arrange(false); });
      });
      window.addEventListener('hashchange', goToHash);
    })
    .catch(function () { G.failed(colsEl); });
})();
