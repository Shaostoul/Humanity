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
// scripts/gen-game-example.js writes from the game's own data (the default start, its kit, its
// home's storage and machines, the asteroid belt, the opening quest, the fleet's ledger). It saves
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

  var colsEl = document.getElementById('game-columns');
  var panesEl = document.getElementById('game-panes');
  var PANE_KEY = 'hos_avatar_pane';
  var data = null;
  var sections = {}; // section id -> its <details>, built once and moved between columns
  var lastAcross = -1;

  function t(key, vars) { return i18n.t(key, vars); }

  /** An element with a class and, when given, its words (set as text, never as markup). */
  function el(tag, cls, text) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text != null) e.textContent = text;
    return e;
  }

  // Kilograms to a tenth, or to a hundredth under 0.1 kg, so a spoon never reads 0.0 kg.
  function kg(n) { return n > 0 && n < 0.1 ? n.toFixed(2) : (Math.round(n * 10) / 10).toFixed(1); }
  function count(label, n) { return n > 1 ? t('crafting.item_count', { item: label, n: n }) : label; }

  /** A tinted section with a heading that opens and closes it. */
  function section(id, titleKey, tint, fill) {
    var d = el('details', 'game-sec game-tint tint-' + tint);
    d.open = true;
    d.id = 'sec-' + id;
    var s = el('summary', null, t(titleKey));
    i18n.hint(s, 'chat.page.section_arrow_hint');
    d.appendChild(s);
    var body = el('div', 'game-sec-body');
    fill(body);
    d.appendChild(body);
    return d;
  }

  function meter(parent, label, value, max, words) {
    var m = el('div', 'game-meter');
    var row = el('div', 'game-meter-row');
    row.appendChild(el('span', null, label));
    row.appendChild(el('b', null, words));
    m.appendChild(row);
    var bar = el('div', 'game-bar');
    var fillEl = el('span');
    fillEl.style.width = Math.max(0, Math.min(100, max > 0 ? (value / max) * 100 : 0)) + '%';
    bar.appendChild(fillEl);
    m.appendChild(bar);
    parent.appendChild(m);
  }

  function tile(parent, name, meta, cls) {
    var tl = el('div', 'game-tile' + (cls ? ' ' + cls : ''));
    tl.appendChild(el('div', 'game-tile-name', name));
    if (meta) tl.appendChild(el('div', 'game-tile-meta', meta));
    parent.appendChild(tl);
    return tl;
  }

  function itemMeta(it) {
    return it.kg != null ? t('avatar.example_qty_kg', { n: it.qty, kg: kg(it.kg) }) : t('avatar.example_qty', { n: it.qty });
  }

  function chips(parent, list) {
    var c = el('div', 'game-chips');
    list.forEach(function (words) { c.appendChild(el('span', 'game-chip', words)); });
    parent.appendChild(c);
  }

  /** One place of the storage tree (or a vehicle): a card with its items and its own places. */
  function placeCard(p) {
    var d = el('details', 'game-place');
    d.open = true;
    var s = el('summary', null, p.label);
    i18n.hint(s, 'chat.page.section_arrow_hint');
    var n = (p.items || []).length + (p.children || []).length;
    if (p.location) s.appendChild(el('span', 'game-count', p.location));
    if (n) s.appendChild(el('span', 'game-count', t('avatar.example_place_count', { n: n })));
    d.appendChild(s);
    if (p.items && p.items.length) {
      var tiles = el('div', 'game-tiles');
      p.items.forEach(function (it) { tile(tiles, it.name, itemMeta(it)); });
      d.appendChild(tiles);
    }
    (p.children || []).forEach(function (c) { d.appendChild(placeCard(c)); });
    return d;
  }

  // Each section the layout names, as the desktop draws it (avatar.rs `section`, inventory.rs).
  var DRAW = {
    status: ['inventory.status', 'red', function (b) {
      var c = data.carry, v = data.vitals;
      meter(b, t('inventory.weight'), c.kg, c.kg_max, t('avatar.example_kg_of', { n: kg(c.kg), max: kg(c.kg_max) }));
      meter(b, t('inventory.volume'), c.l, c.l_max, t('avatar.example_l_of', { n: kg(c.l), max: c.l_max }));
      ['health', 'satiation', 'hydration', 'energy', 'oxygen'].forEach(function (k) {
        meter(b, t('inventory.' + k), v[k].value, v[k].max, t('avatar.example_need_of', { n: v[k].value, max: v[k].max }));
      });
    }],
    equipment: ['inventory.equipment', 'yellow', function (b) {
      b.appendChild(el('p', 'game-note', t('avatar.example_equipment_note')));
      var tiles = el('div', 'game-tiles');
      data.slots.forEach(function (s) {
        i18n.hint(tile(tiles, s.label, t('inventory.slot_empty'), 'empty'), 'inventory.slot_empty_hint');
      });
      b.appendChild(tiles);
    }],
    pack: ['inventory.backpack', 'green', function (b) {
      var tiles = el('div', 'game-tiles');
      data.pack.forEach(function (it) { tile(tiles, it.name, itemMeta(it)); });
      b.appendChild(tiles);
    }],
    home: ['avatar.sec_home', 'green', function (b) {
      var st = data.start;
      b.appendChild(el('p', 'game-start-name', st.name));
      b.appendChild(el('p', 'game-note', st.sentence));
      b.appendChild(el('p', 'game-note', t('avatar.example_household', { household: st.household })));
      b.appendChild(el('div', 'game-sub', t('avatar.example_home_has')));
      var zone = null;
      data.home.forEach(function (r) {
        if (r.zone !== zone) {
          zone = r.zone;
          b.appendChild(el('div', 'game-sub', t(zone === 'home' ? 'avatar.example_zone_house' : 'avatar.example_zone_below')));
        }
        var room = el('div', 'game-room');
        room.appendChild(el('div', 'game-room-name', r.room));
        chips(room, r.things.map(function (x) { return count(x.label, x.count); }));
        b.appendChild(room);
      });
      b.appendChild(el('p', 'game-note', t('avatar.example_home_more')));
    }],
    storage: ['inventory.storage', 'green', function (b) {
      b.appendChild(placeCard(data.storage));
    }],
    garden: ['inventory.garden', 'cyan', function (b) {
      data.garden.forEach(function (g) {
        var room = el('div', 'game-room');
        room.appendChild(el('div', 'game-room-name', g.room));
        chips(room, [count(g.label, g.count)]);
        b.appendChild(room);
      });
    }],
    mining: ['inventory.mining', 'magenta', function (b) {
      data.asteroids.forEach(function (a) {
        var room = el('div', 'game-room');
        room.appendChild(el('div', 'game-room-name', a.name));
        chips(room, a.ores.map(function (o) { return count(o.name, o.qty); }));
        b.appendChild(room);
      });
    }],
    vehicles: ['inventory.vehicles', 'red', function (b) {
      data.vehicles.forEach(function (v) { b.appendChild(placeCard(v)); });
    }],
    quests: ['quests.title', 'green', function (b) {
      var q = data.quest;
      b.appendChild(el('p', 'game-note', t('quests.subtitle')));
      if (!q) return;
      b.appendChild(el('div', 'game-sub', t('quests.active')));
      var card = el('div', 'game-quest');
      var top = el('div', 'game-quest-top');
      top.appendChild(el('span', 'game-quest-name', q.name));
      top.appendChild(el('span', 'game-quest-step', t('quests.step_count', { n: 1, total: q.steps.length })));
      card.appendChild(top);
      card.appendChild(el('p', 'game-note', q.description));
      var pips = el('div', 'game-pips');
      q.steps.forEach(function (_, i) { pips.appendChild(el('span', i === 0 ? 'now' : null)); });
      card.appendChild(pips);
      var words = function (s) { return s.split('{front_door_opens_on}').join(t('avatar.example_front_door')); };
      var now = el('div', 'game-now');
      now.appendChild(el('div', 'game-now-label', t('quests.now')));
      now.appendChild(el('div', null, words(q.steps[0])));
      card.appendChild(now);
      var ol = el('ol', 'game-steps');
      q.steps.forEach(function (s) { ol.appendChild(el('li', null, words(s))); });
      card.appendChild(ol);
      var gets = q.rewards.map(function (r) { return t('quests.reward_item', { n: r.qty, item: r.name }); })
        .concat(q.xp.map(function (x) { return t('quests.reward_xp', { n: x.amount, skill: x.skill }); }));
      if (gets.length) card.appendChild(el('p', 'game-note', t('quests.reward_line', { list: gets.join(', ') })));
      b.appendChild(card);
    }],
    fleet: ['inventory.fleet', 'blue', function (b) {
      b.appendChild(el('p', 'game-note', t('avatar.example_fleet')));
      var table = el('table', 'game-fleet');
      var head = el('tr');
      ['inventory.stock_what', 'inventory.stock_fleet_has', 'inventory.stock_yours'].forEach(function (k) { head.appendChild(el('th', null, t(k))); });
      table.appendChild(head);
      data.fleet.forEach(function (k) {
        var tr = el('tr');
        tr.appendChild(el('td', null, k.label));
        tr.appendChild(i18n.hint(el('td', 'inf', t('inventory.stock_unlimited')), 'inventory.stock_unlimited_hint'));
        tr.appendChild(el('td', null, t('inventory.stock_none')));
        table.appendChild(tr);
      });
      b.appendChild(table);
    }],
    crafting: ['crafting.title', 'cyan', function (b) {
      var book = document.getElementById('crafting-content');
      book.hidden = false;
      b.appendChild(book);
    }],
  };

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
    var cols = data.layout.columns;
    // The window's width, as the desktop measures its own (avatar.rs takes the panel's whole room):
    // a 1280 window holds three columns there, so it holds three here, each a little under 420.
    var room = document.documentElement.clientWidth || colsEl.clientWidth;
    var n = across(room, data.layout.column_width, cols.length);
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
    var cols = data.layout.columns;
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

  function setAll(open) {
    colsEl.querySelectorAll('details').forEach(function (d) { d.open = open; });
  }

  document.getElementById('game-collapse').addEventListener('click', function () { setAll(false); });
  document.getElementById('game-expand').addEventListener('click', function () { setAll(true); });

  fetch('/data/game_example.json', { cache: 'no-cache' })
    .then(function (r) { if (!r.ok) throw new Error(String(r.status)); return r.json(); })
    .then(function (d) {
      data = d;
      lead();
      data.layout.columns.forEach(function (c) {
        c.sections.forEach(function (id) {
          var spec = DRAW[id];
          if (spec) sections[id] = section(id, spec[0], spec[1], spec[2]);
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
    .catch(function () {
      colsEl.appendChild(el('p', 'game-note', t('avatar.example_failed')));
    });
})();
