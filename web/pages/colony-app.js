// THE WEBSITE'S COLONY PAGE: an example of the desktop app's Colony page (2026-12-20, the third of
// Play's pages, docs/design/top-menu-and-game-pages.md section 10): the place your home stands in, the
// mothership today, later an outpost, a station or a town on Earth.
//
// No game runs in a browser, so this page shows what a new character finds, in the order of
// data/gui/colony.json's widgets (the ones shown), each a tinted card with its picture, its heading
// and its hint, as the desktop's src/gui/pages/colony.rs draws them: where you live (which colony;
// your home's address is the desktop's, read from the world), the colony's power (its plant, from
// data/ship_power.ron; your home's meter on it is the desktop's), the way to the Map (the website's
// own Map page), and the spaces for the captain, the crew and the hangars, which say what will be
// there. The figures come from data/game_example.json (scripts/gen-game-example.js `colony_layout`
// and `colony_plant`). It saves nothing.
(function () {
  'use strict';

  var G = GameExample;
  var cardsEl = document.getElementById('game-cards');

  // Each widget's tint, the desktop's (colony.rs `widget`).
  var TINT = { where: 'green', power: 'red', ways: 'blue', captain: 'yellow', crew: 'yellow', hangars: 'cyan' };

  function note(parent, words) {
    parent.appendChild(G.el('p', 'game-note', words));
  }

  // What each widget holds here, by its id in colony.json.
  var FILL = {
    where: function (b) {
      note(b, i18n.t('colony.where_mothership'));
      note(b, i18n.t('colony.example_where'));
    },
    power: function (b, data) {
      note(b, i18n.t('colony.power_plant', { plant: data.colony_plant.reactor, mw: data.colony_plant.mw }));
      note(b, i18n.t('colony.example_power'));
    },
    ways: function (b) {
      note(b, i18n.t('colony.ways_lead'));
      var a = G.el('a', 'game-get', i18n.t('colony.ways_open'));
      a.href = '/maps';
      b.appendChild(i18n.hint(a, 'colony.ways_open_web_hint'));
    },
    captain: function (b) { note(b, i18n.t('colony.captain_empty')); },
    crew: function (b) { note(b, i18n.t('colony.crew_empty')); },
    hangars: function (b) { note(b, i18n.t('colony.hangars_empty')); },
  };

  // One widget's card: its tint, its heading with its picture and hint, then what it holds.
  function card(id, lay, data) {
    var fill = FILL[id];
    if (!fill) return null;
    var d = G.el('section', 'game-tint tint-' + (TINT[id] || 'cyan'));
    d.id = 'sec-' + id;
    var h = G.el('h2', 'game-card-title', (lay.icons[id] ? lay.icons[id] + ' ' : '') + i18n.t('colony.' + id));
    d.appendChild(i18n.hint(h, 'colony.' + id + '_hint'));
    fill(d, data);
    return d;
  }

  G.load()
    .then(function (data) {
      document.getElementById('game-lead').textContent = i18n.t('colony.example_lead');
      var lay = data.colony_layout;
      cardsEl.style.setProperty('--card-least', lay.card_width + 'px');
      lay.widgets.forEach(function (id) {
        var d = card(id, lay, data);
        if (d) cardsEl.appendChild(d);
      });
    })
    .catch(function () { G.failed(cardsEl); });
})();
