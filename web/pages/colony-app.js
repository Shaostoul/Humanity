// THE WEBSITE'S COLONY PAGE: an example of the desktop app's Colony page (2026-12-20, the third of
// Play's pages, docs/design/top-menu-and-game-pages.md section 10): the colonies there are, Earth and
// the mothership since 2026-12-21 (docs/design/colonies.md), each a file in data/colonies/.
//
// No game runs in a browser, so this page shows what a new character finds. At the top, the switch:
// every colony in the desktop's order (yours first, marked, then the rest A to Z), each button's hint
// its line. Below, the chosen colony's widgets, the ones of data/gui/colony.json shown that fit its
// kind (the desktop's `colony::fits`; the generator lists them per colony), each a tinted card with
// its picture, its heading and its hint, as src/gui/pages/colony.rs draws them: where you live
// (whether your home is in this colony; its address is the desktop's, read from the world), the
// planet (a planet colony's size, gravity and day, from its planet file), the colony's power (the
// mothership's plant, from data/ship_power.ron; your home's meter on it is the desktop's), the way to
// the Map (the website's own Map page), what things cost in a colony that keeps a market (Earth's is
// the real world's, drawn by colony-market.js), and the spaces for the captain, the crew and the
// hangars, which say what will be there. The figures come from data/game_example.json
// (scripts/gen-game-example.js `colonies`, `colony_layout` and `colony_plant`).
//
// Trading between players is live, not an example: its card holds the page's own trading part, which trading.js
// fills once this browser is signed in. /colony#trading opens the page at it (any card's id does the same).
//
// A ship colony's Spec sheet button opens the ship's sheet (/shared/spec-sheet.js), as the desktop's does.
(function () {
  'use strict';

  var G = GameExample;
  var cardsEl = document.getElementById('game-cards');
  var switchEl = document.getElementById('colony-switch');
  var aboutEl = document.getElementById('colony-about');
  var sheetEl = document.getElementById('colony-sheet');

  // Each widget's tint, the desktop's (colony.rs `widget`).
  var TINT = { where: 'green', planet: 'magenta', power: 'red', air: 'cyan', yard: 'magenta', ways: 'blue', captain: 'yellow', crew: 'yellow', hangars: 'cyan', trading: 'cyan', market: 'yellow' };

  // The trading part of the page (colony.html), moved into its card and kept here while another colony's cards are drawn.
  var tradingEl = document.getElementById('trading');

  function note(parent, words) {
    parent.appendChild(G.el('p', 'game-note', words));
  }

  // What each widget holds here, by its id in colony.json, for the colony `c`.
  var FILL = {
    where: function (b, data, c) {
      if (!c.yours) {
        note(b, i18n.t('colony.where_elsewhere'));
        return;
      }
      note(b, i18n.t('colony.where_here'));
      if (c.kind === 'ship') note(b, i18n.t('colony.example_where'));
    },
    planet: function (b, data, c) {
      var p = c.planet;
      if (!p) {
        note(b, i18n.t('colony.planet_none'));
        return;
      }
      note(b, i18n.t('colony.planet_size', { km: p.km }));
      note(b, i18n.t('colony.planet_gravity', { g: p.g, times: p.times }));
      note(b, i18n.t('colony.planet_day', { hours: p.hours }));
      note(b, i18n.t('colony.example_planet'));
    },
    power: function (b, data) {
      note(b, i18n.t('colony.power_plant', { homes: data.colony_plant.homes, plant: data.colony_plant.reactor, mw: data.colony_plant.mw }));
      note(b, i18n.t('colony.example_power'));
    },
    air: function (b) { note(b, i18n.t('colony.example_air')); },
    yard: function (b) { note(b, i18n.t('yard.example')); },
    ways: function (b, data, c) {
      note(b, i18n.t(c.kind === 'planet' ? 'colony.ways_lead_planet' : 'colony.ways_lead'));
      var a = G.el('a', 'game-get', i18n.t('colony.ways_open'));
      a.href = '/maps';
      b.appendChild(i18n.hint(a, 'colony.ways_open_web_hint'));
    },
    trading: function (b) {
      tradingEl.hidden = false;
      b.appendChild(tradingEl);
    },
    market: function (b, data, c) { ColonyMarket.card(b, c.market); },
    captain: function (b) { note(b, i18n.t('colony.captain_empty')); },
    crew: function (b) { note(b, i18n.t('colony.crew_empty')); },
    hangars: function (b) { note(b, i18n.t('colony.hangars_empty')); },
  };

  // One widget's card: its tint, its heading with its picture and hint, then what it holds.
  function card(id, lay, data, c) {
    var fill = FILL[id];
    if (!fill) return null;
    var d = G.el('section', 'game-tint tint-' + (TINT[id] || 'cyan') + (lay.wide.indexOf(id) >= 0 ? ' game-wide' : ''));
    d.id = 'sec-' + id;
    var h = G.el('h2', 'game-card-title', (lay.icons[id] ? lay.icons[id] + ' ' : '') + i18n.t('colony.' + id));
    d.appendChild(i18n.hint(h, 'colony.' + id + '_hint'));
    fill(d, data, c);
    return d;
  }

  // The switch, the chosen colony's line, and its cards.
  function show(data, chosen) {
    var lay = data.colony_layout;
    switchEl.textContent = '';
    data.colonies.forEach(function (c) {
      var name = i18n.t(c.name);
      var b = G.el('button', 'hos-button ghost', c.yours ? i18n.t('colony.switch_yours', { name: name }) : name);
      b.type = 'button';
      b.setAttribute('role', 'tab');
      b.setAttribute('aria-selected', c.id === chosen.id ? 'true' : 'false');
      b.addEventListener('click', function () {
        if (c.id !== chosen.id) show(data, c);
      });
      switchEl.appendChild(i18n.hint(b, c.about));
    });
    aboutEl.textContent = i18n.t(chosen.about);
    sheetEl.hidden = chosen.kind !== 'ship';
    sheetEl.firstElementChild.onclick = function () { HosSpecSheet.open('ship', chosen.name); };
    cardsEl.textContent = '';
    chosen.widgets.forEach(function (id) {
      var d = card(id, lay, data, chosen);
      if (d) cardsEl.appendChild(d);
    });
  }

  /** /colony#<card>: bring that card into view. */
  function goToHash() {
    var at = location.hash.length > 1 && document.getElementById('sec-' + location.hash.slice(1));
    if (at) at.scrollIntoView({ block: 'start' });
  }

  G.load()
    .then(function (data) {
      document.getElementById('game-lead').textContent = i18n.t('colony.example_lead');
      cardsEl.style.setProperty('--card-least', data.colony_layout.card_width + 'px');
      if (!data.colonies.length) throw new Error('no colonies');
      show(data, data.colonies[0]);
      goToHash();
      window.addEventListener('hashchange', goToHash);
    })
    .catch(function () {
      G.failed(cardsEl);
      // Trading needs none of the example's file.
      tradingEl.hidden = false;
    });
})();
