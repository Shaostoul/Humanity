// PLAY'S EXAMPLE PAGES on the website (2026-12-20, docs/design/top-menu-and-game-pages.md section 10):
// the parts the website's Avatar (pages/avatar-app.js) and Your home (pages/your-home-app.js) both
// draw, each as the desktop app draws its own, filled from data/game_example.json, which
// scripts/gen-game-example.js writes from the game's own data. No game runs in a browser, so these
// pages show a new character of the default start, and save nothing.
//
// Moved out of avatar-app.js the day a second page needed the same sections (the home's storage,
// garden, mining and vehicles left Avatar for Your home): one drawing of each section, used by both
// pages, never two copies. Each page keeps only how it lays its sections out (Avatar's columns and
// panes; Your home's grid of cards). Every word comes from data/i18n/en.json by key; nothing is
// written as markup.
var GameExample = (function () {
  'use strict';

  function t(key, vars) { return i18n.t(key, vars); }

  // The place the person chose on How-to or Laws (/shared/place.js), '' until they choose one: where
  // the example's home stands, as the desktop's Home storage says it (its `where_you_live`).
  var yourPlace = '';

  /** An element with a class and, when given, its words (set as text, never as markup). */
  function el(tag, cls, text) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text != null) e.textContent = text;
    return e;
  }

  // Kilograms to a tenth, or to a hundredth under 0.1 kg, so a spoon never reads 0.0 kg.
  function kg(n) { return n > 0 && n < 0.1 ? n.toFixed(2) : (Math.round(n * 10) / 10).toFixed(1); }
  // A thing and how much of it there is, in amount.js's words: "Iron Beads 3.2 kg", "Bench x2", "Bench".
  function count(label, n, id) { return n > 1 ? t('crafting.item_count', { item: label, n: Amount.badge(id, n) }) : label; }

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

  /** An item's tile, its picture first (widgets/thing_tile.rs): the emoji pack's, and its kind's small one in the corner. */
  function itemTile(parent, it) { picture(tile(parent, it.name, itemMeta(it)), it); }

  /** `it`'s picture over the words of its tile. */
  function picture(tl, it) {
    if (!it.pic) return tl;
    var box = el('div', 'game-tile-pic');
    [[it.pic, 'pic'], [it.mark, 'mark']].forEach(function (p) {
      if (!p[0]) return;
      var img = el('img', p[1]);
      img.src = '/assets/emoji/' + p[0] + '.svg';
      img.alt = ''; // The name beside it says what it is.
      box.appendChild(img);
    });
    tl.insertBefore(box, tl.firstChild);
    tl.classList.add('pictured');
    return tl;
  }

  function itemMeta(it) {
    if (Amount.inGrams(it.id)) return Amount.amount(it.id, it.qty);
    return it.kg != null ? t('game_example.qty_kg', { n: it.qty, kg: kg(it.kg) }) : t('game_example.qty', { n: it.qty });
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
    var where = p.where_you_live ? yourPlace : p.location;
    if (where) s.appendChild(el('span', 'game-count', where));
    if (n) s.appendChild(el('span', 'game-count', t('game_example.place_count', { n: n })));
    d.appendChild(s);
    if (p.items && p.items.length) {
      var tiles = el('div', 'game-tiles');
      p.items.forEach(function (it) { itemTile(tiles, it); });
      d.appendChild(tiles);
    }
    (p.children || []).forEach(function (c) { d.appendChild(placeCard(c)); });
    return d;
  }

  // Each section by its id in the desktop's layout files (data/gui/avatar.ron for Avatar,
  // data/gui/your_home.ron for Your home), as the desktop draws it (pages/avatar.rs, inventory.rs,
  // your_home.rs): its title's key, its tint, and how its body is filled from the example.
  var DRAW = {
    status: ['inventory.status', 'red', function (b, data) {
      var c = data.carry, v = data.vitals;
      meter(b, t('inventory.weight'), c.kg, c.kg_max, t('game_example.kg_of', { n: kg(c.kg), max: kg(c.kg_max) }));
      meter(b, t('inventory.volume'), c.l, c.l_max, t('game_example.l_of', { n: kg(c.l), max: c.l_max }));
      ['health', 'satiation', 'hydration', 'energy', 'oxygen'].forEach(function (k) {
        meter(b, t('inventory.' + k), v[k].value, v[k].max, t('game_example.need_of', { n: v[k].value, max: v[k].max }));
      });
    }],
    equipment: ['inventory.equipment', 'yellow', function (b, data) {
      b.appendChild(el('p', 'game-note', t('avatar.example_equipment_note')));
      var tiles = el('div', 'game-tiles');
      data.slots.forEach(function (s) {
        i18n.hint(picture(tile(tiles, s.label, t('inventory.slot_empty'), 'empty'), s), 'inventory.slot_empty_hint'); // faint: what goes there
      });
      b.appendChild(tiles);
      // What a new character has of avatar/gear.rs: no armor and no weapon yet, and no saved set.
      var sets = el('div', 'game-sub', t('avatar.gear.sets'));
      i18n.hint(sets, 'avatar.gear.sets_hint');
      b.appendChild(sets);
      b.appendChild(el('p', 'game-note', t('avatar.gear.sets_none')));
    }],
    pack: ['inventory.backpack', 'green', function (b, data) {
      var tiles = el('div', 'game-tiles');
      data.pack.forEach(function (it) { itemTile(tiles, it); });
      b.appendChild(tiles);
    }],
    // Your home's top, as far as an example can show it: the start, who lives there and what the
    // home has, room by room (the desktop's status band reads a running world, which a browser has
    // not got; game_example.home_more says so).
    home: ['game_example.home_title', 'green', function (b, data) {
      var st = data.start;
      b.appendChild(el('p', 'game-start-name', st.name));
      b.appendChild(el('p', 'game-note', st.sentence));
      b.appendChild(el('p', 'game-note', t('game_example.household', { household: st.household })));
      b.appendChild(el('div', 'game-sub', t('game_example.home_has')));
      var zone = null;
      data.home.forEach(function (r) {
        if (r.zone !== zone) {
          zone = r.zone;
          b.appendChild(el('div', 'game-sub', t(zone === 'home' ? 'game_example.zone_house' : 'game_example.zone_below')));
        }
        var room = el('div', 'game-room');
        room.appendChild(el('div', 'game-room-name', r.room));
        chips(room, r.things.map(function (x) { return count(x.label, x.count); }));
        b.appendChild(room);
      });
      b.appendChild(el('p', 'game-note', t('game_example.home_more')));
    }],
    storage: ['inventory.storage', 'green', function (b, data) {
      b.appendChild(placeCard(data.storage));
    }],
    garden: ['inventory.garden', 'cyan', function (b, data) {
      data.garden.forEach(function (g) {
        var room = el('div', 'game-room');
        room.appendChild(el('div', 'game-room-name', g.room));
        chips(room, [count(g.label, g.count)]);
        b.appendChild(room);
      });
    }],
    mining: ['inventory.mining', 'magenta', function (b, data) {
      data.asteroids.forEach(function (a) {
        var room = el('div', 'game-room');
        room.appendChild(el('div', 'game-room-name', a.name));
        room.appendChild(el('p', 'game-note', t('inventory.asteroid_kind', { kind: t(a.words), across: a.across_m })));
        room.appendChild(el('p', 'game-note', t('inventory.load_brings', { load: Amount.massWords(a.load_kg * 1000) })));
        chips(room, a.makes.map(function (o) { return o.name + ' ' + Amount.badgePart(o.id, o.qty); }));
        b.appendChild(room);
      });
    }],
    vehicles: ['inventory.vehicles', 'red', function (b, data) {
      data.vehicles.forEach(function (v) { b.appendChild(placeCard(v)); });
    }],
    quests: ['quests.title', 'green', function (b, data) {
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
      var words = function (s) { return s.split('{front_door_opens_on}').join(t('game_example.front_door')); };
      var now = el('div', 'game-now');
      now.appendChild(el('div', 'game-now-label', t('quests.now')));
      now.appendChild(el('div', null, words(q.steps[0])));
      card.appendChild(now);
      var ol = el('ol', 'game-steps');
      q.steps.forEach(function (s) { ol.appendChild(el('li', null, words(s))); });
      card.appendChild(ol);
      var gets = q.rewards.map(function (r) { return t('common.count_item', { n: Amount.amount(r.id, r.qty), item: r.name }); })
        .concat(q.xp.map(function (x) { return t('quests.reward_xp', { n: x.amount, skill: x.skill }); }));
      if (gets.length) card.appendChild(el('p', 'game-note', t('quests.reward_line', { list: gets.join(t('common.list_separator')) })));
      b.appendChild(card);
    }],
    fleet: ['inventory.fleet', 'blue', function (b, data) {
      b.appendChild(el('p', 'game-note', t('avatar.example_fleet')));
      var table = el('table', 'game-fleet');
      var head = el('tr');
      ['inventory.stock_what', 'inventory.stock_fleet_has', 'inventory.stock_yours'].forEach(function (k) { head.appendChild(el('th', null, t(k))); });
      table.appendChild(head);
      data.fleet.forEach(function (k) {
        var tr = el('tr');
        tr.appendChild(el('td', null, k.label));
        var inf = i18n.hint(el('td', 'inf', t('inventory.stock_unlimited')), 'inventory.stock_unlimited_hint');
        inf.setAttribute('data-tip-title', t('inventory.stock_unlimited_name'));
        tr.appendChild(inf);
        tr.appendChild(el('td', null, t('inventory.stock_none')));
        table.appendChild(tr);
      });
      b.appendChild(table);
    }],
    // The skill sheet (the desktop's pages/avatar/skills.rs): a new character's, every skill
    // Untrained, each family a fold with its skills in it, sorted by name.
    skills: ['skills_page.title', 'magenta', function (b, data) {
      // How skills grow, behind one press, as the desktop's: the skills themselves come first.
      var how = el('details', 'game-place');
      how.appendChild(i18n.hint(el('summary', null, t('skills_page.how_title')), 'skills_page.how_hint'));
      how.appendChild(el('p', 'game-note', t('skills_page.intro')));
      how.appendChild(el('p', 'game-note', t('avatar.example_skills')));
      b.appendChild(how);
      var untrained = t('skill_stages.untrained.name');
      data.skills.forEach(function (f) {
        var d = el('details', 'game-place');
        var s = el('summary', null, t('skills_page.family_row', { family: t('skill_families.' + f.family + '.name'), practised: 0, total: f.skills.length }));
        d.appendChild(i18n.hint(s, 'skills_page.family_hint'));
        d.appendChild(el('p', 'game-note', t('skill_families.' + f.family + '.desc')));
        f.skills
          .map(function (id) { return t('skills.' + id + '.name'); })
          .sort(function (a, z) { return a.localeCompare(z); })
          .forEach(function (name) { d.appendChild(el('p', null, t('skills_page.skill_row', { skill: name, stage: untrained, level: 0 }))); });
        b.appendChild(d);
      });
      b.appendChild(i18n.hint(el('div', 'game-sub', t('avatar.abilities')), 'avatar.abilities_hint'));
      b.appendChild(el('p', 'game-note', t('avatar.abilities_empty')));
    }],
  };

  /** Section `id` drawn from the example, or null for an id no section has. */
  function build(id, data) {
    var spec = DRAW[id];
    if (!spec) return null;
    return section(id, spec[0], spec[1], function (b) { spec[2](b, data); });
  }

  function data(file) {
    return fetch('/data/' + file, { cache: 'no-cache' })
      .then(function (r) { if (!r.ok) throw new Error(String(r.status)); return r.json(); })
      .then(function (j) { return window.i18n && window.i18n.texts ? window.i18n.texts(file, j) : j; });
  }

  /** The chosen place's name. The list of places is fetched only when this browser keeps a choice, and
      a page that draws no home (Colony) loads no place.js. */
  function chosenPlace() {
    var P = window.hosPlace, kept = null;
    try { kept = P && window.localStorage.getItem(P.KEY); } catch (e) { /* a private window */ }
    if (!kept) return Promise.resolve('');
    return data('how_to/index.json').then(function (j) {
      var id = P.read(window.localStorage, j.places || []);
      return id ? j.places.filter(function (p) { return p.id === id; })[0].name : '';
    }).catch(function () { return ''; });
  }

  /** The example, fetched fresh (no-cache: the deploy replaces it with the game's data). */
  function load() {
    return Promise.all([data('game_example.json'), chosenPlace()]).then(function (got) {
      yourPlace = got[1];
      return got[0];
    });
  }

  /** Open or shut every section and container under `root`. */
  function setAll(root, open) {
    root.querySelectorAll('details').forEach(function (d) { d.open = open; });
  }

  /** What the page says when the example could not be fetched. */
  function failed(parent) {
    parent.appendChild(el('p', 'game-note', t('game_example.failed')));
  }

  return { el: el, build: build, load: load, setAll: setAll, failed: failed };
})();
